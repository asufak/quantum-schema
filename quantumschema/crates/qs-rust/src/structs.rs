//! Struct definitions: which fields a type has, and which hold lists.

use crate::ParsedFile;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDef {
    pub name: String,
    pub line: u32,
    /// The innermost type's name, with `Option`, `Vec`, `Box`, references
    /// and the like taken off: `String` for `Option<Vec<String>>`.
    pub type_name: String,
    /// How many list types the value is wrapped in: 1 for `Vec<String>`,
    /// 2 for `Vec<Vec<String>>`, 0 for a single value.
    pub list_depth: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDef {
    pub name: String,
    pub line: u32,
    pub fields: Vec<FieldDef>,
}

impl StructDef {
    pub fn field(&self, name: &str) -> Option<&FieldDef> {
        self.fields.iter().find(|f| f.name == name)
    }
}

const LISTS: &[&str] = &["Vec", "VecDeque", "HashSet", "BTreeSet", "LinkedList"];
const MAPS: &[&str] = &["HashMap", "BTreeMap", "IndexMap"];
const WRAPPERS: &[&str] = &[
    "Option", "Box", "Arc", "Rc", "Cow", "RefCell", "Mutex", "RwLock",
];

/// The innermost type name of a type, and how many lists it sits in.
/// `None` for types that are not a plain path: tuples, functions, maps.
pub fn innermost(ty: &syn::Type) -> Option<(String, u8)> {
    match ty {
        syn::Type::Reference(reference) => innermost(&reference.elem),
        syn::Type::Paren(inner) => innermost(&inner.elem),
        syn::Type::Group(inner) => innermost(&inner.elem),
        syn::Type::Slice(slice) => innermost(&slice.elem).map(|(name, depth)| (name, depth + 1)),
        syn::Type::Path(path) if path.qself.is_none() => {
            let last = path.path.segments.last()?;
            let name = last.ident.to_string();
            if MAPS.contains(&name.as_str()) {
                return None;
            }
            let list = LISTS.contains(&name.as_str());
            if !list && !WRAPPERS.contains(&name.as_str()) {
                return Some((name, 0));
            }
            let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
                return None;
            };
            // The last type argument: `Cow<'a, str>` has a lifetime first.
            let inner = arguments.args.iter().rev().find_map(|a| match a {
                syn::GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })?;
            innermost(inner).map(|(name, depth)| (name, depth + u8::from(list)))
        }
        _ => None,
    }
}

#[derive(Default)]
struct StructCollector {
    found: Vec<StructDef>,
}

impl<'ast> Visit<'ast> for StructCollector {
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let fields = item
            .fields
            .iter()
            .filter_map(|field| {
                let (type_name, list_depth) = innermost(&field.ty)?;
                Some(FieldDef {
                    name: field.ident.as_ref()?.to_string(),
                    line: field.ident.span().start().line as u32,
                    type_name,
                    list_depth,
                })
            })
            .collect();
        self.found.push(StructDef {
            name: item.ident.to_string(),
            line: item.ident.span().start().line as u32,
            fields,
        });
        visit::visit_item_struct(self, item);
    }
}

impl ParsedFile {
    /// Every struct with named fields in the file, in source order. A
    /// field whose type is a tuple, a map or a function is left out.
    pub fn structs(&self) -> Vec<StructDef> {
        let mut collector = StructCollector::default();
        collector.visit_file(&self.file);
        collector.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "/// An event.\npub struct Event {\n    pub id: String,\n    pub pubkey: String,\n    #[serde(skip)]\n    pub delegated_by: Option<String>,\n    pub tags: Vec<Vec<String>>,\n    pub authors: Option<Vec<String>>,\n    pub index: Option<HashMap<char, HashSet<String>>>,\n    pub name: &'static str,\n    pub parts: &'static [u8],\n}\nstruct Unit;\n";

    fn fields() -> Vec<(String, u32, String, u8)> {
        let structs = ParsedFile::parse(SOURCE).unwrap().structs();
        assert_eq!(structs[0].name, "Event");
        assert_eq!(structs[0].line, 2);
        structs[0]
            .fields
            .iter()
            .map(|f| (f.name.clone(), f.line, f.type_name.clone(), f.list_depth))
            .collect()
    }

    #[test]
    fn single_values_and_lists() {
        let fields = fields();
        assert_eq!(fields[0], ("id".to_string(), 3, "String".to_string(), 0));
        assert_eq!(
            fields[2],
            ("delegated_by".to_string(), 6, "String".to_string(), 0)
        );
        assert_eq!(fields[3], ("tags".to_string(), 7, "String".to_string(), 2));
        assert_eq!(
            fields[4],
            ("authors".to_string(), 8, "String".to_string(), 1)
        );
    }

    #[test]
    fn references_and_slices() {
        let fields = fields();
        assert!(fields.contains(&("name".to_string(), 10, "str".to_string(), 0)));
        assert!(fields.contains(&("parts".to_string(), 11, "u8".to_string(), 1)));
    }

    #[test]
    fn a_map_is_not_described_and_a_unit_struct_has_no_fields() {
        assert!(!fields().iter().any(|f| f.0 == "index"));
        let structs = ParsedFile::parse(SOURCE).unwrap().structs();
        assert!(structs[1].fields.is_empty());
    }
}
