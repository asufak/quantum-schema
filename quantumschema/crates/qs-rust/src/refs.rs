//! References to watched crates in one file.

use crate::imports::ImportCollector;
use crate::Import;
use std::collections::{BTreeMap, BTreeSet};
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

/// A place where code names something from a watched crate.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reference {
    pub line: u32,
    /// The crate, as written in source (underscores, not hyphens).
    pub krate: String,
    /// The path with imports expanded, for example
    /// `secp256k1::schnorr::Signature::from_str`.
    pub path: String,
}

/// What was found in one file, and what could not be looked at.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileReferences {
    pub imports: Vec<Import>,
    pub references: Vec<Reference>,
    /// Macro calls whose contents could not be read as expressions. Code
    /// inside them was not examined.
    pub opaque_macros: Vec<u32>,
    /// Lines of glob imports from watched crates: names they bring in are
    /// not recognised.
    pub glob_imports: Vec<u32>,
}

struct PathCollector<'a> {
    watched: &'a BTreeSet<String>,
    aliases: BTreeMap<String, String>,
    references: BTreeSet<Reference>,
    opaque_macros: Vec<u32>,
}

impl<'ast> Visit<'ast> for PathCollector<'_> {
    fn visit_item_use(&mut self, _: &'ast syn::ItemUse) {
        // Imports are collected separately.
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        if let Some(first) = segments.first() {
            let line = path.segments[0].ident.span().start().line as u32;
            if segments.len() > 1 && self.watched.contains(first) {
                self.references.insert(Reference {
                    line,
                    krate: first.clone(),
                    path: segments.join("::"),
                });
            } else if path.leading_colon.is_none() {
                if let Some(full) = self.aliases.get(first) {
                    let mut expanded = full.clone();
                    for segment in &segments[1..] {
                        expanded.push_str("::");
                        expanded.push_str(segment);
                    }
                    let krate = full.split("::").next().unwrap_or(full).to_string();
                    self.references.insert(Reference {
                        line,
                        krate,
                        path: expanded,
                    });
                }
            }
        }
        visit::visit_path(self, path);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        // Most macro calls (format!, assert!, vec!, info!) take a list of
        // expressions. Where the contents read as one, look inside.
        match macro_arguments(mac) {
            Some(arguments) => {
                for argument in &arguments {
                    self.visit_expr(argument);
                }
            }
            None => {
                // Blocks inside the body are read as code. A body with
                // none is opaque: nothing in it was looked at.
                let blocks = macro_blocks(mac);
                for block in &blocks {
                    self.visit_block(block);
                }
                if blocks.is_empty() {
                    let line = mac
                        .path
                        .segments
                        .first()
                        .map(|s| s.ident.span().start().line);
                    self.opaque_macros.push(line.unwrap_or(0) as u32);
                }
            }
        }
        visit::visit_macro(self, mac);
    }
}

/// The arguments of a macro call, if they read as a list of expressions.
/// Most macro calls do: `format!`, `assert!`, `vec!`, `info!`.
pub(crate) fn macro_arguments(mac: &syn::Macro) -> Option<Punctuated<syn::Expr, syn::Token![,]>> {
    mac.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated)
        .ok()
}

/// The blocks of code inside a macro call whose body is not a list of
/// expressions, such as `tokio::select!`. Every `{ … }` in the body that
/// reads as a block is returned; one that does not is searched for blocks
/// inside it. What lies outside braces is not read.
pub(crate) fn macro_blocks(mac: &syn::Macro) -> Vec<syn::Block> {
    fn collect(tokens: proc_macro2::TokenStream, found: &mut Vec<syn::Block>) {
        for token in tokens {
            let proc_macro2::TokenTree::Group(group) = token else {
                continue;
            };
            if group.delimiter() == proc_macro2::Delimiter::Brace {
                let whole =
                    proc_macro2::TokenStream::from(proc_macro2::TokenTree::Group(group.clone()));
                if let Ok(block) = syn::parse2::<syn::Block>(whole) {
                    found.push(block);
                    continue;
                }
            }
            collect(group.stream(), found);
        }
    }
    let mut found = Vec::new();
    collect(mac.tokens.clone(), &mut found);
    found
}

/// A Rust source file, parsed once and then asked several questions.
pub struct ParsedFile {
    pub(crate) file: syn::File,
}

impl ParsedFile {
    /// Returns an error naming the line if the text is not Rust this
    /// parser accepts; the caller records a stop.
    pub fn parse(source: &str) -> Result<Self, String> {
        syn::parse_file(source)
            .map(|file| ParsedFile { file })
            .map_err(|e| format!("line {}: {e}", e.span().start().line))
    }

    /// Lists references to the watched crates.
    pub fn references(&self, watched: &BTreeSet<String>) -> FileReferences {
        let file = &self.file;
        let mut imports = ImportCollector {
            watched: Some(watched),
            imports: Vec::new(),
        };
        imports.visit_file(file);
        let mut paths = PathCollector {
            watched,
            aliases: imports.aliases(),
            references: BTreeSet::new(),
            opaque_macros: Vec::new(),
        };
        paths.visit_file(file);
        let glob_imports = imports
            .imports
            .iter()
            .filter(|i| i.path.ends_with("::*"))
            .map(|i| i.line)
            .collect();
        FileReferences {
            imports: imports.imports,
            references: paths.references.into_iter().collect(),
            opaque_macros: paths.opaque_macros,
            glob_imports,
        }
    }
}

/// Parses one file and lists its references to the watched crates.
///
/// `watched` holds crate names as written in source. Returns an error if
/// the text is not Rust this parser accepts; the caller records a stop.
pub fn find_references(source: &str, watched: &BTreeSet<String>) -> Result<FileReferences, String> {
    Ok(ParsedFile::parse(source)?.references(watched))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watched() -> BTreeSet<String> {
        ["secp256k1", "sha2"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    fn paths(source: &str) -> Vec<(u32, String)> {
        find_references(source, &watched())
            .unwrap()
            .references
            .into_iter()
            .map(|r| (r.line, r.path))
            .collect()
    }

    #[test]
    fn a_call_through_an_imported_module() {
        let source = "use secp256k1::schnorr;\nfn f(s: &str) {\n    let sig = schnorr::Signature::from_str(s);\n}\n";
        assert_eq!(
            paths(source),
            [(3, "secp256k1::schnorr::Signature::from_str".to_string())]
        );
    }

    #[test]
    fn a_fully_qualified_path_and_a_type() {
        let source =
            "fn f(k: secp256k1::XOnlyPublicKey) {\n    let _ = secp256k1::Secp256k1::new();\n}\n";
        assert_eq!(
            paths(source),
            [
                (1, "secp256k1::XOnlyPublicKey".to_string()),
                (2, "secp256k1::Secp256k1::new".to_string())
            ]
        );
    }

    #[test]
    fn a_renamed_import() {
        let source = "use sha2::Sha256 as H;\nfn f() { let _ = H::new(); }\n";
        assert_eq!(paths(source), [(2, "sha2::Sha256::new".to_string())]);
    }

    #[test]
    fn references_inside_ordinary_macros_are_found() {
        let source = "use secp256k1::XOnlyPublicKey;\nfn f(s: &str) {\n    assert!(XOnlyPublicKey::from_str(s).is_ok());\n}\n";
        assert_eq!(
            paths(source),
            [(3, "secp256k1::XOnlyPublicKey::from_str".to_string())]
        );
    }

    #[test]
    fn macros_that_are_not_expression_lists_are_reported() {
        let source = "fn f() {\n    custom! { a => b; c => d }\n}\n";
        let found = find_references(source, &watched()).unwrap();
        assert_eq!(found.opaque_macros, [2]);
    }

    #[test]
    fn glob_imports_are_reported() {
        let found = find_references("use sha2::*;\n", &watched()).unwrap();
        assert_eq!(found.glob_imports, [1]);
    }

    #[test]
    fn unwatched_crates_and_local_names_give_nothing() {
        assert!(
            paths("use std::fmt;\nfn f() { let _ = fmt::Error; let _ = other::thing(); }\n")
                .is_empty()
        );
    }

    #[test]
    fn text_that_is_not_rust_is_an_error_with_a_line() {
        let error = find_references("fn f() {\n  let = ;\n}\n", &watched()).unwrap_err();
        assert!(error.starts_with("line 2"), "{error}");
    }

    #[test]
    fn a_macro_body_with_blocks_is_read_and_is_not_opaque() {
        let source = "use secp256k1::XOnlyPublicKey;\nasync fn f(s: &str) {\n    tokio::select! {\n        _ = wait() => {\n            let _ = XOnlyPublicKey::from_str(s);\n        },\n    }\n}\n";
        let parsed = ParsedFile::parse(source).unwrap();
        let found = parsed.references(&BTreeSet::from(["secp256k1".to_string()]));
        assert_eq!(found.opaque_macros, Vec::<u32>::new());
        assert!(found
            .references
            .iter()
            .any(|r| r.line == 5 && r.path == "secp256k1::XOnlyPublicKey::from_str"));
    }

    #[test]
    fn a_macro_body_with_no_block_is_still_opaque() {
        let source = "fn f() {\n    my_dsl!(a => b; c => d);\n}\n";
        let parsed = ParsedFile::parse(source).unwrap();
        assert_eq!(
            parsed
                .references(&BTreeSet::from(["secp256k1".to_string()]))
                .opaque_macros,
            [2]
        );
    }
}
