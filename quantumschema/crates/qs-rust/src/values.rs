//! Named integer values: constants, statics and the fields of struct
//! literals. Whether a name means a size limit is for the caller to decide.

use crate::eval::evaluate;
use crate::refs::{macro_arguments, macro_blocks};
use crate::ParsedFile;
use std::collections::BTreeMap;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    /// `const NAME: T = …;` or `static NAME: T = …;`
    Constant,
    /// `name: …` in a struct literal, which is how defaults are written.
    Field,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedValue {
    pub name: String,
    pub value: i128,
    pub kind: ValueKind,
    pub line: u32,
    pub line_end: u32,
    /// True when the value was written as `Some(…)`: the setting is optional.
    pub optional: bool,
}

#[derive(Default)]
struct ConstantCollector {
    known: BTreeMap<String, i128>,
    found: Vec<NamedValue>,
}

impl ConstantCollector {
    fn constant(&mut self, ident: &syn::Ident, expr: &syn::Expr, whole: proc_macro2::Span) {
        if let Some(value) = evaluate(expr, &self.known) {
            let name = ident.to_string();
            // Constants may be used before they are declared; a second pass
            // resolves those.
            if self.known.insert(name.clone(), value).is_none() {
                self.found.push(NamedValue {
                    name,
                    value,
                    kind: ValueKind::Constant,
                    line: whole.start().line as u32,
                    line_end: whole.end().line as u32,
                    optional: false,
                });
            }
        }
    }
}

impl<'ast> Visit<'ast> for ConstantCollector {
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.constant(&item.ident, &item.expr, item.span());
        visit::visit_item_const(self, item);
    }

    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.constant(&item.ident, &item.expr, item.span());
        visit::visit_item_static(self, item);
    }

    fn visit_impl_item_const(&mut self, item: &'ast syn::ImplItemConst) {
        self.constant(&item.ident, &item.expr, item.span());
        visit::visit_impl_item_const(self, item);
    }
}

struct FieldCollector<'a> {
    known: &'a BTreeMap<String, i128>,
    found: Vec<NamedValue>,
}

/// `Some(inner)` gives `inner`.
fn unwrap_some(expr: &syn::Expr) -> Option<&syn::Expr> {
    let syn::Expr::Call(call) = expr else {
        return None;
    };
    let syn::Expr::Path(function) = &*call.func else {
        return None;
    };
    (function.path.is_ident("Some") && call.args.len() == 1).then(|| &call.args[0])
}

impl<'ast> Visit<'ast> for FieldCollector<'_> {
    fn visit_field_value(&mut self, field: &'ast syn::FieldValue) {
        if let syn::Member::Named(ident) = &field.member {
            let (expr, optional) = match unwrap_some(&field.expr) {
                Some(inner) => (inner, true),
                None => (&field.expr, false),
            };
            if let Some(value) = evaluate(expr, self.known) {
                self.found.push(NamedValue {
                    name: ident.to_string(),
                    value,
                    kind: ValueKind::Field,
                    line: field.span().start().line as u32,
                    line_end: field.span().end().line as u32,
                    optional,
                });
            }
        }
        visit::visit_field_value(self, field);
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
    /// Every constant, static and struct-literal field in the file whose
    /// value can be evaluated to an integer, in source order.
    pub fn named_values(&self) -> Vec<NamedValue> {
        let mut constants = ConstantCollector::default();
        // Twice, so that a constant defined in terms of a later one resolves.
        constants.visit_file(&self.file);
        constants.visit_file(&self.file);
        let mut fields = FieldCollector {
            known: &constants.known,
            found: Vec::new(),
        };
        fields.visit_file(&self.file);
        let mut all = constants.found;
        all.extend(fields.found);
        all.sort_by_key(|v| (v.line, v.name.clone()));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(source: &str) -> Vec<(String, i128, u32)> {
        ParsedFile::parse(source)
            .unwrap()
            .named_values()
            .into_iter()
            .map(|v| (v.name, v.value, v.line))
            .collect()
    }

    #[test]
    fn a_constant_inside_a_function() {
        let source = "fn f() {\n    const MAX_ALLOWED_RESPONSE_SIZE: u64 = 1024 * 1024;\n}\n";
        assert_eq!(
            values(source),
            [("MAX_ALLOWED_RESPONSE_SIZE".to_string(), 1_048_576, 2)]
        );
    }

    #[test]
    fn defaults_written_as_struct_fields() {
        let source = "fn default() -> Limits {\n    Limits {\n        max_event_bytes: Some(2 << 17), // 128K\n        broadcast_buffer: 16384,\n        name: String::new(),\n    }\n}\n";
        let found = ParsedFile::parse(source).unwrap().named_values();
        assert_eq!(found.len(), 2);
        assert_eq!(
            (found[0].name.as_str(), found[0].value, found[0].optional),
            ("max_event_bytes", 262_144, true)
        );
        assert_eq!(
            (found[1].name.as_str(), found[1].value, found[1].optional),
            ("broadcast_buffer", 16_384, false)
        );
        assert_eq!(found[0].kind, ValueKind::Field);
    }

    #[test]
    fn a_constant_defined_from_a_later_one() {
        let source = "const LIMIT: usize = 4 * KB;\nconst KB: usize = 1024;\n";
        assert_eq!(
            values(source),
            [("LIMIT".to_string(), 4096, 1), ("KB".to_string(), 1024, 2)]
        );
    }

    #[test]
    fn a_field_that_uses_a_constant() {
        let source = "const KB: usize = 1024;\nfn f() -> S { S { max_len: 64 * KB } }\n";
        assert!(values(source).contains(&("max_len".to_string(), 65_536, 2)));
    }

    #[test]
    fn values_that_are_not_integers_are_left_out() {
        assert!(
            values("const NAME: &str = \"x\";\nfn f() -> S { S { ratio: 0.5, on: true } }\n")
                .is_empty()
        );
    }
}
