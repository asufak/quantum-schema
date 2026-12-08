//! Which of the system's types hold which: enum variants and struct
//! fields, by name.

use crate::structs::innermost;
use crate::{ParsedFile, StructDef};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use syn::visit::{self, Visit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantDef {
    pub name: String,
    /// The innermost type name of each value the variant carries, in
    /// order. Values whose type is a tuple, a map or a function are left
    /// out.
    pub payload: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDef {
    pub name: String,
    pub line: u32,
    pub variants: Vec<VariantDef>,
}

#[derive(Default)]
struct EnumCollector {
    found: Vec<EnumDef>,
}

impl<'ast> Visit<'ast> for EnumCollector {
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let variants = item
            .variants
            .iter()
            .map(|variant| VariantDef {
                name: variant.ident.to_string(),
                payload: variant
                    .fields
                    .iter()
                    .filter_map(|field| innermost(&field.ty).map(|(name, _)| name))
                    .collect(),
            })
            .collect();
        self.found.push(EnumDef {
            name: item.ident.to_string(),
            line: item.ident.span().start().line as u32,
            variants,
        });
        visit::visit_item_enum(self, item);
    }
}

impl ParsedFile {
    /// Every enum in the file, in source order.
    pub fn enums(&self) -> Vec<EnumDef> {
        let mut collector = EnumCollector::default();
        collector.visit_file(&self.file);
        collector.found
    }
}

/// The types of a system by name, and what each holds.
///
/// Names are not qualified: two types of the same name in different
/// modules are taken for one, with the fields and variants of both.
#[derive(Debug, Default, Clone)]
pub struct TypeGraph {
    /// Type name -> (how the step is written, the type it leads to).
    holds: BTreeMap<String, Vec<(String, String)>>,
}

impl TypeGraph {
    pub fn add_struct(&mut self, definition: &StructDef) {
        let steps = self.holds.entry(definition.name.clone()).or_default();
        for field in &definition.fields {
            steps.push((
                format!("{}.{}", definition.name, field.name),
                field.type_name.clone(),
            ));
        }
    }

    pub fn add_enum(&mut self, definition: &EnumDef) {
        let steps = self.holds.entry(definition.name.clone()).or_default();
        for variant in &definition.variants {
            for payload in &variant.payload {
                steps.push((
                    format!("{}::{}", definition.name, variant.name),
                    payload.clone(),
                ));
            }
        }
    }

    /// The shortest way from `from` to `to` through fields and variants,
    /// as the steps taken: `["NostrMessage::EventMsg", "EventCmd.event"]`.
    /// Empty when they are the same type. With `variant`, only that
    /// variant of `from` is entered.
    pub fn path(&self, from: &str, variant: Option<&str>, to: &str) -> Option<Vec<String>> {
        if from == to && variant.is_none() {
            return Some(Vec::new());
        }
        let only = variant.map(|v| format!("{from}::{v}"));
        let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
        let mut queue: VecDeque<(&str, Vec<String>)> = VecDeque::from([(from, Vec::new())]);
        while let Some((at, path)) = queue.pop_front() {
            for (step, next) in self.holds.get(at).map(Vec::as_slice).unwrap_or(&[]) {
                if path.is_empty() && only.as_ref().is_some_and(|only| only != step) {
                    continue;
                }
                let mut path = path.clone();
                path.push(step.clone());
                if next == to {
                    return Some(path);
                }
                if seen.insert(next) {
                    queue.push_back((next, path));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "pub enum NostrMessage {\n    EventMsg(EventCmd),\n    SubMsg(Subscription),\n    CloseMsg(CloseCmd),\n    Ping,\n}\npub struct EventCmd {\n    cmd: String,\n    event: Event,\n}\npub struct Event {\n    pub pubkey: String,\n    pub tags: Vec<Vec<String>>,\n}\npub struct Subscription {\n    pub id: String,\n    pub filters: Vec<ReqFilter>,\n}\npub struct ReqFilter {\n    pub authors: Option<Vec<String>>,\n}\npub struct CloseCmd {\n    id: String,\n}\n";

    fn graph() -> TypeGraph {
        let parsed = ParsedFile::parse(SOURCE).unwrap();
        let mut graph = TypeGraph::default();
        for definition in parsed.structs() {
            graph.add_struct(&definition);
        }
        for definition in parsed.enums() {
            graph.add_enum(&definition);
        }
        graph
    }

    #[test]
    fn variants_and_what_they_carry() {
        let enums = ParsedFile::parse(SOURCE).unwrap().enums();
        assert_eq!((enums[0].name.as_str(), enums[0].line), ("NostrMessage", 1));
        assert_eq!(enums[0].variants[0].payload, ["EventCmd"]);
        assert!(enums[0].variants[3].payload.is_empty());
    }

    #[test]
    fn the_way_from_a_message_to_a_type_inside_it() {
        let graph = graph();
        assert_eq!(
            graph.path("NostrMessage", None, "Event").unwrap(),
            ["NostrMessage::EventMsg", "EventCmd.event"]
        );
        assert_eq!(
            graph.path("NostrMessage", None, "ReqFilter").unwrap(),
            ["NostrMessage::SubMsg", "Subscription.filters"]
        );
        assert_eq!(
            graph.path("Event", None, "Event").unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(graph.path("Event", None, "NostrMessage"), None);
    }

    #[test]
    fn one_variant_only() {
        let graph = graph();
        assert!(graph
            .path("NostrMessage", Some("EventMsg"), "Event")
            .is_some());
        // A request is not inside an EVENT message.
        assert_eq!(
            graph.path("NostrMessage", Some("EventMsg"), "ReqFilter"),
            None
        );
        assert_eq!(graph.path("NostrMessage", Some("Ping"), "Event"), None);
    }
}
