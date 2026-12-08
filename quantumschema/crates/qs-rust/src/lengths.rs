//! Comparisons of a length against a number: `x.len() == 64`.

use crate::eval::evaluate;
use crate::refs::{macro_arguments, macro_blocks};
use crate::ParsedFile;
use quote::ToTokens;
use std::collections::BTreeMap;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthCheck {
    pub line: u32,
    /// What `.len()` is called on, as written, without spaces.
    pub subject: String,
    /// The comparison, read with the length on the left: `x.len() == 64`
    /// and `64 == x.len()` both give `==`.
    pub operator: &'static str,
    pub value: i128,
}

#[derive(Default)]
struct LengthCollector {
    /// Constants of the same file, by name.
    known: BTreeMap<String, i128>,
    found: Vec<LengthCheck>,
}

/// The receiver of a `.len()` call with no arguments.
fn length_subject(expr: &Expr) -> Option<String> {
    let expr = match expr {
        Expr::Paren(inner) => &inner.expr,
        other => other,
    };
    let Expr::MethodCall(call) = expr else {
        return None;
    };
    (call.method == "len" && call.args.is_empty()).then(|| {
        call.receiver
            .to_token_stream()
            .to_string()
            .split_whitespace()
            .collect::<String>()
    })
}

fn comparison(op: &BinOp) -> Option<(&'static str, &'static str)> {
    // The operator as written, and as read with the two sides swapped.
    Some(match op {
        BinOp::Eq(_) => ("==", "=="),
        BinOp::Ne(_) => ("!=", "!="),
        BinOp::Lt(_) => ("<", ">"),
        BinOp::Le(_) => ("<=", ">="),
        BinOp::Gt(_) => (">", "<"),
        BinOp::Ge(_) => (">=", "<="),
        _ => return None,
    })
}

impl<'ast> Visit<'ast> for LengthCollector {
    fn visit_expr_binary(&mut self, binary: &'ast syn::ExprBinary) {
        if let Some((written, swapped)) = comparison(&binary.op) {
            let found = match (length_subject(&binary.left), length_subject(&binary.right)) {
                (Some(subject), None) => {
                    evaluate(&binary.right, &self.known).map(|value| (subject, written, value))
                }
                (None, Some(subject)) => {
                    evaluate(&binary.left, &self.known).map(|value| (subject, swapped, value))
                }
                _ => None,
            };
            if let Some((subject, operator, value)) = found {
                self.found.push(LengthCheck {
                    line: binary.span().start().line as u32,
                    subject,
                    operator,
                    value,
                });
            }
        }
        visit::visit_expr_binary(self, binary);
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
    /// Every comparison of a `.len()` against a number, in source order.
    /// The number may be written as a literal, as a constant defined in
    /// the same file, or as arithmetic on those. A constant from another
    /// file is not resolved.
    pub fn length_checks(&self) -> Vec<LengthCheck> {
        let known = self
            .named_values()
            .into_iter()
            .filter(|v| v.kind == crate::ValueKind::Constant)
            .map(|v| (v.name, v.value))
            .collect();
        let mut collector = LengthCollector {
            known,
            found: Vec::new(),
        };
        collector.visit_file(&self.file);
        collector.found.sort_by_key(|c| c.line);
        collector.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checks(source: &str) -> Vec<(u32, String, &'static str, i128)> {
        ParsedFile::parse(source)
            .unwrap()
            .length_checks()
            .into_iter()
            .map(|c| (c.line, c.subject, c.operator, c.value))
            .collect()
    }

    #[test]
    fn the_check_the_pilot_met_inside_a_closure() {
        let source = "fn f(v: &[String]) {\n    v.iter()\n        .filter(|x| is_hex(x) && x.len() == 64)\n        .count();\n}\n";
        assert_eq!(checks(source), [(3, "x".to_string(), "==", 64)]);
    }

    #[test]
    fn the_number_on_the_left_is_read_the_other_way_round() {
        let source = "fn f(s: &S) -> bool {\n    128 < s.sig.len()\n}\n";
        assert_eq!(checks(source), [(2, "s.sig".to_string(), ">", 128)]);
    }

    #[test]
    fn every_comparison_operator_and_an_evaluated_number() {
        let source = "fn f(a: &str) {\n    let _ = a.len() != 32;\n    let _ = a.len() <= 2 * 32;\n    let _ = a.len() >= 1;\n}\n";
        let found = checks(source);
        assert_eq!(found[0].2, "!=");
        assert_eq!((found[1].2, found[1].3), ("<=", 64));
        assert_eq!(found[2].2, ">=");
    }

    #[test]
    fn checks_inside_macros_are_found() {
        assert_eq!(
            checks("fn f(k: &str) {\n    assert!(k.len() == 64);\n}\n").len(),
            1
        );
    }

    #[test]
    fn comparisons_without_a_number_or_without_len_are_ignored() {
        let source = "fn f(a: &str, b: &str, n: usize) {\n    let _ = a.len() == b.len();\n    let _ = a.len() == n;\n    let _ = n == 64;\n    let _ = a.len_of(1) == 64;\n}\n";
        assert!(checks(source).is_empty());
    }

    #[test]
    fn a_length_compared_with_a_constant_of_the_same_file() {
        let source = "const HEX_LEN: usize = 32 * 2;\nfn f(key: &str) -> bool {\n    key.len() == HEX_LEN\n}\n";
        assert_eq!(checks(source), [(3, "key".to_string(), "==", 64)]);
    }

    #[test]
    fn a_constant_the_file_does_not_define_is_not_guessed() {
        let source = "fn f(key: &str) -> bool {\n    key.len() == other::HEX_LEN || key.len() == ELSEWHERE\n}\n";
        assert!(checks(source).is_empty());
    }
}
