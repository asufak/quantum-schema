//! What a protocol says its messages hold, where the code does not.

use qs_model::{Encoding, Object};
use serde::Deserialize;
use std::sync::OnceLock;

/// A repeated entry of a protocol message that carries an object.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolEntry {
    /// Stable row id, named by every site made from the row.
    pub id: String,
    /// The field of the message that holds the entries.
    pub list_field: String,
    /// What an entry is called, for the report: "p tag".
    pub what: String,
    pub object: Object,
    pub encoding: Encoding,
    /// What is written before and after the object in the shortest entry.
    pub before: String,
    pub after: String,
    pub verified: bool,
    pub source: String,
}

impl ProtocolEntry {
    /// Characters the shortest entry adds around the object.
    pub fn overhead(&self) -> u64 {
        (self.before.chars().count() + self.after.chars().count()) as u64
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Protocol {
    pub id: String,
    pub name: String,
    /// A struct that has all of these fields is taken to be the message.
    pub recognised_by_fields: Vec<String>,
    pub verified: bool,
    pub source: String,
    #[serde(rename = "entry", default)]
    pub entries: Vec<ProtocolEntry>,
}

impl Protocol {
    /// Whether a struct with these field names is taken to be the message.
    pub fn recognises<'a>(&self, mut fields: impl Iterator<Item = &'a str> + Clone) -> bool {
        self.recognised_by_fields
            .iter()
            .all(|wanted| fields.clone().any(|f| f == wanted))
            && fields.next().is_some()
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolTable {
    pub version: String,
    #[serde(rename = "protocol")]
    pub protocols: Vec<Protocol>,
}

pub fn protocols() -> &'static ProtocolTable {
    static TABLE: OnceLock<ProtocolTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/protocols.toml"))
            .expect("protocols.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event() -> &'static Protocol {
        protocols()
            .protocols
            .iter()
            .find(|p| p.id == "nostr/event")
            .unwrap()
    }

    #[test]
    fn a_p_tag_adds_nine_characters_around_the_key() {
        let p = event()
            .entries
            .iter()
            .find(|e| e.id == "nostr/event/tag-p")
            .unwrap();
        assert_eq!((p.before.as_str(), p.after.as_str()), ("[\"p\",\"", "\"],"));
        assert_eq!(p.overhead(), 9);
        assert_eq!((p.object, p.encoding), (Object::PublicKey, Encoding::Hex));
    }

    #[test]
    fn a_struct_is_recognised_only_with_every_field() {
        let all = [
            "id",
            "pubkey",
            "created_at",
            "kind",
            "tags",
            "content",
            "sig",
            "extra",
        ];
        assert!(event().recognises(all.iter().copied()));
        assert!(!event().recognises(all[1..].iter().copied()));
        assert!(!event().recognises(std::iter::empty()));
    }

    #[test]
    fn ids_are_unique_and_every_row_names_its_source() {
        let mut ids = Vec::new();
        for protocol in &protocols().protocols {
            assert!(!protocol.source.is_empty());
            ids.push(protocol.id.as_str());
            for entry in &protocol.entries {
                assert!(!entry.source.is_empty());
                assert!(protocol.recognised_by_fields.contains(&entry.list_field));
                ids.push(entry.id.as_str());
            }
        }
        let before = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(before, ids.len());
    }
}
