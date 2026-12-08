//! Calls to associated functions of watched crates.

use crate::imports::ImportCollector;
use crate::refs::macro_arguments;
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
}

struct CallCollector<'a> {
    watched: &'a BTreeSet<String>,
    aliases: BTreeMap<String, String>,
    /// Keyed by the position of the call, so that the method-call visit can
    /// find the call it wraps.
    calls: BTreeMap<(usize, usize), Call>,
}

impl CallCollector<'_> {
    fn expand(&self, path: &syn::Path) -> Option<String> {
        let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let first = segments.first()?;
        if segments.len() > 1 && self.watched.contains(first) {
            return Some(segments.join("::"));
        }
        if path.leading_colon.is_some() {
            return None;
        }
        let mut full = self.aliases.get(first)?.clone();
        for segment in &segments[1..] {
            full.push_str("::");
            full.push_str(segment);
        }
        Some(full)
    }

    fn record(&mut self, call: &syn::ExprCall) -> Option<(usize, usize)> {
        let syn::Expr::Path(function) = &*call.func else {
            return None;
        };
        let path = self.expand(&function.path)?;
        let start = call.span().start();
        let key = (start.line, start.column);
        self.calls.entry(key).or_insert(Call {
            line: start.line as u32,
            line_end: call.span().end().line as u32,
            path,
            panics_with: None,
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

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(arguments) = macro_arguments(mac) {
            for argument in &arguments {
                self.visit_expr(argument);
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
        imports.aliases()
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
}
