//! Which names in a file come from a watched crate.

use std::collections::{BTreeMap, BTreeSet};
use syn::visit::Visit;
use syn::UseTree;

/// An import of something from a watched crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    /// The full path, for example `secp256k1::schnorr::Signature`.
    pub path: String,
    /// The name it is known by in the file. `None` for a glob import.
    pub bound_as: Option<String>,
    pub line: u32,
}

#[derive(Default)]
pub(crate) struct ImportCollector<'a> {
    pub watched: Option<&'a BTreeSet<String>>,
    pub imports: Vec<Import>,
}

impl ImportCollector<'_> {
    fn walk(&mut self, tree: &UseTree, prefix: &mut Vec<String>, line: u32) {
        match tree {
            UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.walk(&path.tree, prefix, line);
                prefix.pop();
            }
            UseTree::Group(group) => {
                for item in &group.items {
                    self.walk(item, prefix, line);
                }
            }
            UseTree::Name(name) => {
                let ident = name.ident.to_string();
                // `use a::b::{self}` binds `b`.
                let (full, bound) = if ident == "self" {
                    (prefix.join("::"), prefix.last().cloned())
                } else {
                    (join(prefix, &ident), Some(ident))
                };
                self.push(prefix, full, bound, line);
            }
            UseTree::Rename(rename) => {
                let ident = rename.ident.to_string();
                let full = if ident == "self" {
                    prefix.join("::")
                } else {
                    join(prefix, &ident)
                };
                let bound = rename.rename.to_string();
                // `as _` brings a trait into scope without a name.
                self.push(prefix, full, (bound != "_").then_some(bound), line);
            }
            UseTree::Glob(_) => {
                let full = format!("{}::*", prefix.join("::"));
                self.push(prefix, full, None, line);
            }
        }
    }

    fn push(&mut self, prefix: &[String], path: String, bound_as: Option<String>, line: u32) {
        let first = prefix.first().map(String::as_str).unwrap_or(path.as_str());
        let first = first.split("::").next().unwrap_or(first);
        // With nothing to watch for, every import is kept.
        if self.watched.is_none_or(|w| w.contains(first)) {
            self.imports.push(Import {
                path,
                bound_as,
                line,
            });
        }
    }

    /// Names bound in the file, mapped to the path they stand for.
    pub fn aliases(&self) -> BTreeMap<String, String> {
        self.imports
            .iter()
            .filter_map(|i| i.bound_as.clone().map(|name| (name, i.path.clone())))
            .collect()
    }
}

fn join(prefix: &[String], last: &str) -> String {
    if prefix.is_empty() {
        last.to_string()
    } else {
        format!("{}::{last}", prefix.join("::"))
    }
}

impl<'ast> Visit<'ast> for ImportCollector<'_> {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let line = item.use_token.span.start().line as u32;
        self.walk(&item.tree, &mut Vec::new(), line);
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        let name = item.ident.to_string();
        if self.watched.is_some_and(|w| w.contains(&name)) {
            let bound = item.rename.as_ref().map(|(_, alias)| alias.to_string());
            self.imports.push(Import {
                path: name.clone(),
                bound_as: Some(bound.unwrap_or(name)),
                line: item.extern_token.span.start().line as u32,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn imports(source: &str) -> Vec<(String, Option<String>, u32)> {
        let watched: BTreeSet<String> = ["secp256k1", "sha2"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let file = syn::parse_file(source).unwrap();
        let mut c = ImportCollector {
            watched: Some(&watched),
            imports: Vec::new(),
        };
        c.visit_file(&file);
        c.imports
            .into_iter()
            .map(|i| (i.path, i.bound_as, i.line))
            .collect()
    }

    fn named(path: &str, name: &str, line: u32) -> (String, Option<String>, u32) {
        (path.to_string(), Some(name.to_string()), line)
    }

    #[test]
    fn simple_and_grouped_imports() {
        assert_eq!(
            imports(
                "use secp256k1::{schnorr, XOnlyPublicKey};\nuse std::fmt;\nuse sha2::Sha256;\n"
            ),
            [
                named("secp256k1::schnorr", "schnorr", 1),
                named("secp256k1::XOnlyPublicKey", "XOnlyPublicKey", 1),
                named("sha2::Sha256", "Sha256", 3),
            ]
        );
    }

    #[test]
    fn renames_self_and_globs() {
        assert_eq!(
            imports("use secp256k1::schnorr::{self, Signature as Sig};\nuse sha2::*;\nuse sha2::Digest as _;\n"),
            [
                named("secp256k1::schnorr", "schnorr", 1),
                named("secp256k1::schnorr::Signature", "Sig", 1),
                ("sha2::*".to_string(), None, 2),
                ("sha2::Digest".to_string(), None, 3),
            ]
        );
    }

    #[test]
    fn the_crate_itself_and_imports_inside_functions() {
        assert_eq!(
            imports("use secp256k1;\nfn f() {\n    use sha2::Sha256;\n}\n"),
            [
                named("secp256k1", "secp256k1", 1),
                named("sha2::Sha256", "Sha256", 3)
            ]
        );
    }

    #[test]
    fn local_modules_with_similar_paths_are_ignored() {
        assert!(imports("use crate::secp256k1::Thing;\nuse self::sha2::X;\n").is_empty());
    }
}
