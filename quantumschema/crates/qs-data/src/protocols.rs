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

/// What stands at one position of an entry of a list field, where the
/// entries are themselves lists: the value of a tag.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolValue {
    pub id: String,
    pub list_field: String,
    /// Position inside an entry, counted from 0.
    pub position: usize,
    pub what: String,
    pub object: Object,
    pub encoding: Encoding,
    /// Text of the shortest value before and after the object.
    pub before: String,
    pub after: String,
    /// How the value can be longer than its shortest form, in words.
    #[serde(default)]
    pub longer: Option<String>,
    pub verified: bool,
    pub source: String,
}

impl ProtocolValue {
    /// Characters of the shortest value besides the object.
    pub fn extra(&self) -> u64 {
        (self.before.chars().count() + self.after.chars().count()) as u64
    }

    /// Whether the value is the object and nothing else.
    pub fn is_whole(&self) -> bool {
        self.extra() == 0
    }
}

/// The size of an object as a protocol defines it, for a system whose
/// own code does not show it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectToday {
    pub object: Object,
    /// Size in bytes, before any text encoding.
    pub bytes: u64,
    pub algorithm: String,
    pub verified: bool,
    pub source: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Protocol {
    pub id: String,
    pub name: String,
    /// What the protocol says each kind of object is today.
    #[serde(rename = "today", default)]
    pub today: Vec<ObjectToday>,
    /// A struct that has all of these fields is taken to be the message.
    pub recognised_by_fields: Vec<String>,
    pub verified: bool,
    pub source: String,
    #[serde(rename = "entry", default)]
    pub entries: Vec<ProtocolEntry>,
    #[serde(rename = "value", default)]
    pub values: Vec<ProtocolValue>,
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

/// A document recognised by text in the code, with the entries it holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub id: String,
    pub name: String,
    /// The protocol whose keys the document holds, if it is one of the
    /// table's: its sizes today apply to the document's entries.
    #[serde(default)]
    pub protocol: Option<String>,
    /// Text that appears in a string literal where the system handles the
    /// document: the path of its URL.
    pub recognised_by_text: String,
    /// What an entry is called: "name".
    pub what: String,
    pub object: Object,
    pub encoding: Encoding,
    /// What is written before and after the object in the shortest entry.
    pub before: String,
    pub after: String,
    /// The document with no entries.
    pub around: String,
    #[serde(default)]
    pub longer: Option<String>,
    pub verified: bool,
    pub source: String,
}

impl Document {
    /// Characters the shortest entry adds around the object.
    pub fn overhead(&self) -> u64 {
        (self.before.chars().count() + self.after.chars().count()) as u64
    }
}

/// A value made of parts joined by a separator, one of which is a
/// cryptographic object.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenForm {
    pub id: String,
    pub name: String,
    pub separator: String,
    pub parts: usize,
    /// The part that is the object, counted from 0.
    pub object_part: usize,
    pub object: Object,
    pub encoding: Encoding,
    /// Words one of which must appear in a name near the value before a
    /// value split on the separator is taken to be this form.
    pub named_by: Vec<String>,
    #[serde(default)]
    pub longer: Option<String>,
    pub verified: bool,
    pub source: String,
}

impl TokenForm {
    /// Characters the form adds between its parts.
    pub fn separators(&self) -> u64 {
        (self.parts.saturating_sub(1) * self.separator.chars().count()) as u64
    }

    /// The word of `named_by` found in `name`, if any.
    pub fn named_in(&self, name: &str) -> Option<&str> {
        let words = crate::words(name);
        self.named_by
            .iter()
            .find(|wanted| words.iter().any(|w| w == *wanted))
            .map(String::as_str)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolTable {
    pub version: String,
    #[serde(rename = "protocol")]
    pub protocols: Vec<Protocol>,
    #[serde(rename = "document", default)]
    pub documents: Vec<Document>,
    #[serde(rename = "token", default)]
    pub tokens: Vec<TokenForm>,
}

impl ProtocolTable {
    /// The protocol a row belongs to: the one that holds an entry or a
    /// value with this id, or that a document with this id names.
    pub fn protocol_of(&self, row: &str) -> Option<&Protocol> {
        let named = self
            .documents
            .iter()
            .find(|d| d.id == row)
            .and_then(|d| d.protocol.as_deref());
        self.protocols.iter().find(|p| {
            Some(p.id.as_str()) == named
                || p.entries.iter().any(|e| e.id == row)
                || p.values.iter().any(|v| v.id == row)
        })
    }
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

    #[test]
    fn the_value_of_a_tag_is_a_key_alone_or_a_key_inside_a_longer_text() {
        let values = &event().values;
        let p = values
            .iter()
            .find(|v| v.id == "nostr/event/tag-p/value")
            .unwrap();
        assert!(p.is_whole());
        assert_eq!((p.position, p.encoding), (1, Encoding::Hex));
        let a = values
            .iter()
            .find(|v| v.id == "nostr/event/tag-a/value")
            .unwrap();
        // "0:" before the key and ":" after it.
        assert_eq!(a.extra(), 3);
        assert!(!a.is_whole());
        assert!(a.longer.as_deref().unwrap().contains("30023:<key>:<d>"));
        assert!(values.iter().all(|v| v.verified && !v.source.is_empty()));
    }

    #[test]
    fn the_nip05_document_is_recognised_by_its_url_and_an_entry_adds_seven() {
        let document = &protocols().documents[0];
        assert_eq!(document.id, "nostr/nip05/names");
        assert_eq!(document.recognised_by_text, "/.well-known/nostr.json");
        // "a":" before the key and ", after it.
        assert_eq!(document.overhead(), 7);
        assert_eq!(document.around.chars().count(), 12);
        assert!(document.verified && document.source.contains("05.md"));
    }

    #[test]
    fn a_protocol_says_what_its_keys_and_signatures_are_today() {
        let table = protocols();
        let nostr = table.protocol_of("nostr/event/tag-p").unwrap();
        assert_eq!(nostr.id, "nostr/event");
        let sizes: Vec<(Object, u64)> = nostr.today.iter().map(|t| (t.object, t.bytes)).collect();
        assert_eq!(sizes, [(Object::PublicKey, 32), (Object::Signature, 64)]);
        assert!(nostr
            .today
            .iter()
            .all(|t| t.verified && t.source.contains("NIP-01")));
        // A value's row and the document that names the protocol lead to it too.
        assert_eq!(
            table.protocol_of("nostr/event/tag-a/value").unwrap().id,
            "nostr/event"
        );
        assert_eq!(
            table.protocol_of("nostr/nip05/names").unwrap().id,
            "nostr/event"
        );
        assert!(table.protocol_of("no/such/row").is_none());
    }

    #[test]
    fn a_document_names_only_a_protocol_the_table_has() {
        let table = protocols();
        for document in &table.documents {
            if let Some(named) = &document.protocol {
                assert!(table.protocols.iter().any(|p| &p.id == named), "{named}");
            }
        }
    }

    #[test]
    fn the_compact_jws_row() {
        let table = protocols();
        let jws = table
            .tokens
            .iter()
            .find(|t| t.id == "jose/jws-compact")
            .unwrap();
        assert_eq!(
            (jws.separator.as_str(), jws.parts, jws.object_part),
            (".", 3, 2)
        );
        assert_eq!(
            (jws.object, jws.encoding),
            (Object::Signature, Encoding::Base64Url)
        );
        assert_eq!(jws.separators(), 2);
        assert!(jws.verified && jws.source.contains("RFC 7515"));
        // A name says so, in any of the usual spellings; a host does not.
        assert_eq!(jws.named_in("validate_jwt"), Some("jwt"));
        assert_eq!(jws.named_in("JwtHeader"), Some("jwt"));
        assert_eq!(jws.named_in("accessToken"), Some("token"));
        assert_eq!(jws.named_in("hostname"), None);
        assert_eq!(jws.named_in("tokenizer"), None);
    }
}
