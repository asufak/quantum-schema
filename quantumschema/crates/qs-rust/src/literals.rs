//! String literals, with enough position to cite a line inside one.

use crate::refs::{macro_arguments, macro_blocks};
use crate::ParsedFile;
use syn::visit::{self, Visit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringLiteral {
    /// Line of the opening quote.
    pub line: u32,
    /// The literal exactly as written, with its quotes and any `r#` prefix.
    /// Searching this text, and not the unescaped value, keeps line numbers
    /// right.
    pub source: String,
    /// The innermost macro the literal is an argument of, if any, for
    /// example `format` or `vec`.
    pub in_macro: Option<String>,
}

impl StringLiteral {
    /// The line in the file of a byte offset into `source`.
    pub fn line_at(&self, offset: usize) -> u32 {
        let before = &self.source.as_bytes()[..offset.min(self.source.len())];
        self.line + before.iter().filter(|b| **b == b'\n').count() as u32
    }

    /// The last line the literal occupies.
    pub fn line_end(&self) -> u32 {
        self.line_at(self.source.len())
    }
}

#[derive(Default)]
struct LiteralCollector {
    macros: Vec<String>,
    found: Vec<StringLiteral>,
}

impl<'ast> Visit<'ast> for LiteralCollector {
    fn visit_lit_str(&mut self, literal: &'ast syn::LitStr) {
        self.found.push(StringLiteral {
            line: literal.span().start().line as u32,
            source: literal.token().to_string(),
            in_macro: self.macros.last().cloned(),
        });
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(arguments) = macro_arguments(mac) {
            let name = mac
                .path
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            self.macros.push(name);
            for argument in &arguments {
                self.visit_expr(argument);
            }
            self.macros.pop();
        } else {
            for block in macro_blocks(mac) {
                self.visit_block(&block);
            }
        }
        visit::visit_macro(self, mac);
    }
}

impl ParsedFile {
    /// Every string literal in the file, in source order, including those
    /// passed to macros whose arguments read as expressions.
    pub fn string_literals(&self) -> Vec<StringLiteral> {
        let mut collector = LiteralCollector::default();
        collector.visit_file(&self.file);
        collector.found.sort_by_key(|l| l.line);
        collector.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn literals(source: &str) -> Vec<StringLiteral> {
        ParsedFile::parse(source).unwrap().string_literals()
    }

    #[test]
    fn a_raw_string_inside_vec_keeps_its_lines() {
        let source = "fn m() -> Vec<&'static str> {\n    vec![\n        r#\"\n-- comment\nCREATE TABLE \"account\" (\n    pubkey varchar NOT NULL\n);\n\"#,\n    ]\n}\n";
        let found = literals(source);
        assert_eq!(found.len(), 1);
        let literal = &found[0];
        assert_eq!(literal.line, 3);
        assert_eq!(literal.in_macro.as_deref(), Some("vec"));
        let offset = literal.source.find("pubkey").unwrap();
        assert_eq!(literal.line_at(offset), 6);
        assert_eq!(literal.line_end(), 8);
    }

    #[test]
    fn a_format_string_knows_its_macro() {
        let found =
            literals("fn f(k: &str) -> String {\n    format!(\"/account?pubkey={}\", k)\n}\n");
        assert_eq!(found[0].in_macro.as_deref(), Some("format"));
        assert_eq!(found[0].source, "\"/account?pubkey={}\"");
        assert_eq!(found[0].line, 2);
    }

    #[test]
    fn a_plain_literal_has_no_macro() {
        let found = literals("const Q: &str = \"SELECT 1\";\n");
        assert_eq!(found[0].in_macro, None);
    }

    #[test]
    fn an_escaped_newline_does_not_move_the_line_count() {
        let found = literals("const A: &str = \"one\\ntwo\";\nconst B: &str = \"b\";\n");
        assert_eq!(found[0].line_end(), 1);
        assert_eq!(found[1].line, 2);
    }
}
