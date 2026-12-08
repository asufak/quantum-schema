//! Calls to associated functions of watched crates.

use crate::imports::ImportCollector;
use crate::refs::{macro_arguments, macro_blocks};
use crate::ParsedFile;
use std::collections::{BTreeMap, BTreeSet};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// A call such as `schnorr::Signature::from_str(text)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub line: u32,
    /// Last line of the call, for calls written over several lines.
    pub line_end: u32,
    /// The function's path with imports expanded.
    pub path: String,
    /// `unwrap` or `expect`, when one is called directly on the result:
    /// a failed call then panics.
    pub panics_with: Option<String>,
    /// The first argument as written, without a leading `&` and without
    /// spaces: `self.pubkey` in `from_str(&self.pubkey)`.
    pub argument: Option<String>,
    /// The field's name when that argument is a field of something:
    /// `pubkey` for `self.pubkey` or `event.pubkey`.
    pub argument_field: Option<String>,
    /// The name the result is bound to, when the call is the value of a
    /// `let`, directly or through `?`, `unwrap`, `map_err` and the like.
    pub bound_to: Option<String>,
}

/// An expression without the references and parentheses around it.
fn bare(mut expr: &syn::Expr) -> &syn::Expr {
    loop {
        expr = match expr {
            syn::Expr::Reference(inner) => &inner.expr,
            syn::Expr::Paren(inner) => &inner.expr,
            syn::Expr::Group(inner) => &inner.expr,
            other => return other,
        };
    }
}

fn written(expr: &syn::Expr) -> String {
    use quote::ToTokens;
    expr.to_token_stream()
        .to_string()
        .split_whitespace()
        .collect()
}

/// The call whose result an expression hands on: the call itself, or the
/// call under `?`, `.await` and result-handling methods.
fn handed_on(expr: &syn::Expr) -> Option<&syn::ExprCall> {
    match bare(expr) {
        syn::Expr::Call(call) => Some(call),
        syn::Expr::Try(inner) => handed_on(&inner.expr),
        syn::Expr::Await(inner) => handed_on(&inner.base),
        syn::Expr::MethodCall(method) => {
            const KEEP: &[&str] = &[
                "unwrap",
                "expect",
                "map_err",
                "ok",
                "ok_or",
                "ok_or_else",
                "unwrap_or_default",
            ];
            KEEP.contains(&method.method.to_string().as_str())
                .then(|| handed_on(&method.receiver))
                .flatten()
        }
        _ => None,
    }
}

struct CallCollector<'a> {
    watched: &'a BTreeSet<String>,
    aliases: BTreeMap<String, String>,
    /// Keyed by the position of the call, so that the method-call visit can
    /// find the call it wraps.
    calls: BTreeMap<(usize, usize), Call>,
}

/// A path with imports and aliases expanded, if it leads into a watched
/// crate.
fn expand_path(
    path: &syn::Path,
    watched: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
) -> Option<String> {
    let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    let first = segments.first()?;
    if segments.len() > 1 && watched.contains(first) {
        return Some(segments.join("::"));
    }
    if path.leading_colon.is_some() {
        return None;
    }
    let mut full = aliases.get(first)?.clone();
    for segment in &segments[1..] {
        full.push_str("::");
        full.push_str(segment);
    }
    Some(full)
}

/// `type Name = some::Path;` items, wherever they are in the file.
#[derive(Default)]
struct TypeAliases<'ast> {
    found: Vec<(String, &'ast syn::Path)>,
}

impl<'ast> Visit<'ast> for TypeAliases<'ast> {
    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        if let syn::Type::Path(target) = &*item.ty {
            if target.qself.is_none() {
                self.found.push((item.ident.to_string(), &target.path));
            }
        }
    }
}

impl CallCollector<'_> {
    fn expand(&self, path: &syn::Path) -> Option<String> {
        expand_path(path, self.watched, &self.aliases)
    }

    fn record(&mut self, call: &syn::ExprCall) -> Option<(usize, usize)> {
        let syn::Expr::Path(function) = &*call.func else {
            return None;
        };
        let path = self.expand(&function.path)?;
        let start = call.span().start();
        let key = (start.line, start.column);
        let first = call.args.first().map(bare);
        self.calls.entry(key).or_insert(Call {
            line: start.line as u32,
            line_end: call.span().end().line as u32,
            path,
            panics_with: None,
            argument: first.map(written),
            argument_field: first.and_then(|argument| match argument {
                syn::Expr::Field(field) => match &field.member {
                    syn::Member::Named(name) => Some(name.to_string()),
                    syn::Member::Unnamed(_) => None,
                },
                _ => None,
            }),
            bound_to: None,
        });
        Some(key)
    }
}

impl<'ast> Visit<'ast> for CallCollector<'_> {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        self.record(call);
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, method: &'ast syn::ExprMethodCall) {
        let name = method.method.to_string();
        if name == "unwrap" || name == "expect" {
            if let syn::Expr::Call(inner) = &*method.receiver {
                if let Some(key) = self.record(inner) {
                    if let Some(call) = self.calls.get_mut(&key) {
                        call.panics_with = Some(name);
                    }
                }
            }
        }
        visit::visit_expr_method_call(self, method);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        let name = match &local.pat {
            syn::Pat::Ident(ident) => Some(ident.ident.to_string()),
            syn::Pat::Type(typed) => match &*typed.pat {
                syn::Pat::Ident(ident) => Some(ident.ident.to_string()),
                _ => None,
            },
            _ => None,
        };
        let call = local.init.as_ref().and_then(|init| handed_on(&init.expr));
        if let (Some(name), Some(call)) = (name, call) {
            if let Some(key) = self.record(call) {
                if let Some(found) = self.calls.get_mut(&key) {
                    found.bound_to = Some(name);
                }
            }
        }
        visit::visit_local(self, local);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(arguments) = macro_arguments(mac) {
            for argument in &arguments {
                self.visit_expr(argument);
            }
        } else {
            for block in macro_blocks(mac) {
                self.visit_block(&block);
            }
        }
    }
}

impl ParsedFile {
    /// Names bound by imports from the watched crates, mapped to the path
    /// each stands for.
    pub(crate) fn aliases(&self, watched: &BTreeSet<String>) -> BTreeMap<String, String> {
        let mut imports = ImportCollector {
            watched: Some(watched),
            imports: Vec::new(),
        };
        imports.visit_file(&self.file);
        let mut aliases = imports.aliases();

        // Type aliases that lead into a watched crate count as names for
        // it too. An alias is taken to hold for the whole file: scopes are
        // not followed, and an import of the same name wins.
        let mut types = TypeAliases::default();
        types.visit_file(&self.file);
        // An alias may be written in terms of an earlier or a later one.
        for _ in 0..types.found.len() {
            let mut added = false;
            for (name, target) in &types.found {
                if aliases.contains_key(name) {
                    continue;
                }
                if let Some(full) = expand_path(target, watched, &aliases) {
                    aliases.insert(name.clone(), full);
                    added = true;
                }
            }
            if !added {
                break;
            }
        }
        aliases
    }

    /// Calls to functions of the watched crates, in source order.
    pub fn calls(&self, watched: &BTreeSet<String>) -> Vec<Call> {
        let mut collector = CallCollector {
            watched,
            aliases: self.aliases(watched),
            calls: BTreeMap::new(),
        };
        collector.visit_file(&self.file);
        collector.calls.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calls(source: &str) -> Vec<(u32, String, Option<String>)> {
        let watched: BTreeSet<String> = ["secp256k1".to_string()].into();
        ParsedFile::parse(source)
            .unwrap()
            .calls(&watched)
            .into_iter()
            .map(|c| (c.line, c.path, c.panics_with))
            .collect()
    }

    const IMPORTS: &str = "use secp256k1::{schnorr, XOnlyPublicKey};\n";

    #[test]
    fn a_parse_through_a_type_alias() {
        let source = "type Sig = secp256k1::schnorr::Signature;\nfn f(s: &str) -> bool {\n    Sig::from_str(s).is_ok()\n}\n";
        assert_eq!(
            calls(source),
            [(
                3,
                "secp256k1::schnorr::Signature::from_str".to_string(),
                None
            )]
        );
    }

    #[test]
    fn an_alias_of_an_alias_and_one_written_with_an_import() {
        let source = format!(
            "{IMPORTS}type Key = Inner;\ntype Inner = XOnlyPublicKey;\nfn f(s: &str) {{\n    let _ = Key::from_str(s).unwrap();\n}}\n"
        );
        assert_eq!(
            calls(&source),
            [(
                5,
                "secp256k1::XOnlyPublicKey::from_str".to_string(),
                Some("unwrap".to_string())
            )]
        );
    }

    #[test]
    fn an_alias_of_a_local_type_is_not_a_library_call() {
        let source =
            "struct Mine;\ntype Sig = Mine;\nfn f(s: &str) {\n    let _ = Sig::from_str(s);\n}\n";
        assert!(calls(source).is_empty());
    }

    #[test]
    fn a_parse_whose_error_is_handled() {
        let source = format!(
            "{IMPORTS}fn f(s: &str) -> Result<(), ()> {{\n    let sig = schnorr::Signature::from_str(s).map_err(|_| ())?;\n    Ok(())\n}}\n"
        );
        assert_eq!(
            calls(&source),
            [(
                3,
                "secp256k1::schnorr::Signature::from_str".to_string(),
                None
            )]
        );
    }

    #[test]
    fn a_parse_that_is_unwrapped() {
        let source = format!(
            "{IMPORTS}fn f(s: &str) {{\n    let sig = schnorr::Signature::from_str(s).unwrap();\n    let key = XOnlyPublicKey::from_str(s).expect(\"key\");\n}}\n"
        );
        let found = calls(&source);
        assert_eq!(found[0].2.as_deref(), Some("unwrap"));
        assert_eq!(found[1].2.as_deref(), Some("expect"));
    }

    #[test]
    fn an_unwrap_further_down_the_chain_is_not_a_direct_unwrap() {
        let source = format!(
            "{IMPORTS}fn f(s: &str) {{\n    let ok = XOnlyPublicKey::from_str(s).ok().unwrap();\n}}\n"
        );
        assert_eq!(calls(&source)[0].2, None);
    }

    #[test]
    fn calls_inside_conditions_and_macros_are_found() {
        let source = format!(
            "{IMPORTS}fn f(s: &str) {{\n    if let Ok(k) = XOnlyPublicKey::from_str(s) {{}}\n    assert!(XOnlyPublicKey::from_str(s).is_ok());\n}}\n"
        );
        let lines: Vec<u32> = calls(&source).into_iter().map(|c| c.0).collect();
        assert_eq!(lines, [3, 4]);
    }

    #[test]
    fn calls_to_other_crates_are_not_listed() {
        assert!(
            calls("fn f() { let _ = String::from(\"x\"); let _ = other::make(); }\n").is_empty()
        );
    }

    #[test]
    fn a_call_over_several_lines_knows_its_last_line() {
        let source = format!(
            "{IMPORTS}fn f(s: &str) {{\n    let k = XOnlyPublicKey::from_str(\n        s,\n    );\n}}\n"
        );
        let watched: BTreeSet<String> = ["secp256k1".to_string()].into();
        let call = &ParsedFile::parse(&source).unwrap().calls(&watched)[0];
        assert_eq!((call.line, call.line_end), (3, 5));
    }

    fn flows(source: &str) -> Vec<(Option<String>, Option<String>, Option<String>)> {
        let watched: BTreeSet<String> = ["secp256k1".to_string()].into();
        ParsedFile::parse(source)
            .unwrap()
            .calls(&watched)
            .into_iter()
            .map(|c| (c.argument, c.argument_field, c.bound_to))
            .collect()
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_string())
    }

    #[test]
    fn what_is_parsed_and_what_the_result_is_called() {
        let source = format!(
            "{IMPORTS}impl Event {{\n    fn check(&self) -> Result<(), ()> {{\n        let sig = schnorr::Signature::from_str(&self.sig).map_err(|_| ())?;\n        let pk: XOnlyPublicKey = XOnlyPublicKey::from_str( &self.pubkey ).unwrap();\n        Ok(())\n    }}\n}}\n"
        );
        assert_eq!(
            flows(&source),
            [
                (some("self.sig"), some("sig"), some("sig")),
                (some("self.pubkey"), some("pubkey"), some("pk")),
            ]
        );
    }

    #[test]
    fn a_plain_variable_has_no_field_and_an_unbound_call_no_name() {
        let source = format!(
            "{IMPORTS}fn f(text: &str) -> bool {{\n    XOnlyPublicKey::from_str(text).is_ok()\n}}\n"
        );
        assert_eq!(flows(&source), [(some("text"), None, None)]);
    }

    #[test]
    fn a_result_that_is_transformed_before_it_is_bound_is_not_the_object() {
        // `.is_ok()` yields a flag, not the key: nothing is bound to the key.
        let source = format!(
            "{IMPORTS}fn f(e: &Ev) {{\n    let fine = XOnlyPublicKey::from_str(&e.pubkey).is_ok();\n}}\n"
        );
        assert_eq!(flows(&source), [(some("e.pubkey"), some("pubkey"), None)]);
    }
}
