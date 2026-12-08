//! A value-flow graph for each function.
//!
//! For every function in a file this records where each value comes
//! from: which call made it, which argument or field it is, what it was
//! formatted into. Names are resolved while the function is read, so a
//! node stands for a value, not for a name: `let a = f(); let b = a;`
//! gives one node, the call.
//!
//! Nothing is inferred. A borrow, a `?`, an `.await` or a cast is the
//! value it is applied to. Branches of an `if` or a `match` are merged.
//! What this reader does not understand is a node of kind `Unknown`: a
//! value reaching one has gone somewhere that was not followed.
//!
//! The graph says how values are connected. What a call does to a value
//! (encodes it, sends it, stores it) is decided by whoever follows it.

use crate::imports::ImportCollector;
use crate::ParsedFile;
use std::collections::BTreeMap;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, Pat, Stmt};

pub type NodeId = usize;

/// What is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// A path as written: `["KeyPair", "from_seed"]`, `["sign_msg"]`.
    Path(Vec<String>),
    /// A method called on a value.
    Method(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A parameter of the function; `self` is not counted.
    Param {
        index: usize,
        name: String,
        type_name: Option<String>,
    },
    /// `self`.
    SelfValue,
    Call {
        line: u32,
        callee: Callee,
        receiver: Option<NodeId>,
        args: Vec<NodeId>,
    },
    /// `base.name`, `base.0`, or a part bound by a pattern.
    Field {
        base: NodeId,
        name: String,
    },
    /// One element of a collection: `base[i]`, or the name bound by a
    /// `for` loop over it.
    Element {
        base: NodeId,
    },
    /// A struct literal: `Header { name, value: v }`.
    Struct {
        line: u32,
        type_name: String,
        fields: Vec<(String, NodeId)>,
    },
    /// A tuple or an array written out.
    Group(Vec<NodeId>),
    /// A macro whose arguments are expressions: `format!`, `info!`,
    /// `vec!`. `text` is its first string literal, if it has one.
    Macro {
        line: u32,
        name: String,
        text: Option<String>,
        args: Vec<NodeId>,
    },
    /// A closure. Its parameters are `ClosureParam` nodes.
    Closure {
        params: Vec<NodeId>,
        body: Option<NodeId>,
    },
    ClosureParam {
        index: usize,
    },
    /// The value of an `if` or a `match`: one of these.
    Merge(Vec<NodeId>),
    /// A name that is not a local: a constant, a static, a unit value.
    Path(String),
    Literal,
    /// `base.field = value`.
    Stored {
        line: u32,
        base: NodeId,
        field: String,
        value: NodeId,
    },
    /// An expression that uses values and is not followed through: an
    /// operator, a comparison, an assignment to something other than a
    /// name or a field. `what` says which, in words.
    Other {
        line: u32,
        what: &'static str,
        inputs: Vec<NodeId>,
    },
    /// Something this reader does not follow.
    Unknown,
}

/// `what` of an [`Node::Other`] that compares two values.
pub const COMPARISON: &str = "a comparison";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionGraph {
    pub name: String,
    /// The type of the `impl` block the function is in, if any.
    pub self_type: Option<String>,
    pub line: u32,
    pub line_end: u32,
    pub nodes: Vec<Node>,
    /// The node of each parameter, in order, without `self`.
    pub params: Vec<NodeId>,
    /// Every value the function can hand back.
    pub returns: Vec<NodeId>,
    /// Types written on a `let`: `let key: KeyPair = …`.
    pub declared: BTreeMap<NodeId, String>,
}

impl FunctionGraph {
    /// Nodes that take `id` as an input, with how: the call it is the
    /// receiver or an argument of, the field read from it, and so on.
    pub fn users(&self, id: NodeId) -> Vec<NodeId> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| inputs(node).contains(&id))
            .map(|(user, _)| user)
            .collect()
    }
}

/// The nodes a node is made from.
pub fn inputs(node: &Node) -> Vec<NodeId> {
    match node {
        Node::Call { receiver, args, .. } => receiver.iter().chain(args).copied().collect(),
        Node::Field { base, .. } | Node::Element { base } => vec![*base],
        Node::Struct { fields, .. } => fields.iter().map(|(_, id)| *id).collect(),
        Node::Group(items) | Node::Merge(items) => items.clone(),
        Node::Macro { args, .. } => args.clone(),
        Node::Closure { params, body } => params.iter().chain(body).copied().collect(),
        Node::Stored { value, .. } => vec![*value],
        Node::Other { inputs, .. } => inputs.clone(),
        Node::Param { .. }
        | Node::SelfValue
        | Node::ClosureParam { .. }
        | Node::Path(_)
        | Node::Literal
        | Node::Unknown => Vec::new(),
    }
}

/// The method name given to a call of a local value: `f(x)` where `f` is
/// a parameter or a closure.
pub const CALL_OF_A_VALUE: &str = "<call>";

/// Wrappers a pattern looks through: the value inside `Some(x)` is the
/// value matched, as far as following it goes.
const TRANSPARENT_VARIANTS: &[&str] = &["Some", "Ok", "Err"];

struct Builder {
    /// The type of the `impl` block, for `Self { … }`.
    self_type: Option<String>,
    nodes: Vec<Node>,
    scopes: Vec<BTreeMap<String, NodeId>>,
    returns: Vec<NodeId>,
    declared: BTreeMap<NodeId, String>,
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Reference(reference) => type_name(&reference.elem),
        syn::Type::Paren(paren) => type_name(&paren.elem),
        syn::Type::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    }
}

impl Builder {
    fn push(&mut self, node: Node) -> NodeId {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    fn lookup(&self, name: &str) -> Option<NodeId> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    fn set(&mut self, name: String, id: NodeId) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, id);
        }
    }

    /// Gives a new value to a name that is already bound, in the scope
    /// that holds it.
    fn reassign(&mut self, name: &str, id: NodeId) {
        match self.scopes.iter_mut().rev().find(|s| s.contains_key(name)) {
            Some(scope) => {
                scope.insert(name.to_string(), id);
            }
            None => self.set(name.to_string(), id),
        }
    }

    fn scoped<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(BTreeMap::new());
        let out = work(self);
        self.scopes.pop();
        out
    }

    fn bind(&mut self, pat: &Pat, value: NodeId) {
        match pat {
            Pat::Ident(ident) => {
                self.set(ident.ident.to_string(), value);
                if let Some((_, sub)) = &ident.subpat {
                    self.bind(sub, value);
                }
            }
            Pat::Reference(reference) => self.bind(&reference.pat, value),
            Pat::Paren(paren) => self.bind(&paren.pat, value),
            Pat::Type(typed) => {
                if let Some(name) = type_name(&typed.ty) {
                    self.declared.insert(value, name);
                }
                self.bind(&typed.pat, value);
            }
            Pat::Tuple(tuple) => {
                for (index, element) in tuple.elems.iter().enumerate() {
                    let part = self.push(Node::Field {
                        base: value,
                        name: index.to_string(),
                    });
                    self.bind(element, part);
                }
            }
            Pat::TupleStruct(variant) => {
                let last = variant
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                let transparent =
                    TRANSPARENT_VARIANTS.contains(&last.as_str()) && variant.elems.len() == 1;
                for (index, element) in variant.elems.iter().enumerate() {
                    let part = if transparent {
                        value
                    } else {
                        self.push(Node::Field {
                            base: value,
                            name: format!("{last}.{index}"),
                        })
                    };
                    self.bind(element, part);
                }
            }
            Pat::Struct(fields) => {
                for field in &fields.fields {
                    let syn::Member::Named(name) = &field.member else {
                        continue;
                    };
                    let part = self.push(Node::Field {
                        base: value,
                        name: name.to_string(),
                    });
                    self.bind(&field.pat, part);
                }
            }
            Pat::Slice(slice) => {
                for element in &slice.elems {
                    let part = self.push(Node::Element { base: value });
                    self.bind(element, part);
                }
            }
            Pat::Or(or) => {
                if let Some(first) = or.cases.first() {
                    self.bind(first, value);
                }
            }
            _ => {}
        }
    }

    fn block(&mut self, block: &syn::Block) -> NodeId {
        self.scoped(|b| {
            let mut last = None;
            for statement in &block.stmts {
                last = None;
                match statement {
                    Stmt::Local(local) => {
                        let value = match &local.init {
                            Some(init) => {
                                let value = b.expr(&init.expr);
                                // `let … else { … }`: the else branch leaves.
                                if let Some((_, diverge)) = &init.diverge {
                                    b.expr(diverge);
                                }
                                value
                            }
                            None => b.push(Node::Unknown),
                        };
                        b.bind(&local.pat, value);
                    }
                    Stmt::Expr(expr, semicolon) => {
                        let value = b.expr(expr);
                        if semicolon.is_none() {
                            last = Some(value);
                        }
                    }
                    Stmt::Macro(statement) => {
                        b.macro_call(&statement.mac);
                    }
                    Stmt::Item(_) => {}
                }
            }
            last.unwrap_or_else(|| b.push(Node::Unknown))
        })
    }

    fn macro_call(&mut self, mac: &syn::Macro) -> NodeId {
        let line = mac.path.span().start().line as u32;
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        let Ok(arguments) =
            mac.parse_body_with(Punctuated::<Expr, syn::Token![,]>::parse_terminated)
        else {
            // A macro with its own syntax. What is inside is not read.
            return self.push(Node::Unknown);
        };
        let mut text = None;
        let mut args = Vec::new();
        for argument in &arguments {
            // `name = value` in a format macro is the value.
            let argument = match argument {
                Expr::Assign(assign) => &*assign.right,
                other => other,
            };
            if let Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(literal),
                ..
            }) = argument
            {
                if text.is_none() {
                    text = Some(literal.value());
                    continue;
                }
            }
            args.push(self.expr(argument));
        }
        // Names written inside the text itself: `{sig}`, `{sig:?}`.
        if let Some(text) = &text {
            for name in captured_names(text) {
                if let Some(id) = self.lookup(&name) {
                    args.push(id);
                }
            }
        }
        self.push(Node::Macro {
            line,
            name,
            text,
            args,
        })
    }

    fn expr(&mut self, expr: &Expr) -> NodeId {
        match expr {
            Expr::Paren(inner) => self.expr(&inner.expr),
            Expr::Group(inner) => self.expr(&inner.expr),
            Expr::Reference(inner) => self.expr(&inner.expr),
            Expr::Try(inner) => self.expr(&inner.expr),
            Expr::Await(inner) => self.expr(&inner.base),
            Expr::Cast(inner) => self.expr(&inner.expr),
            Expr::Unary(unary) => {
                let inner = self.expr(&unary.expr);
                if matches!(unary.op, syn::UnOp::Deref(_)) {
                    inner
                } else {
                    self.push(Node::Unknown)
                }
            }
            Expr::Path(path) => {
                if let Some(ident) = path.path.get_ident() {
                    let name = ident.to_string();
                    if name == "self" {
                        return match self.lookup("self") {
                            Some(id) => id,
                            None => self.push(Node::SelfValue),
                        };
                    }
                    if let Some(id) = self.lookup(&name) {
                        return id;
                    }
                }
                let written = path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");
                self.push(Node::Path(written))
            }
            Expr::Lit(_) => self.push(Node::Literal),
            Expr::Field(field) => {
                let base = self.expr(&field.base);
                let name = match &field.member {
                    syn::Member::Named(name) => name.to_string(),
                    syn::Member::Unnamed(index) => index.index.to_string(),
                };
                self.push(Node::Field { base, name })
            }
            Expr::Index(index) => {
                let base = self.expr(&index.expr);
                self.expr(&index.index);
                self.push(Node::Element { base })
            }
            Expr::MethodCall(call) => {
                let receiver = self.expr(&call.receiver);
                let args = call.args.iter().map(|a| self.expr(a)).collect();
                self.push(Node::Call {
                    line: call.method.span().start().line as u32,
                    callee: Callee::Method(call.method.to_string()),
                    receiver: Some(receiver),
                    args,
                })
            }
            Expr::Call(call) => {
                // A call of a local value, such as a closure handed in:
                // `f(&text)`. Written as the method `<call>` on it.
                if let Expr::Path(path) = &*call.func {
                    let local = path
                        .path
                        .get_ident()
                        .and_then(|ident| self.lookup(&ident.to_string()));
                    if let Some(local) = local {
                        let args = call.args.iter().map(|a| self.expr(a)).collect();
                        return self.push(Node::Call {
                            line: call.func.span().start().line as u32,
                            callee: Callee::Method(CALL_OF_A_VALUE.to_string()),
                            receiver: Some(local),
                            args,
                        });
                    }
                }
                let callee = match &*call.func {
                    Expr::Path(path) => Callee::Path(
                        path.path
                            .segments
                            .iter()
                            .map(|s| s.ident.to_string())
                            .collect(),
                    ),
                    other => {
                        self.expr(other);
                        Callee::Path(vec!["<value>".to_string()])
                    }
                };
                let args = call.args.iter().map(|a| self.expr(a)).collect();
                self.push(Node::Call {
                    line: call.func.span().start().line as u32,
                    callee,
                    receiver: None,
                    args,
                })
            }
            Expr::Macro(mac) => self.macro_call(&mac.mac),
            Expr::Struct(literal) => {
                let type_name = literal
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                // `Self { … }` is the type of the block it is written in.
                let type_name = match (&self.self_type, type_name.as_str()) {
                    (Some(own), "Self") => own.clone(),
                    _ => type_name,
                };
                let fields = literal
                    .fields
                    .iter()
                    .filter_map(|f| {
                        let syn::Member::Named(name) = &f.member else {
                            return None;
                        };
                        Some((name.to_string(), self.expr(&f.expr)))
                    })
                    .collect();
                if let Some(rest) = &literal.rest {
                    self.expr(rest);
                }
                self.push(Node::Struct {
                    line: literal.path.span().start().line as u32,
                    type_name,
                    fields,
                })
            }
            Expr::Tuple(tuple) => {
                let items = tuple.elems.iter().map(|e| self.expr(e)).collect();
                self.push(Node::Group(items))
            }
            Expr::Array(array) => {
                let items = array.elems.iter().map(|e| self.expr(e)).collect();
                self.push(Node::Group(items))
            }
            Expr::Block(block) => self.block(&block.block),
            Expr::Unsafe(block) => self.block(&block.block),
            Expr::Async(block) => self.block(&block.block),
            Expr::If(branch) => {
                // `if let PAT = value` binds inside the branch.
                let then = self.scoped(|b| {
                    b.expr(&branch.cond);
                    b.block(&branch.then_branch)
                });
                let mut cases = vec![then];
                if let Some((_, otherwise)) = &branch.else_branch {
                    cases.push(self.expr(otherwise));
                }
                self.push(Node::Merge(cases))
            }
            Expr::Let(binding) => {
                let value = self.expr(&binding.expr);
                self.bind(&binding.pat, value);
                self.push(Node::Unknown)
            }
            Expr::Match(matching) => {
                let scrutinee = self.expr(&matching.expr);
                let cases = matching
                    .arms
                    .iter()
                    .map(|arm| {
                        self.scoped(|b| {
                            b.bind(&arm.pat, scrutinee);
                            if let Some((_, guard)) = &arm.guard {
                                b.expr(guard);
                            }
                            b.expr(&arm.body)
                        })
                    })
                    .collect();
                self.push(Node::Merge(cases))
            }
            Expr::Closure(closure) => self.scoped(|b| {
                let params: Vec<NodeId> = closure
                    .inputs
                    .iter()
                    .enumerate()
                    .map(|(index, pat)| {
                        let id = b.push(Node::ClosureParam { index });
                        b.bind(pat, id);
                        id
                    })
                    .collect();
                let body = b.expr(&closure.body);
                b.push(Node::Closure {
                    params,
                    body: Some(body),
                })
            }),
            Expr::Assign(assign) => {
                let value = self.expr(&assign.right);
                match &*assign.left {
                    Expr::Path(path) if path.path.get_ident().is_some() => {
                        let name = path.path.get_ident().unwrap().to_string();
                        self.reassign(&name, value);
                    }
                    Expr::Field(field) => {
                        let base = self.expr(&field.base);
                        let name = match &field.member {
                            syn::Member::Named(name) => name.to_string(),
                            syn::Member::Unnamed(index) => index.index.to_string(),
                        };
                        return self.push(Node::Stored {
                            line: assign.span().start().line as u32,
                            base,
                            field: name,
                            value,
                        });
                    }
                    other => {
                        self.expr(other);
                        return self.push(Node::Other {
                            line: assign.span().start().line as u32,
                            what: "an assignment to something other than a name or a field",
                            inputs: vec![value],
                        });
                    }
                }
                self.push(Node::Unknown)
            }
            Expr::Return(returned) => {
                if let Some(value) = &returned.expr {
                    let id = self.expr(value);
                    self.returns.push(id);
                }
                self.push(Node::Unknown)
            }
            Expr::ForLoop(looped) => {
                let over = self.expr(&looped.expr);
                self.scoped(|b| {
                    let element = b.push(Node::Element { base: over });
                    b.bind(&looped.pat, element);
                    b.block(&looped.body);
                });
                self.push(Node::Unknown)
            }
            Expr::While(looped) => {
                self.scoped(|b| {
                    b.expr(&looped.cond);
                    b.block(&looped.body);
                });
                self.push(Node::Unknown)
            }
            Expr::Loop(looped) => {
                self.block(&looped.body);
                self.push(Node::Unknown)
            }
            Expr::Binary(binary) => {
                let left = self.expr(&binary.left);
                let right = self.expr(&binary.right);
                let what = match binary.op {
                    syn::BinOp::Eq(_)
                    | syn::BinOp::Ne(_)
                    | syn::BinOp::Lt(_)
                    | syn::BinOp::Le(_)
                    | syn::BinOp::Gt(_)
                    | syn::BinOp::Ge(_) => COMPARISON,
                    _ => "an operator",
                };
                self.push(Node::Other {
                    line: binary.span().start().line as u32,
                    what,
                    inputs: vec![left, right],
                })
            }
            _ => self.push(Node::Unknown),
        }
    }
}

/// Names written inside a format string: `{sig}` and `{sig:?}`.
fn captured_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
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
        if is_name {
            names.push(name.to_string());
        }
    }
    names
}

#[derive(Default)]
struct Collector {
    self_types: Vec<Option<String>>,
    graphs: Vec<FunctionGraph>,
}

impl Collector {
    fn function(&mut self, signature: &syn::Signature, block: &syn::Block, span_end: u32) {
        let mut builder = Builder {
            self_type: self.self_types.last().cloned().flatten(),
            nodes: Vec::new(),
            scopes: vec![BTreeMap::new()],
            returns: Vec::new(),
            declared: BTreeMap::new(),
        };
        let mut params = Vec::new();
        for input in &signature.inputs {
            match input {
                syn::FnArg::Receiver(_) => {
                    let id = builder.push(Node::SelfValue);
                    builder.set("self".to_string(), id);
                }
                syn::FnArg::Typed(typed) => {
                    let name = match &*typed.pat {
                        Pat::Ident(ident) => ident.ident.to_string(),
                        _ => String::new(),
                    };
                    let id = builder.push(Node::Param {
                        index: params.len(),
                        name,
                        type_name: type_name(&typed.ty),
                    });
                    builder.bind(&typed.pat, id);
                    params.push(id);
                }
            }
        }
        let tail = builder.block(block);
        builder.returns.push(tail);
        self.graphs.push(FunctionGraph {
            name: signature.ident.to_string(),
            self_type: self.self_types.last().cloned().flatten(),
            line: signature.ident.span().start().line as u32,
            line_end: span_end,
            nodes: builder.nodes,
            params,
            returns: builder.returns,
            declared: builder.declared,
        });
    }
}

impl<'ast> Visit<'ast> for Collector {
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        self.self_types.push(type_name(&item.self_ty));
        syn::visit::visit_item_impl(self, item);
        self.self_types.pop();
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.self_types.push(None);
        self.function(&item.sig, &item.block, item.block.span().end().line as u32);
        self.self_types.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.function(&item.sig, &item.block, item.block.span().end().line as u32);
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        if let Some(block) = &item.default {
            self.function(&item.sig, block, block.span().end().line as u32);
        }
    }
}

impl ParsedFile {
    /// The value-flow graph of every function in the file, nested
    /// functions excepted.
    pub fn graphs(&self) -> Vec<FunctionGraph> {
        let mut collector = Collector::default();
        collector.visit_file(&self.file);
        collector.graphs
    }

    /// Names the file imports, each with the path it stands for
    /// (`KeyPair` to `ed25519_compact::KeyPair`), and the paths imported
    /// whole (`ed25519_compact` for `use ed25519_compact::*`). Imports
    /// inside test functions and test modules are left out: they say
    /// nothing about the code outside them.
    pub fn import_map(&self) -> (BTreeMap<String, String>, Vec<String>) {
        let mut imports = ImportCollector {
            watched: None,
            imports: Vec::new(),
        };
        imports.visit_file(&self.file);
        let tests = self.test_ranges();
        imports.imports.retain(|i| {
            !tests
                .iter()
                .any(|(start, end)| (*start..=*end).contains(&i.line))
        });
        let globs = imports
            .imports
            .iter()
            .filter(|i| i.bound_as.is_none())
            .filter_map(|i| i.path.strip_suffix("::*").map(str::to_string))
            .collect();
        (imports.aliases(), globs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(source: &str) -> FunctionGraph {
        ParsedFile::parse(source).unwrap().graphs().remove(0)
    }

    fn call<'a>(g: &'a FunctionGraph, name: &str) -> (NodeId, &'a Node) {
        g.nodes
            .iter()
            .enumerate()
            .find(|(_, n)| match n {
                Node::Call { callee, .. } => match callee {
                    Callee::Method(m) => m == name,
                    Callee::Path(p) => p.last().is_some_and(|l| l == name),
                },
                _ => false,
            })
            .unwrap_or_else(|| panic!("no call to {name}"))
    }

    #[test]
    fn a_name_is_the_value_it_was_given() {
        let g =
            graph("fn f() -> String {\n    let a = make();\n    let b = &a;\n    encode(b)\n}\n");
        let (made, _) = call(&g, "make");
        let (encoded, node) = call(&g, "encode");
        // Through `let b = &a` the argument is the call itself.
        assert_eq!(
            node,
            &Node::Call {
                line: 4,
                callee: Callee::Path(vec!["encode".into()]),
                receiver: None,
                args: vec![made],
            }
        );
        assert_eq!(g.returns, [encoded]);
        assert_eq!(g.users(made), [encoded]);
    }

    #[test]
    fn method_chains_fields_and_parameters() {
        let g = graph(
            "impl Key {\n    fn sign(&self, bytes: &[u8]) -> Vec<u8> {\n        self.0.sk.sign(bytes, None).to_vec()\n    }\n}\n",
        );
        assert_eq!(g.self_type.as_deref(), Some("Key"));
        assert_eq!(g.name, "sign");
        let (sign, node) = call(&g, "sign");
        let Node::Call { receiver, args, .. } = node else {
            unreachable!()
        };
        // The receiver is self.0.sk.
        let Node::Field { base, name } = &g.nodes[receiver.unwrap()] else {
            panic!()
        };
        assert_eq!(name, "sk");
        assert_eq!(
            g.nodes[*base],
            Node::Field {
                base: 0,
                name: "0".into()
            }
        );
        assert_eq!(g.nodes[0], Node::SelfValue);
        assert_eq!(args[0], g.params[0]);
        assert_eq!(
            g.nodes[g.params[0]],
            Node::Param {
                index: 0,
                name: "bytes".into(),
                type_name: None
            }
        );
        let (to_vec, _) = call(&g, "to_vec");
        assert_eq!(g.users(sign), [to_vec]);
        assert_eq!(g.returns, [to_vec]);
    }

    #[test]
    fn a_format_macro_takes_its_arguments_and_the_names_in_its_text() {
        let g = graph(
            "fn f(sig: &str, version: &str) -> String {\n    let line = format!(\"{version},{}\", sig);\n    info!(\"sent {line}\");\n    line\n}\n",
        );
        let format = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Macro { name, .. } if name == "format"))
            .unwrap();
        let Node::Macro { text, args, .. } = &g.nodes[format] else {
            unreachable!()
        };
        assert_eq!(text.as_deref(), Some("{version},{}"));
        assert_eq!(args, &[g.params[0], g.params[1]]);
        let info = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Macro { name, .. } if name == "info"))
            .unwrap();
        assert_eq!(g.users(format), [info]);
        assert_eq!(g.returns, [format]);
    }

    #[test]
    fn a_closure_s_parameter_and_result_are_nodes() {
        let g = graph(
            "fn f(keys: &[Key]) -> String {\n    keys.iter().map(|k| encode(k.sign())).collect()\n}\n",
        );
        let (encode, _) = call(&g, "encode");
        let closure = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Closure { .. }))
            .unwrap();
        let Node::Closure { params, body } = &g.nodes[closure] else {
            unreachable!()
        };
        assert_eq!(*body, Some(encode));
        assert_eq!(g.nodes[params[0]], Node::ClosureParam { index: 0 });
        // The closure is an argument of `map`, called on `keys.iter()`.
        let (map, node) = call(&g, "map");
        let Node::Call { args, .. } = node else {
            unreachable!()
        };
        assert_eq!(args, &[closure]);
        let (collect, _) = call(&g, "collect");
        assert_eq!(g.users(map), [collect]);
    }

    #[test]
    fn branches_are_merged_and_patterns_bind_parts() {
        let g = graph(
            "fn f(kind: Kind, key: Option<Key>) -> Vec<u8> {\n    match kind {\n        Kind::A => hmac(),\n        Kind::B => {\n            if let Some(k) = key { return k.sign(); }\n            let (a, _b) = pair();\n            a\n        }\n    }\n}\n",
        );
        let (hmac, _) = call(&g, "hmac");
        let (sign, node) = call(&g, "sign");
        // `Some(k)` is looked through: the receiver is the parameter.
        assert!(matches!(node, Node::Call { receiver: Some(r), .. } if *r == g.params[1]));
        let (pair, _) = call(&g, "pair");
        let first = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Field { base, name } if *base == pair && name == "0"))
            .unwrap();
        let merge = *g.returns.last().unwrap();
        assert_eq!(g.nodes[merge], Node::Merge(vec![hmac, first]));
        assert!(g.returns.contains(&sign));
    }

    #[test]
    fn a_struct_literal_names_its_fields_and_a_loop_binds_an_element() {
        let g = graph(
            "fn f(list: Vec<Key>) {\n    for key in list {\n        let row = Row { key: key.bytes(), id: 1 };\n        save(row);\n    }\n}\n",
        );
        let (bytes, node) = call(&g, "bytes");
        let Node::Call { receiver, .. } = node else {
            unreachable!()
        };
        assert_eq!(
            g.nodes[receiver.unwrap()],
            Node::Element { base: g.params[0] }
        );
        let literal = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Struct { .. }))
            .unwrap();
        let Node::Struct {
            type_name, fields, ..
        } = &g.nodes[literal]
        else {
            unreachable!()
        };
        assert_eq!(type_name, "Row");
        assert_eq!(fields[0], ("key".to_string(), bytes));
        let (save, _) = call(&g, "save");
        assert_eq!(g.users(literal), [save]);
    }

    #[test]
    fn imports_by_name_and_whole() {
        let file = ParsedFile::parse(
            "use ed25519_compact::*;\nuse base64::{Engine, engine::general_purpose::STANDARD};\nuse a::b as c;\n",
        )
        .unwrap();
        let (names, whole) = file.import_map();
        assert_eq!(whole, ["ed25519_compact"]);
        assert_eq!(
            names.get("STANDARD").map(String::as_str),
            Some("base64::engine::general_purpose::STANDARD")
        );
        assert_eq!(names.get("c").map(String::as_str), Some("a::b"));
    }

    #[test]
    fn an_import_inside_a_test_module_is_not_an_import_of_the_file() {
        let file = ParsedFile::parse(
            "use a::B;\n\n#[cfg(test)]\nmod tests {\n    use ed25519_compact::Signature;\n    use other::*;\n}\n",
        )
        .unwrap();
        let (names, whole) = file.import_map();
        assert_eq!(names.keys().collect::<Vec<_>>(), ["B"]);
        assert!(whole.is_empty());
    }

    #[test]
    fn a_call_of_a_local_value_is_told_apart_from_a_call_by_path() {
        let g = graph(
            "fn f(keys: &[Key]) -> String {\n    keys.iter().format_with(\" \", |k, out| out(&encode(k))).to_string()\n}\n",
        );
        let (encode, _) = call(&g, "encode");
        let (out, node) = call(&g, CALL_OF_A_VALUE);
        let Node::Call { receiver, args, .. } = node else {
            unreachable!()
        };
        assert_eq!(g.nodes[receiver.unwrap()], Node::ClosureParam { index: 1 });
        assert_eq!(args, &[encode]);
        let closure = g
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Closure { .. }))
            .unwrap();
        assert!(matches!(&g.nodes[closure], Node::Closure { body: Some(b), .. } if *b == out));
    }

    #[test]
    fn self_in_a_literal_is_the_type_and_a_field_assignment_is_recorded() {
        let g = ParsedFile::parse(
            "impl Row {\n    fn new(key: Vec<u8>) -> Self {\n        Self { key }\n    }\n    fn set(&mut self, key: Vec<u8>, other: &[u8]) -> bool {\n        self.key = key;\n        self.key == other\n    }\n}\n",
        )
        .unwrap()
        .graphs();
        assert!(g[0]
            .nodes
            .iter()
            .any(|n| matches!(n, Node::Struct { type_name, .. } if type_name == "Row")));
        let set = &g[1];
        let stored = set
            .nodes
            .iter()
            .find_map(|n| match n {
                Node::Stored {
                    base,
                    field,
                    value,
                    line,
                } => Some((*base, field.clone(), *value, *line)),
                _ => None,
            })
            .unwrap();
        assert_eq!(set.nodes[stored.0], Node::SelfValue);
        assert_eq!(
            (stored.1.as_str(), stored.2, stored.3),
            ("key", set.params[0], 6)
        );
        // The comparison uses the second parameter and is not silent.
        let compared = set.users(set.params[1]);
        assert!(
            matches!(&set.nodes[compared[0]], Node::Other { what, line: 7, .. } if *what == COMPARISON)
        );
    }
}
