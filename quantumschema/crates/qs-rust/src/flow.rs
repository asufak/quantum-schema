//! Where values come from inside a function, read from its text.
//!
//! For each function this gives, in terms of the function's parameters
//! and of fields of named types: which two values are compared, which
//! values are passed to which other function of the system, and what each
//! call is given. That is enough to carry a fact about one field ("this
//! is a public key") to another field it is compared with, through direct
//! calls.
//!
//! It is not a compiler. Types are not inferred: a field is known only on
//! `self`, on a parameter whose type is written out, and in a pattern that
//! names the type. Names are followed through `let`, `if let`, `for` and
//! the parameter of a closure passed to a method; a name bound twice keeps its latest meaning for the rest of
//! the function, whatever the scope. A list and its entries are not told
//! apart. What is not understood is left out, never guessed.

use crate::refs::{macro_arguments, macro_blocks};
use crate::structs::innermost;
use crate::ParsedFile;
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, Pat};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// The function's parameter with this index; `self` is not counted.
    Param(usize),
    /// A field of a named type: `self.pubkey` inside `impl Event`, or
    /// `e.pubkey` where the parameter is written `e: &Event`.
    Field { owner: String, name: String },
    /// A field read through a value whose type is not known: only its
    /// name is. `settings.limits.max_event_bytes` gives
    /// `max_event_bytes`. Given only for call arguments and for the limit
    /// a length is checked against.
    Named(String),
    /// One position inside an entry of a list field, where the entries
    /// are themselves lists: `tag[1]` in `for tag in event.tags.iter()`.
    Part {
        owner: String,
        name: String,
        position: usize,
    },
    /// A name bound inside a pattern that matches one variant of an
    /// enum: `m` in `Some(Ok(Message::Text(m)))` gives `Message::Text`.
    /// Given only where nothing better is known about the name.
    Variant(String),
}

/// A field of a struct literal given a value: `WebSocketConfig {
/// max_message_size: settings.limits.max_ws_message_bytes, .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configured {
    pub line: u32,
    pub struct_name: String,
    pub field: String,
    pub value: Origin,
}

/// A length compared with a limit: `msg.len() > max_size`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthChecked {
    pub line: u32,
    /// What `.len()` is called on.
    pub subject: Origin,
    pub limit: Origin,
    /// Read with the length on the left: `>`, `>=`, `<` or `<=`.
    pub operator: String,
    /// Enum variants matched by the `if let` and `match` arms the check
    /// is inside, outermost first: `["NostrMessage::EventMsg"]`.
    pub within: Vec<String>,
}

/// A value taken apart at a separator: `token.split('.')`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitOn {
    pub line: u32,
    /// What is split.
    pub subject: Origin,
    /// The separator, where it is written as a character or a string.
    pub separator: String,
}

/// Text parsed into one of the system's types by `serde_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedAs {
    pub line: u32,
    /// The text that is parsed.
    pub subject: Origin,
    pub type_name: String,
}

/// Two values compared with each other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    pub line: u32,
    pub left: Origin,
    pub right: Origin,
    /// `==`, `!=`, or the method: `starts_with`, `contains`, …
    pub how: String,
}

/// A call to a function that may be one of the system's own: a bare name,
/// `Self::name`, or a method on `self`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCall {
    pub line: u32,
    pub callee: String,
    /// True for `self.name(…)` and `Self::name(…)`.
    pub on_self: bool,
    /// Where each argument comes from, where that is known.
    pub arguments: Vec<Option<Origin>>,
}

/// An argument of any call, with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    pub line: u32,
    /// The argument as written, without a leading `&` and without spaces.
    pub written: String,
    pub origin: Origin,
}

/// What is done with a value at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UseKind {
    /// Given to `.bind(…)` or `.push_bind(…)`: a parameter of a database
    /// query.
    QueryParameter,
    /// An argument of a logging macro: `info!`, `debug!`, `warn!`, …
    Logged,
    /// An argument of `format!`, `write!`, `println!` and the like.
    Formatted,
}

/// A value put to use, with what was done to it on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Used {
    pub line: u32,
    pub kind: UseKind,
    pub origin: Origin,
    /// Functions and methods the value went through first, in order:
    /// `["hex::decode", "ok"]` for `hex::decode(&e.pubkey).ok()`.
    pub through: Vec<String>,
    /// For a query parameter bound with `.bind`: which one, and of what.
    pub query: Option<Bound>,
}

/// A value bound to a query: `sqlx::query("… $1 … $2").bind(a).bind(b)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    /// 1 for the first `.bind` of the chain.
    pub position: u32,
    /// The text of the query, when the chain starts at a call such as
    /// `sqlx::query("…")` whose argument is a string literal, with the
    /// line the literal starts on.
    pub sql: Option<(String, u32)>,
}

/// Where a chain of `.bind` calls starts and how many come before this
/// one. `receiver` is what this `.bind` is called on.
fn bound(receiver: &Expr, texts: &BTreeMap<String, (String, u32)>) -> Bound {
    let mut position = 1;
    let mut at = unwrapped(receiver);
    loop {
        match at {
            Expr::MethodCall(call) => {
                if call.method == "bind" {
                    position += 1;
                }
                at = unwrapped(&call.receiver);
            }
            Expr::Call(call) => {
                let named_query = matches!(&*call.func, Expr::Path(path)
                    if path.path.segments.last().is_some_and(|s| s.ident.to_string().starts_with("query")));
                let sql = match call.args.first().map(unwrapped) {
                    Some(Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(text),
                        ..
                    })) if named_query => Some((text.value(), text.span().start().line as u32)),
                    // A local given the text by `let` before.
                    Some(other) if named_query => {
                        single_name(other).and_then(|name| texts.get(&name).cloned())
                    }
                    _ => None,
                };
                return Bound { position, sql };
            }
            _ => {
                return Bound {
                    position,
                    sql: None,
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// The type of the `impl` block the function is in, if any.
    pub self_type: Option<String>,
    pub line: u32,
    pub line_end: u32,
    /// Parameter names, without `self`, and the name of each one's type
    /// where it is a plain type.
    pub params: Vec<(String, Option<String>)>,
    pub compared: Vec<Compared>,
    pub calls: Vec<LocalCall>,
    pub passed: Vec<Passed>,
    pub used: Vec<Used>,
    /// Where the value of the function's last expression comes from:
    /// `Event.pubkey` for `fn author(&self) -> &str { &self.pubkey }`.
    pub returns: Option<Origin>,
    pub length_checks: Vec<LengthChecked>,
    pub parsed_as: Vec<ParsedAs>,
    pub configured: Vec<Configured>,
    /// Methods called on something other than `self`, by name and line.
    /// Whose method each is, is not known: types are not inferred.
    pub methods_called: Vec<(u32, String)>,
    /// Values split at a separator written in the call.
    pub splits: Vec<SplitOn>,
}

/// Methods that hand out a field of their own type: (type, method) to
/// the field's name.
pub type Getters = BTreeMap<(String, String), String>;

/// Methods that take a string apart at a separator.
const SPLITS: &[&str] = &[
    "split",
    "rsplit",
    "splitn",
    "rsplitn",
    "split_once",
    "rsplit_once",
    "split_terminator",
];

/// Methods whose result is still the value they were called on, as far as
/// its origin goes.
const SAME_VALUE: &[&str] = &[
    "clone",
    "as_ref",
    "as_mut",
    "as_str",
    "as_deref",
    "as_slice",
    "as_bytes",
    "to_string",
    "to_owned",
    "to_vec",
    "iter",
    "iter_mut",
    "into_iter",
    "unwrap",
    "borrow",
    "deref",
    "cloned",
    "copied",
];

const COMPARISONS: &[&str] = &["starts_with", "ends_with", "contains", "eq", "ne"];

fn unwrapped(mut expr: &Expr) -> &Expr {
    loop {
        expr = match expr {
            Expr::Reference(inner) => &inner.expr,
            Expr::Paren(inner) => &inner.expr,
            Expr::Group(inner) => &inner.expr,
            Expr::Try(inner) => &inner.expr,
            Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Deref(_)) => &unary.expr,
            other => return other,
        };
    }
}

fn single_name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) if path.qself.is_none() => path.path.get_ident().map(|i| i.to_string()),
        _ => None,
    }
}

/// The one name a pattern binds, looking through `Some(x)`, `&x` and a
/// type annotation. Patterns that bind several names give `None`.
fn bound_name(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(ident) => Some(ident.ident.to_string()),
        Pat::Type(typed) => bound_name(&typed.pat),
        Pat::Reference(reference) => bound_name(&reference.pat),
        Pat::Paren(inner) => bound_name(&inner.pat),
        Pat::TupleStruct(tuple) if tuple.elems.len() == 1 => bound_name(&tuple.elems[0]),
        _ => None,
    }
}

fn written(expr: &Expr) -> String {
    unwrapped(expr)
        .to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

struct State {
    function: Function,
    /// What each local name stands for.
    names: BTreeMap<String, Origin>,
    /// The written type of each parameter.
    types: BTreeMap<String, String>,
    /// Local names that hold a value after it went through something:
    /// `blob` after `let blob = hex::decode(&e.pubkey).ok();`.
    derived: BTreeMap<String, (Origin, Vec<String>)>,
    /// Enum variants matched around the place being read.
    guards: Vec<String>,
    /// Local names given a string literal by `let`, with the literal's
    /// line: `q` after `let q = "INSERT …";`.
    texts: BTreeMap<String, (String, u32)>,
    /// Local names that a `for` loop gives each entry of a list field.
    entries: BTreeSet<String>,
}

/// `Enum::Variant` when a pattern matches one variant of an enum.
fn variant_of(pat: &Pat) -> Option<String> {
    let path = match pat {
        Pat::TupleStruct(tuple) => &tuple.path,
        Pat::Struct(fields) => &fields.path,
        Pat::Path(path) => &path.path,
        Pat::Reference(reference) => return variant_of(&reference.pat),
        Pat::Paren(inner) => return variant_of(&inner.pat),
        _ => return None,
    };
    let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match names.as_slice() {
        [.., owner, variant] => Some(format!("{owner}::{variant}")),
        _ => None,
    }
}

/// Every name a pattern binds inside a variant of an enum, with that
/// variant. `Some` and `Ok` are looked through.
fn variant_bindings(pat: &Pat, inside: Option<&str>, found: &mut Vec<(String, String)>) {
    match pat {
        Pat::Ident(ident) => {
            if let Some(variant) = inside {
                found.push((ident.ident.to_string(), variant.to_string()));
            }
        }
        Pat::TupleStruct(tuple) => {
            let own = variant_of(pat);
            let inside = own.as_deref().or(inside);
            for element in &tuple.elems {
                variant_bindings(element, inside, found);
            }
        }
        Pat::Tuple(tuple) => {
            for element in &tuple.elems {
                variant_bindings(element, inside, found);
            }
        }
        Pat::Reference(reference) => variant_bindings(&reference.pat, inside, found),
        Pat::Paren(inner) => variant_bindings(&inner.pat, inside, found),
        Pat::Type(typed) => variant_bindings(&typed.pat, inside, found),
        _ => {}
    }
}

/// The type a value is declared as, looking through `Result`.
fn declared_type(ty: &syn::Type) -> Option<String> {
    if let syn::Type::Path(path) = ty {
        let last = path.path.segments.last()?;
        if last.ident == "Result" {
            let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
                return None;
            };
            let first = arguments.args.iter().find_map(|a| match a {
                syn::GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })?;
            return innermost(first).map(|(name, _)| name);
        }
    }
    innermost(ty).map(|(name, _)| name)
}

/// A call to one of `serde_json`'s parse functions, under `?`, `.await`
/// and result-handling methods, with the type named by a turbofish if
/// there is one.
fn json_parse(expr: &Expr) -> Option<(&Expr, Option<String>)> {
    match unwrapped(expr) {
        Expr::MethodCall(call) => json_parse(&call.receiver),
        Expr::Await(inner) => json_parse(&inner.base),
        Expr::Call(call) if call.args.len() == 1 => {
            let Expr::Path(path) = &*call.func else {
                return None;
            };
            let segments = &path.path.segments;
            let last = segments.last()?;
            let parses = ["from_str", "from_slice", "from_value", "from_reader"]
                .contains(&last.ident.to_string().as_str());
            if !parses || !segments.iter().any(|s| s.ident == "serde_json") {
                return None;
            }
            let named = match &last.arguments {
                syn::PathArguments::AngleBracketed(arguments) => {
                    arguments.args.iter().find_map(|a| match a {
                        syn::GenericArgument::Type(ty) => declared_type(ty),
                        _ => None,
                    })
                }
                _ => None,
            };
            Some((&call.args[0], named))
        }
        _ => None,
    }
}

#[derive(Default)]
struct FlowCollector {
    getters: Getters,
    self_type: Option<String>,
    open: Vec<State>,
    done: Vec<Function>,
}

impl FlowCollector {
    fn origin(&self, expr: &Expr) -> Option<Origin> {
        let state = self.open.last()?;
        match unwrapped(expr) {
            Expr::Field(field) => {
                let syn::Member::Named(name) = &field.member else {
                    return None;
                };
                let base = single_name(unwrapped(&field.base))?;
                let owner = if base == "self" {
                    state.function.self_type.clone()?
                } else {
                    state.types.get(&base)?.clone()
                };
                Some(Origin::Field {
                    owner,
                    name: name.to_string(),
                })
            }
            // `note.signer()` where `signer` hands out a field of its type.
            Expr::MethodCall(call) if call.args.is_empty() && self.getter(call).is_some() => {
                self.getter(call)
            }
            Expr::MethodCall(call) if SAME_VALUE.contains(&call.method.to_string().as_str()) => {
                self.origin(&call.receiver)
            }
            // `tag[1]`, where `tag` is an entry of a list field.
            Expr::Index(index) => {
                let base = single_name(unwrapped(&index.expr))?;
                let Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(position),
                    ..
                }) = unwrapped(&index.index)
                else {
                    return None;
                };
                match (state.entries.contains(&base), state.names.get(&base)) {
                    (true, Some(Origin::Field { owner, name })) => Some(Origin::Part {
                        owner: owner.clone(),
                        name: name.clone(),
                        position: position.base10_parse().ok()?,
                    }),
                    _ => None,
                }
            }
            other => state.names.get(&single_name(other)?).cloned(),
        }
    }

    /// Where a value comes from when it may have been transformed on
    /// the way: through any method, or through a library function that
    /// takes it as its only argument.
    fn carried(&self, expr: &Expr) -> Option<(Origin, Vec<String>)> {
        if let Some(origin) = self.origin(expr) {
            return Some((origin, Vec::new()));
        }
        match unwrapped(expr) {
            Expr::MethodCall(call) => {
                let (origin, mut through) = self.carried(&call.receiver)?;
                let method = call.method.to_string();
                if !SAME_VALUE.contains(&method.as_str()) {
                    through.push(method);
                }
                Some((origin, through))
            }
            Expr::Call(call) if call.args.len() == 1 => {
                let Expr::Path(path) = &*call.func else {
                    return None;
                };
                let name: Vec<String> = path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect();
                // `Some(x)` and `Ok(x)` wrap; they do not transform.
                let wrapper = matches!(name.as_slice(), [one] if one == "Some" || one == "Ok");
                if name.len() < 2 && !wrapper {
                    return None;
                }
                let (origin, mut through) = self.carried(&call.args[0])?;
                if !wrapper {
                    through.push(name.join("::"));
                }
                Some((origin, through))
            }
            other => self.open.last()?.derived.get(&single_name(other)?).cloned(),
        }
    }

    /// Names written inside the format string itself: `{pubkey}` and
    /// `{pubkey:?}` in `format!("key {pubkey}")`.
    fn captured(&mut self, kind: UseKind, arguments: &Punctuated<Expr, syn::Token![,]>) {
        let Some(text) = arguments.iter().find_map(|a| match unwrapped(a) {
            Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(text),
                ..
            }) => Some(text),
            _ => None,
        }) else {
            return;
        };
        let line = text.span().start().line as u32;
        let value = text.value();
        let mut rest = value.as_str();
        while let Some(open) = rest.find('{') {
            rest = &rest[open + 1..];
            // `{{` is a brace, not a placeholder.
            if let Some(after) = rest.strip_prefix('{') {
                rest = after;
                continue;
            }
            let end = rest.find(['}', ':']).unwrap_or(rest.len());
            let name = &rest[..end];
            rest = &rest[end..];
            let is_name = name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !is_name {
                continue;
            }
            let Ok(expr) = syn::parse_str::<Expr>(name) else {
                continue;
            };
            let Some((origin, through)) = self.carried(&expr) else {
                continue;
            };
            if let Some(state) = self.open.last_mut() {
                state.function.used.push(Used {
                    line,
                    kind,
                    origin,
                    through,
                    query: None,
                });
            }
        }
    }

    fn put_to_use<'a>(&mut self, kind: UseKind, arguments: impl Iterator<Item = &'a Expr>) {
        self.put_to_use_in(kind, arguments, None);
    }

    fn put_to_use_in<'a>(
        &mut self,
        kind: UseKind,
        arguments: impl Iterator<Item = &'a Expr>,
        query: Option<Bound>,
    ) {
        for argument in arguments {
            let Some((origin, through)) = self.carried(argument) else {
                continue;
            };
            if let Some(state) = self.open.last_mut() {
                state.function.used.push(Used {
                    line: argument.span().start().line as u32,
                    kind,
                    origin,
                    through,
                    query: query.clone(),
                });
            }
        }
    }

    /// `let Event { pubkey, sig: s, .. } = …`: the pattern names the type,
    /// so each name it binds is that type's field, whatever the value.
    fn bind_fields(&mut self, pat: &Pat) -> bool {
        let pat = match pat {
            Pat::Reference(reference) => &*reference.pat,
            other => other,
        };
        let (Pat::Struct(fields), Some(state)) = (pat, self.open.last_mut()) else {
            return false;
        };
        let Some(owner) = fields.path.segments.last().map(|s| s.ident.to_string()) else {
            return false;
        };
        for field in &fields.fields {
            let (syn::Member::Named(member), Some(name)) = (&field.member, bound_name(&field.pat))
            else {
                continue;
            };
            state.types.remove(&name);
            state.derived.remove(&name);
            state.names.insert(
                name,
                Origin::Field {
                    owner: owner.clone(),
                    name: member.to_string(),
                },
            );
        }
        true
    }

    fn bind_value(&mut self, pat: &Pat, value: &Expr) {
        if self.bind_fields(pat) {
            return;
        }
        let origin = self.origin(value);
        let derived = if origin.is_none() {
            self.carried(value)
        } else {
            None
        };
        self.bind(pat, origin);
        if let (Some(name), Some(state)) = (bound_name(pat), self.open.last_mut()) {
            match derived {
                Some(derived) => state.derived.insert(name, derived),
                None => state.derived.remove(&name),
            };
        }
    }

    fn getter(&self, call: &syn::ExprMethodCall) -> Option<Origin> {
        let state = self.open.last()?;
        let base = single_name(unwrapped(&call.receiver))?;
        let owner = if base == "self" {
            state.function.self_type.clone()?
        } else {
            state.types.get(&base)?.clone()
        };
        let field = self
            .getters
            .get(&(owner.clone(), call.method.to_string()))?;
        Some(Origin::Field {
            owner,
            name: field.clone(),
        })
    }

    fn returns(&mut self, block: &syn::Block) {
        let origin = match block.stmts.last() {
            Some(syn::Stmt::Expr(expr, None)) => self.origin(expr),
            _ => None,
        };
        if let Some(state) = self.open.last_mut() {
            state.function.returns = origin;
        }
    }

    fn bind(&mut self, pat: &Pat, origin: Option<Origin>) {
        let (Some(name), Some(state)) = (bound_name(pat), self.open.last_mut()) else {
            return;
        };
        // A parameter that is bound again no longer has its written type.
        state.types.remove(&name);
        match origin {
            Some(origin) => state.names.insert(name, origin),
            None => state.names.remove(&name),
        };
    }

    fn compare(&mut self, left: &Expr, right: &Expr, how: &str, line: u32) {
        let (Some(left), Some(right)) = (self.origin(left), self.origin(right)) else {
            return;
        };
        if let (true, Some(state)) = (left != right, self.open.last_mut()) {
            state.function.compared.push(Compared {
                line,
                left,
                right,
                how: how.to_string(),
            });
        }
    }

    /// As [`Self::origin`]; failing that, the last name of a field chain.
    fn origin_or_named(&self, expr: &Expr) -> Option<Origin> {
        self.origin(expr).or_else(|| match unwrapped(expr) {
            Expr::Field(field) => match &field.member {
                syn::Member::Named(name) => Some(Origin::Named(name.to_string())),
                syn::Member::Unnamed(_) => None,
            },
            Expr::MethodCall(call) if SAME_VALUE.contains(&call.method.to_string().as_str()) => {
                self.origin_or_named(&call.receiver)
            }
            // `limits.max_len as usize`: the same limit, as another type.
            Expr::Cast(cast) => self.origin_or_named(&cast.expr),
            // A constant, by the way it is written: MAX_EVENT_BYTES or
            // limits::MAX_EVENT_BYTES. A lower-case name is a local whose
            // value is not known, and is not matched by its name.
            Expr::Path(path) => path
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .filter(|name| {
                    name.chars().any(|c| c.is_ascii_uppercase())
                        && name
                            .chars()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
                })
                .map(Origin::Named),
            _ => None,
        })
    }

    fn length_check(&mut self, binary: &syn::ExprBinary) {
        // The operator as written, and as read with the sides swapped.
        let (as_written, swapped) = match binary.op {
            BinOp::Lt(_) => ("<", ">"),
            BinOp::Le(_) => ("<=", ">="),
            BinOp::Gt(_) => (">", "<"),
            BinOp::Ge(_) => (">=", "<="),
            _ => return,
        };
        let length_of = |expr: &Expr| match unwrapped(expr) {
            Expr::MethodCall(call) if call.method == "len" && call.args.is_empty() => {
                self.origin(&call.receiver)
            }
            _ => None,
        };
        let found = match (length_of(&binary.left), length_of(&binary.right)) {
            (Some(subject), None) => self
                .origin_or_named(&binary.right)
                .map(|limit| (subject, limit, as_written)),
            (None, Some(subject)) => self
                .origin_or_named(&binary.left)
                .map(|limit| (subject, limit, swapped)),
            _ => None,
        };
        if let (Some((subject, limit, operator)), Some(state)) = (found, self.open.last_mut()) {
            state.function.length_checks.push(LengthChecked {
                line: binary.span().start().line as u32,
                subject,
                limit,
                operator: operator.to_string(),
                within: state.guards.clone(),
            });
        }
    }

    /// A parse that is the value of the function: its type is the one
    /// the function says it returns.
    fn parse_returned(&mut self, sig: &syn::Signature, block: &syn::Block) {
        let syn::ReturnType::Type(_, ty) = &sig.output else {
            return;
        };
        let declared = declared_type(ty);
        if let Some(syn::Stmt::Expr(tail, None)) = block.stmts.last() {
            self.parse_target(tail, declared);
        }
    }

    fn parse_target(&mut self, value: &Expr, declared: Option<String>) {
        let Some((text, named)) = json_parse(value) else {
            return;
        };
        let (Some(type_name), Some(subject)) = (named.or(declared), self.origin(text)) else {
            return;
        };
        if let Some(state) = self.open.last_mut() {
            let parsed = ParsedAs {
                line: text.span().start().line as u32,
                subject,
                type_name,
            };
            if !state.function.parsed_as.contains(&parsed) {
                state.function.parsed_as.push(parsed);
            }
        }
    }

    /// Names bound inside an enum variant, where nothing else is known
    /// about them, stand for that variant's payload.
    fn bind_variants(&mut self, pat: &Pat) {
        let mut found = Vec::new();
        variant_bindings(pat, None, &mut found);
        let Some(state) = self.open.last_mut() else {
            return;
        };
        for (name, variant) in found {
            // A field keeps its meaning; a bare parameter, or nothing,
            // gives way to the variant the name was taken out of.
            if matches!(state.names.get(&name), None | Some(Origin::Param(_))) {
                state.types.remove(&name);
                state.derived.remove(&name);
                state.names.insert(name, Origin::Variant(variant));
            }
        }
    }

    fn guarded(&mut self, guard: Option<String>, visit: impl FnOnce(&mut Self)) {
        let pushed = match (guard, self.open.last_mut()) {
            (Some(guard), Some(state)) => {
                state.guards.push(guard);
                true
            }
            _ => false,
        };
        visit(self);
        if let (true, Some(state)) = (pushed, self.open.last_mut()) {
            state.guards.pop();
        }
    }

    fn pass<'a>(&mut self, arguments: impl Iterator<Item = &'a Expr>) -> Vec<Option<Origin>> {
        let mut origins = Vec::new();
        for argument in arguments {
            let origin = self.origin_or_named(argument);
            if let (Some(origin), Some(state)) = (&origin, self.open.last_mut()) {
                state.function.passed.push(Passed {
                    line: argument.span().start().line as u32,
                    written: written(argument),
                    origin: origin.clone(),
                });
            }
            origins.push(origin);
        }
        origins
    }

    fn function(&mut self, signature: &syn::Signature, span: proc_macro2::Span) {
        let mut names = BTreeMap::new();
        let mut types = BTreeMap::new();
        let mut params = Vec::new();
        for input in &signature.inputs {
            let syn::FnArg::Typed(typed) = input else {
                continue;
            };
            let name = bound_name(&typed.pat).unwrap_or_default();
            let type_name = innermost(&typed.ty).map(|(name, _)| name);
            if !name.is_empty() {
                names.insert(name.clone(), Origin::Param(params.len()));
                if let Some(type_name) = &type_name {
                    types.insert(name.clone(), type_name.clone());
                }
            }
            params.push((name, type_name));
        }
        self.open.push(State {
            function: Function {
                name: signature.ident.to_string(),
                self_type: self.self_type.clone(),
                line: span.start().line as u32,
                line_end: span.end().line as u32,
                params,
                compared: Vec::new(),
                calls: Vec::new(),
                passed: Vec::new(),
                used: Vec::new(),
                returns: None,
                length_checks: Vec::new(),
                parsed_as: Vec::new(),
                configured: Vec::new(),
                methods_called: Vec::new(),
                splits: Vec::new(),
            },
            names,
            types,
            derived: BTreeMap::new(),
            guards: Vec::new(),
            texts: BTreeMap::new(),
            entries: BTreeSet::new(),
        });
    }

    fn close(&mut self) {
        if let Some(mut state) = self.open.pop() {
            // A chain of method calls is visited from its end.
            state.function.used.sort_by_key(|u| u.line);
            self.done.push(state.function);
        }
    }
}

impl<'ast> Visit<'ast> for FlowCollector {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        let outer = self.self_type.take();
        self.self_type = innermost(&item.self_ty).map(|(name, _)| name);
        visit::visit_item_impl(self, item);
        self.self_type = outer;
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        // A function inside another has no `self`.
        let outer = if self.open.is_empty() {
            None
        } else {
            self.self_type.take()
        };
        self.function(&item.sig, item.span());
        self.visit_block(&item.block);
        self.parse_returned(&item.sig, &item.block);
        self.returns(&item.block);
        self.close();
        if outer.is_some() {
            self.self_type = outer;
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.function(&item.sig, item.span());
        self.visit_block(&item.block);
        self.parse_returned(&item.sig, &item.block);
        self.returns(&item.block);
        self.close();
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        // The value first: it is read before the name exists.
        visit::visit_local(self, local);
        if let Some(init) = &local.init {
            let declared = match &local.pat {
                Pat::Type(typed) => declared_type(&typed.ty),
                _ => None,
            };
            self.parse_target(&init.expr, declared);
        }
        // A name given a string literal, or given something else later.
        if let (Some(name), Some(state)) = (bound_name(&local.pat), self.open.last_mut()) {
            match local.init.as_ref().map(|init| unwrapped(&init.expr)) {
                Some(Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(text),
                    ..
                })) => {
                    state
                        .texts
                        .insert(name, (text.value(), text.span().start().line as u32));
                }
                _ => {
                    state.texts.remove(&name);
                }
            }
        }
        match &local.init {
            Some(init) => self.bind_value(&local.pat, &init.expr),
            None => self.bind(&local.pat, None),
        }
    }

    fn visit_expr_let(&mut self, expr: &'ast syn::ExprLet) {
        self.visit_expr(&expr.expr);
        self.bind_value(&expr.pat, &expr.expr);
        self.bind_variants(&expr.pat);
    }

    fn visit_expr_for_loop(&mut self, expr: &'ast syn::ExprForLoop) {
        self.visit_expr(&expr.expr);
        let origin = self.origin(&expr.expr);
        let entry = match (&origin, bound_name(&expr.pat)) {
            (Some(Origin::Field { .. }), Some(name)) => Some(name),
            _ => None,
        };
        self.bind(&expr.pat, origin);
        if let (Some(name), Some(state)) = (&entry, self.open.last_mut()) {
            state.entries.insert(name.clone());
        }
        self.visit_block(&expr.body);
        // The name means an entry only inside the loop.
        if let (Some(name), Some(state)) = (&entry, self.open.last_mut()) {
            state.entries.remove(name);
        }
    }

    fn visit_expr_binary(&mut self, binary: &'ast syn::ExprBinary) {
        let how = match binary.op {
            BinOp::Eq(_) => Some("=="),
            BinOp::Ne(_) => Some("!="),
            _ => None,
        };
        if let Some(how) = how {
            self.compare(
                &binary.left,
                &binary.right,
                how,
                binary.span().start().line as u32,
            );
        }
        self.length_check(binary);
        visit::visit_expr_binary(self, binary);
    }

    fn visit_expr_if(&mut self, expr: &'ast syn::ExprIf) {
        let guard = match &*expr.cond {
            Expr::Let(condition) => variant_of(&condition.pat),
            _ => None,
        };
        self.visit_expr(&expr.cond);
        self.guarded(guard, |this| this.visit_block(&expr.then_branch));
        if let Some((_, otherwise)) = &expr.else_branch {
            self.visit_expr(otherwise);
        }
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.bind_variants(&arm.pat);
        self.guarded(variant_of(&arm.pat), |this| visit::visit_arm(this, arm));
    }

    fn visit_expr_struct(&mut self, literal: &'ast syn::ExprStruct) {
        if let Some(struct_name) = literal.path.segments.last().map(|s| s.ident.to_string()) {
            for field in &literal.fields {
                let syn::Member::Named(name) = &field.member else {
                    continue;
                };
                let value = self.origin_or_named(&field.expr);
                if let (Some(value), Some(state)) = (value, self.open.last_mut()) {
                    state.function.configured.push(Configured {
                        line: name.span().start().line as u32,
                        struct_name: struct_name.clone(),
                        field: name.to_string(),
                        value,
                    });
                }
            }
        }
        visit::visit_expr_struct(self, literal);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let method = call.method.to_string();
        let line = call.method.span().start().line as u32;
        // A closure given to a method works on what the method was called
        // on: `list.iter().any(|x| …)`, `option.map_or(true, |x| …)`.
        let receiver = self.origin(&call.receiver);
        for argument in &call.args {
            if let Expr::Closure(closure) = argument {
                if let Some(first) = closure.inputs.first() {
                    self.bind(first, receiver.clone());
                }
            }
        }
        // `token.split('.')`, `rsplitn(2, ".")`, `split_once('.')`: the
        // separator is the last argument.
        if SPLITS.contains(&method.as_str()) {
            let separator = call.args.last().and_then(|a| match unwrapped(a) {
                Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Char(c),
                    ..
                }) => Some(c.value().to_string()),
                Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }) => Some(s.value()),
                _ => None,
            });
            if let (Some(subject), Some(separator), Some(state)) =
                (receiver.clone(), separator, self.open.last_mut())
            {
                state.function.splits.push(SplitOn {
                    line,
                    subject,
                    separator,
                });
            }
        }
        if COMPARISONS.contains(&method.as_str()) && call.args.len() == 1 {
            self.compare(&call.receiver, &call.args[0], &method, line);
        }
        if method == "bind" {
            let none = BTreeMap::new();
            let texts = self.open.last().map_or(&none, |state| &state.texts);
            let query = Some(bound(&call.receiver, texts));
            self.put_to_use_in(UseKind::QueryParameter, call.args.iter(), query);
        } else if method == "push_bind" {
            self.put_to_use(UseKind::QueryParameter, call.args.iter());
        }
        // `tx.execute("… ?1 … ?2", params![a, b])`: the list is the
        // parameters in order, and the text, if it is there, comes first.
        for argument in &call.args {
            let Expr::Macro(list) = unwrapped(argument) else {
                continue;
            };
            if !list
                .mac
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "params")
            {
                continue;
            }
            let Some(values) = macro_arguments(&list.mac) else {
                continue;
            };
            let sql = match call.args.first().map(unwrapped) {
                Some(Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(text),
                    ..
                })) => Some((text.value(), text.span().start().line as u32)),
                Some(other) => single_name(other).and_then(|name| {
                    self.open
                        .last()
                        .and_then(|state| state.texts.get(&name).cloned())
                }),
                None => None,
            };
            for (index, value) in values.iter().enumerate() {
                let query = Some(Bound {
                    position: index as u32 + 1,
                    sql: sql.clone(),
                });
                self.put_to_use_in(UseKind::QueryParameter, std::iter::once(value), query);
            }
        }
        let arguments = self.pass(call.args.iter());
        if single_name(unwrapped(&call.receiver)).as_deref() == Some("self") {
            if let Some(state) = self.open.last_mut() {
                state.function.calls.push(LocalCall {
                    line,
                    callee: method,
                    on_self: true,
                    arguments,
                });
            }
        } else if let Some(state) = self.open.last_mut() {
            state.function.methods_called.push((line, method));
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        // `serde_json::from_str::<T>(text)` names its type by itself.
        let json = matches!(&*call.func, Expr::Path(path)
            if path.path.segments.iter().any(|s| s.ident == "serde_json"));
        if json {
            self.parse_target(&Expr::Call(call.clone()), None);
        }
        let arguments = self.pass(call.args.iter());
        if let Expr::Path(path) = &*call.func {
            let segments: Vec<String> = path
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            let local = match segments.as_slice() {
                [_] => Some(false),
                [first, _] if first == "Self" => Some(true),
                [first, ..] if first == "crate" || first == "super" || first == "self" => {
                    Some(false)
                }
                _ => None,
            };
            if let (Some(on_self), Some(callee), Some(state)) =
                (local, segments.last(), self.open.last_mut())
            {
                state.function.calls.push(LocalCall {
                    line: call.span().start().line as u32,
                    callee: callee.clone(),
                    on_self,
                    arguments,
                });
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(arguments) = macro_arguments(mac) {
            let name = mac
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            let kind = match name.as_str() {
                "trace" | "debug" | "info" | "warn" | "error" | "log" => Some(UseKind::Logged),
                "format" | "write" | "writeln" | "print" | "println" | "eprint" | "eprintln"
                | "format_args" => Some(UseKind::Formatted),
                _ => None,
            };
            if let Some(kind) = kind {
                self.put_to_use(kind, arguments.iter());
                self.captured(kind, &arguments);
            }
            for argument in &arguments {
                self.visit_expr(argument);
            }
        } else {
            // A body that is not a list of expressions: `tokio::select!`
            // and the like. The blocks inside it are read as code.
            for block in macro_blocks(mac) {
                self.visit_block(&block);
            }
        }
    }
}

impl ParsedFile {
    /// Every function and method in the file, with what its text says
    /// about where values come from. Trait declarations are not included.
    pub fn functions(&self) -> Vec<Function> {
        self.functions_with(&Getters::new())
    }

    /// As [`ParsedFile::functions`], reading a call to one of `getters`
    /// as the field it hands out. The getters of a whole system come from
    /// [`getters`] over the functions of all its files.
    pub fn functions_with(&self, getters: &Getters) -> Vec<Function> {
        let mut collector = FlowCollector {
            getters: getters.clone(),
            ..Default::default()
        };
        collector.visit_file(&self.file);
        collector.done.sort_by_key(|f| f.line);
        collector.done
    }
}

/// The methods among `functions` that take nothing but `self` and hand
/// out a field of their own type.
pub fn getters<'a>(functions: impl Iterator<Item = &'a Function>) -> Getters {
    let mut found = Getters::new();
    for function in functions {
        let (Some(self_type), true, Some(Origin::Field { owner, name })) = (
            &function.self_type,
            function.params.is_empty(),
            &function.returns,
        ) else {
            continue;
        };
        if owner == self_type {
            found.insert((self_type.clone(), function.name.clone()), name.clone());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"fn prefix_match(prefixes: &[String], target: &str) -> bool {
    for prefix in prefixes {
        if target.starts_with(prefix) {
            return true;
        }
    }
    false
}

impl ReqFilter {
    fn authors_match(&self, event: &Event) -> bool {
        self.authors
            .as_ref()
            .map_or(true, |vs| prefix_match(vs, &event.pubkey))
    }

    fn delegated(&self, event: &Event) -> bool {
        if let Some(delegated) = &event.delegated_by {
            let wanted = self.owner.clone();
            return *delegated == wanted || self.check(delegated);
        }
        false
    }
}
"#;

    fn field(owner: &str, name: &str) -> Origin {
        Origin::Field {
            owner: owner.to_string(),
            name: name.to_string(),
        }
    }

    fn functions() -> Vec<Function> {
        ParsedFile::parse(SOURCE).unwrap().functions()
    }

    #[test]
    fn a_loop_variable_stands_for_the_list_it_runs_over() {
        let f = &functions()[0];
        assert_eq!(
            (f.name.as_str(), f.self_type.as_deref(), f.line, f.line_end),
            ("prefix_match", None, 1, 8)
        );
        assert_eq!(f.params[1], ("target".to_string(), Some("str".to_string())));
        assert_eq!(
            f.compared,
            [Compared {
                line: 3,
                left: Origin::Param(1),
                right: Origin::Param(0),
                how: "starts_with".to_string()
            }]
        );
    }

    #[test]
    fn a_closure_parameter_stands_for_what_the_method_was_called_on() {
        let f = &functions()[1];
        assert_eq!(
            (f.name.as_str(), f.self_type.as_deref()),
            ("authors_match", Some("ReqFilter"))
        );
        assert_eq!(f.calls.len(), 1);
        assert_eq!(f.calls[0].callee, "prefix_match");
        assert!(!f.calls[0].on_self);
        assert_eq!(
            f.calls[0].arguments,
            [
                Some(field("ReqFilter", "authors")),
                Some(field("Event", "pubkey"))
            ]
        );
        assert!(f.passed.contains(&Passed {
            line: 14,
            written: "event.pubkey".to_string(),
            origin: field("Event", "pubkey")
        }));
    }

    #[test]
    fn names_bound_by_if_let_and_let_and_a_method_on_self() {
        let f = &functions()[2];
        assert_eq!(
            f.compared,
            [Compared {
                line: 20,
                left: field("Event", "delegated_by"),
                right: field("ReqFilter", "owner"),
                how: "==".to_string()
            }]
        );
        assert_eq!(
            f.calls,
            [LocalCall {
                line: 20,
                callee: "check".to_string(),
                on_self: true,
                arguments: vec![Some(field("Event", "delegated_by"))]
            }]
        );
    }

    #[test]
    fn what_is_not_understood_is_left_out() {
        let source = "fn f(a: &A, n: usize) -> bool {\n    let x = compute(a);\n    let y = other.field;\n    x == y || a.items[n] == a.name || lib::deep::call(a.name)\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        // `x` is a result, `other` has no written type, an indexed entry is
        // not followed.
        assert!(f.compared.is_empty());
        // A path into a library is not one of the system's own functions.
        assert_eq!(
            f.calls
                .iter()
                .map(|c| c.callee.as_str())
                .collect::<Vec<_>>(),
            ["compute"]
        );
    }

    #[test]
    fn a_name_bound_again_takes_its_latest_meaning() {
        let source = "fn f(a: &A, b: &B) -> bool {\n    let key = a.key.clone();\n    let key = decode(key);\n    key == b.key\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert!(f.compared.is_empty());
    }

    #[test]
    fn a_field_bound_to_a_query_logged_and_formatted() {
        let source = r#"async fn write(e: &Event, tx: &mut Tx) -> String {
    let blob: Option<Vec<u8>> = hex::decode(&e.pubkey).ok();
    sqlx::query("INSERT INTO event (pub_key, sig) VALUES ($1, $2)")
        .bind(&blob)
        .bind(Some(e.sig.clone()))
        .bind(e.kind as i64)
        .execute(tx)
        .await;
    info!("stored event from {}", e.pubkey);
    format!("/account?pubkey={}", &e.pubkey)
}
"#;
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let used: Vec<(u32, UseKind, &Origin, Vec<&str>)> = f
            .used
            .iter()
            .map(|u| {
                (
                    u.line,
                    u.kind,
                    &u.origin,
                    u.through.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        let key = field("Event", "pubkey");
        let sig = field("Event", "sig");
        assert_eq!(
            used,
            [
                (4, UseKind::QueryParameter, &key, vec!["hex::decode", "ok"]),
                (5, UseKind::QueryParameter, &sig, vec![]),
                (9, UseKind::Logged, &key, vec![]),
                (10, UseKind::Formatted, &key, vec![]),
            ]
        );
    }

    #[test]
    fn a_cast_or_a_result_of_the_systems_own_function_is_not_followed_to_its_use() {
        let source =
            "fn f(e: &Event, q: Query) {\n    q.bind(e.kind as i64).bind(shorten(&e.pubkey));\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert!(f.used.is_empty());
    }

    #[test]
    fn a_pattern_that_names_the_type_binds_its_fields() {
        let source = "impl Filter {\n    fn matches(&self, note: &Note) -> bool {\n        let Note { signer, id: number, .. } = note;\n        self.owners.contains(signer) || self.ids.contains(number)\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let compared: Vec<(&Origin, &Origin)> =
            f.compared.iter().map(|c| (&c.left, &c.right)).collect();
        assert_eq!(
            compared,
            [
                (&field("Filter", "owners"), &field("Note", "signer")),
                (&field("Filter", "ids"), &field("Note", "id")),
            ]
        );
    }

    const GETTER: &str = "impl Note {\n    pub fn signer(&self) -> &str {\n        &self.signer\n    }\n    pub fn size(&self) -> usize {\n        self.signer.len()\n    }\n    pub fn other(&self, n: &Note) -> &str {\n        &n.signer\n    }\n}\nimpl Filter {\n    fn matches(&self, note: &Note) -> bool {\n        self.readers.iter().any(|reader| reader == note.signer())\n    }\n}\n";

    #[test]
    fn a_method_that_hands_out_a_field_is_a_getter() {
        let parsed = ParsedFile::parse(GETTER).unwrap();
        let found = getters(parsed.functions().iter());
        // `size` returns a length and `other` takes an argument.
        assert_eq!(
            found.into_iter().collect::<Vec<_>>(),
            [(
                ("Note".to_string(), "signer".to_string()),
                "signer".to_string()
            )]
        );
    }

    #[test]
    fn a_call_to_a_getter_is_read_as_the_field() {
        let parsed = ParsedFile::parse(GETTER).unwrap();
        let known = getters(parsed.functions().iter());
        let functions = parsed.functions_with(&known);
        let matches = functions.iter().find(|f| f.name == "matches").unwrap();
        assert_eq!(matches.compared.len(), 1);
        assert_eq!(matches.compared[0].left, field("Filter", "readers"));
        assert_eq!(matches.compared[0].right, field("Note", "signer"));
        // Without the getters the call is a result, and is not followed.
        let plain = parsed.functions();
        assert!(plain
            .iter()
            .find(|f| f.name == "matches")
            .unwrap()
            .compared
            .is_empty());
    }

    const CONVERT: &str = r#"fn convert_to_msg(msg: &str, max_bytes: Option<usize>) -> Result<NostrMessage> {
    let parsed_res: Result<NostrMessage> =
        serde_json::from_str(msg).map_err(std::convert::Into::into);
    match parsed_res {
        Ok(m) => {
            if let NostrMessage::EventMsg(_) = m {
                if let Some(max_size) = max_bytes {
                    if msg.len() > max_size && max_size > 0 {
                        return Err(Error::EventMaxLengthError(msg.len()));
                    }
                }
            }
            Ok(m)
        }
        Err(e) => Err(Error::ProtoParseError),
    }
}

fn handle(m: String, settings: &Settings) {
    let _ = convert_to_msg(&m, settings.limits.max_event_bytes);
}
"#;

    #[test]
    fn a_length_checked_against_a_parameter_inside_a_variant() {
        let functions = ParsedFile::parse(CONVERT).unwrap().functions();
        assert_eq!(
            functions[0].length_checks,
            [LengthChecked {
                line: 8,
                subject: Origin::Param(0),
                limit: Origin::Param(1),
                operator: ">".to_string(),
                within: vec!["NostrMessage::EventMsg".to_string()],
            }]
        );
    }

    #[test]
    fn the_type_a_text_is_parsed_into_from_the_declaration_or_a_turbofish() {
        let functions = ParsedFile::parse(CONVERT).unwrap().functions();
        assert_eq!(
            functions[0].parsed_as,
            [ParsedAs {
                line: 3,
                subject: Origin::Param(0),
                type_name: "NostrMessage".to_string()
            }]
        );
        let source = "fn f(body: &str) {\n    let doc = serde_json::from_str::<Document>(body)?;\n    let n: u64 = other::from_str(body);\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.parsed_as,
            [ParsedAs {
                line: 2,
                subject: Origin::Param(0),
                type_name: "Document".to_string()
            }]
        );
    }

    #[test]
    fn a_limit_passed_as_a_field_of_something_keeps_its_name() {
        let functions = ParsedFile::parse(CONVERT).unwrap().functions();
        assert_eq!(
            functions[1].calls[0].arguments,
            [
                Some(Origin::Param(0)),
                Some(Origin::Named("max_event_bytes".to_string()))
            ]
        );
    }

    #[test]
    fn a_length_on_the_right_and_a_comparison_of_two_lengths() {
        let source = "fn f(a: &str, b: &str, cap: usize) -> bool {\n    cap < a.len() || a.len() < b.len()\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(f.length_checks.len(), 1);
        assert_eq!(
            (
                &f.length_checks[0].subject,
                &f.length_checks[0].limit,
                f.length_checks[0].operator.as_str()
            ),
            (&Origin::Param(0), &Origin::Param(2), ">")
        );
        assert!(f.length_checks[0].within.is_empty());
    }

    #[test]
    fn code_inside_a_macro_that_is_not_a_list_of_expressions_is_read() {
        let source = "async fn serve(settings: &Settings, mut stream: Stream) {\n    loop {\n        tokio::select! {\n            _ = shutdown.recv() => { break; },\n            next = stream.next() => {\n                let msg = match next {\n                    Some(Ok(Message::Text(m))) => {\n                        convert_to_msg(&m, settings.limits.max_event_bytes)\n                    },\n                    _ => continue,\n                };\n            },\n        }\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(f.calls.len(), 1);
        assert_eq!(
            (f.calls[0].callee.as_str(), f.calls[0].line),
            ("convert_to_msg", 8)
        );
        assert_eq!(
            f.calls[0].arguments[1],
            Some(Origin::Named("max_event_bytes".to_string()))
        );
    }

    #[test]
    fn a_name_bound_inside_a_variant_stands_for_its_payload() {
        let source = "fn serve(next: Option<Result<Message, Error>>, settings: &Settings) {\n    match next {\n        Some(Ok(Message::Text(m))) => {\n            convert(&m, settings.limits.max_event_bytes);\n        }\n        Some(Ok(Message::Binary(_))) => {}\n        _ => {}\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.calls[0].arguments[0],
            Some(Origin::Variant("Message::Text".to_string()))
        );
    }

    #[test]
    fn a_name_that_already_stands_for_something_keeps_it() {
        // `if let Wrapper::Key(k) = &note.signer` : k is the field.
        let source = "fn f(note: &Note, other: &Reply) -> bool {\n    if let Wrapper::Key(k) = &note.signer {\n        return *k == other.signer;\n    }\n    false\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(f.compared[0].left, field("Note", "signer"));
    }

    #[test]
    fn a_struct_literal_field_given_a_named_value() {
        let source = "fn open(settings: &Settings) {\n    let config = WebSocketConfig {\n        max_send_queue: Some(1024),\n        max_message_size: settings.limits.max_ws_message_bytes,\n        ..Default::default()\n    };\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.configured,
            [Configured {
                line: 4,
                struct_name: "WebSocketConfig".to_string(),
                field: "max_message_size".to_string(),
                value: Origin::Named("max_ws_message_bytes".to_string()),
            }]
        );
    }

    #[test]
    fn a_name_taken_out_of_a_variant_of_a_parameter_stands_for_the_variant() {
        let source = "fn serve(next: Option<Result<Message, Error>>) {\n    if let Some(Ok(Message::Text(m))) = next {\n        receive(&m);\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.calls[0].arguments[0],
            Some(Origin::Variant("Message::Text".to_string()))
        );
    }

    #[test]
    fn a_length_checked_against_a_constant_names_the_constant() {
        let source = "fn read(text: &str, cap: usize) -> bool {\n    let local = cap;\n    text.len() > limits::MAX_NOTE_BYTES || text.len() > unknown\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(f.length_checks.len(), 1);
        assert_eq!(
            f.length_checks[0].limit,
            Origin::Named("MAX_NOTE_BYTES".to_string())
        );
    }

    #[test]
    fn a_parse_that_is_the_functions_value_takes_the_type_it_returns() {
        let source = "fn read(text: &str) -> Result<Note, serde_json::Error> {\n    assert!(MAX_NOTE_BYTES >= text.len());\n    serde_json::from_str(text)\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.parsed_as,
            [ParsedAs {
                line: 3,
                subject: Origin::Param(0),
                type_name: "Note".to_string(),
            }]
        );
        // The check inside assert!, with the sides swapped.
        assert_eq!(f.length_checks[0].operator, "<=");
        assert_eq!(
            f.length_checks[0].limit,
            Origin::Named("MAX_NOTE_BYTES".to_string())
        );
    }

    #[test]
    fn a_bound_value_knows_its_place_and_the_text_of_its_query() {
        let source = "impl Repo {\n    async fn write(&self, e: &Event, id: &[u8]) {\n        sqlx::query(\"INSERT INTO event (id, pub_key) VALUES ($1, $2)\")\n            .bind(id)\n            .bind(hex::decode(&e.pubkey).ok())\n            .execute(&self.conn)\n            .await;\n        let mut q = builder();\n        q.bind(&e.sig);\n        b.push_bind(&e.pubkey);\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let uses: Vec<(u32, Option<Bound>)> =
            f.used.iter().map(|u| (u.line, u.query.clone())).collect();
        assert_eq!(
            uses,
            [
                // The id is a parameter of the function; its place is known too.
                (
                    4,
                    Some(Bound {
                        position: 1,
                        sql: Some((
                            "INSERT INTO event (id, pub_key) VALUES ($1, $2)".to_string(),
                            3
                        )),
                    })
                ),
                (
                    5,
                    Some(Bound {
                        position: 2,
                        sql: Some((
                            "INSERT INTO event (id, pub_key) VALUES ($1, $2)".to_string(),
                            3
                        )),
                    })
                ),
                // A chain that does not start at a query call: place known, text not.
                (
                    9,
                    Some(Bound {
                        position: 1,
                        sql: None
                    })
                ),
                // push_bind appends to a query built in pieces.
                (10, None),
            ]
        );
    }

    #[test]
    fn the_text_of_a_query_held_in_a_local() {
        let source = "async fn write(e: &Event) {\n    let q = \"INSERT INTO t (a) VALUES ($1)\";\n    sqlx::query(q).bind(&e.sig).execute(db).await;\n    let q = other();\n    sqlx::query(q).bind(&e.sig).execute(db).await;\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let texts: Vec<Option<(String, u32)>> = f
            .used
            .iter()
            .map(|u| u.query.clone().unwrap().sql)
            .collect();
        assert_eq!(
            texts,
            [Some(("INSERT INTO t (a) VALUES ($1)".to_string(), 2)), None]
        );
    }

    #[test]
    fn a_position_inside_an_entry_of_a_list_field_is_followed_to_where_it_is_bound() {
        let source = "async fn write(e: &Event) {\n    for tag in e.tags.iter() {\n        let tag_val = &tag[1];\n        sqlx::query(\"INSERT INTO tag (value) VALUES ($1)\")\n            .bind(tag_val.as_bytes())\n            .execute(db)\n            .await;\n        other.bind(hex::decode(tag_val).ok());\n    }\n    let x = &tag[1];\n    other.bind(x);\n    other.bind(&e.tags[1]);\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let part = Origin::Part {
            owner: "Event".to_string(),
            name: "tags".to_string(),
            position: 1,
        };
        let uses: Vec<(u32, &Origin, Vec<&str>)> = f
            .used
            .iter()
            .map(|u| {
                (
                    u.line,
                    &u.origin,
                    u.through.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        // Outside the loop `tag` means nothing, and the second tag of the
        // list is not a position inside an entry.
        assert_eq!(
            uses,
            [(5, &part, vec![]), (8, &part, vec!["hex::decode", "ok"])]
        );
    }

    #[test]
    fn methods_called_on_other_values_are_listed_by_name() {
        let source = "impl V {\n    fn check(&self, nip: &Name) {\n        let url = nip.to_url();\n        self.fetch(url);\n    }\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(f.methods_called, [(3, "to_url".to_string())]);
        assert_eq!(f.calls[0].callee, "fetch");
    }

    #[test]
    fn a_params_list_gives_each_value_its_place_and_the_text_before_it() {
        let source = "fn write(e: &Event, tx: &Tx) {\n    let blob = hex::decode(&e.pubkey).ok();\n    tx.execute(\n        \"INSERT INTO event (kind, author) VALUES (?1, ?2)\",\n        params![e.kind, blob],\n    );\n    stmt.execute(params![&e.sig]);\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let uses: Vec<(u32, &str, Option<Bound>)> = f
            .used
            .iter()
            .map(|u| {
                let Origin::Field { name, .. } = &u.origin else {
                    panic!()
                };
                (u.line, name.as_str(), u.query.clone())
            })
            .collect();
        let text = Some((
            "INSERT INTO event (kind, author) VALUES (?1, ?2)".to_string(),
            4,
        ));
        assert_eq!(
            uses,
            [
                (
                    5,
                    "kind",
                    Some(Bound {
                        position: 1,
                        sql: text.clone()
                    })
                ),
                (
                    5,
                    "pubkey",
                    Some(Bound {
                        position: 2,
                        sql: text
                    })
                ),
                // A prepared statement: the text is somewhere else.
                (
                    7,
                    "sig",
                    Some(Bound {
                        position: 1,
                        sql: None
                    })
                ),
            ]
        );
    }

    #[test]
    fn a_name_written_inside_the_format_string_is_a_use() {
        let source = "fn show(e: &Event) -> String {\n    let author = &e.pubkey;\n    info!(\"from {author:?}, {{author}} {0} {missing}\", 1);\n    format!(\"nostr:{author}\")\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        let uses: Vec<(u32, UseKind)> = f.used.iter().map(|u| (u.line, u.kind)).collect();
        assert_eq!(uses, [(3, UseKind::Logged), (4, UseKind::Formatted)]);
        assert!(f.used.iter().all(|u| u.origin
            == Origin::Field {
                owner: "Event".to_string(),
                name: "pubkey".to_string()
            }));
    }

    #[test]
    fn a_limit_is_read_through_a_cast() {
        let source = "fn check(token: &str, c: &Config) -> bool {\n    token.len() > Config::get().vars.access.token_len_limit as usize\n}\nfn other(body: &[u8]) -> bool {\n    (MAX_BODY as usize) < body.len()\n}\n";
        let functions = ParsedFile::parse(source).unwrap().functions();
        let check = &functions[0].length_checks[0];
        assert_eq!(check.subject, Origin::Param(0));
        assert_eq!(check.limit, Origin::Named("token_len_limit".to_string()));
        assert_eq!(check.operator, ">");
        let other = &functions[1].length_checks[0];
        assert_eq!(other.limit, Origin::Named("MAX_BODY".to_string()));
        assert_eq!(other.operator, ">");
    }

    #[test]
    fn a_value_split_at_a_written_separator_is_recorded() {
        let source = "fn parts(token: &str, e: &Event, sep: char) {\n    let mut split = token.split('.');\n    let pair = e.content.rsplitn(2, \"::\");\n    let unknown = token.split(sep);\n    let words = token.split_whitespace();\n}\n";
        let f = &ParsedFile::parse(source).unwrap().functions()[0];
        assert_eq!(
            f.splits,
            [
                SplitOn {
                    line: 2,
                    subject: Origin::Param(0),
                    separator: ".".to_string()
                },
                SplitOn {
                    line: 3,
                    subject: Origin::Field {
                        owner: "Event".to_string(),
                        name: "content".to_string()
                    },
                    separator: "::".to_string()
                },
            ]
        );
    }
}
