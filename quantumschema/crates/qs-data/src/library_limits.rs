//! Library settings that bound the size of what a system receives.

use qs_model::Unit;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryLimit {
    /// Stable row id, named by every constraint tied through the row.
    pub id: String,
    /// The crate, as written in Rust source.
    #[serde(rename = "crate")]
    pub krate: String,
    /// The configuration struct and the field that holds the limit.
    #[serde(rename = "struct")]
    pub struct_name: String,
    pub field: String,
    /// What the setting bounds, in words.
    pub what: String,
    /// Variants of the library's message type whose payload it bounds.
    pub bounds: Vec<String>,
    pub unit: Unit,
    /// Versions of the crate whose source was read for this row.
    pub verified_versions: Vec<String>,
    pub source: String,
    #[serde(default)]
    pub note: Option<String>,
}

impl LibraryLimit {
    /// Whether the row was read in this exact version of the crate.
    pub fn verified_for(&self, version: &str) -> bool {
        self.verified_versions.iter().any(|v| v == version)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryLimitTable {
    pub version: String,
    #[serde(rename = "limit")]
    pub limits: Vec<LibraryLimit>,
}

impl LibraryLimitTable {
    /// The row for a field of a configuration struct, by their names.
    pub fn for_field(&self, struct_name: &str, field: &str) -> Option<&LibraryLimit> {
        self.limits
            .iter()
            .find(|l| l.struct_name == struct_name && l.field == field)
    }
}

pub fn library_limits() -> &'static LibraryLimitTable {
    static TABLE: OnceLock<LibraryLimitTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/library_limits.toml"))
            .expect("library_limits.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_websocket_message_limit_is_a_row_and_the_frame_limit_is_not() {
        let table = library_limits();
        let row = table
            .for_field("WebSocketConfig", "max_message_size")
            .unwrap();
        assert_eq!(row.krate, "tungstenite");
        assert_eq!(row.unit, Unit::Bytes);
        assert!(row.bounds.contains(&"Message::Text".to_string()));
        assert!(row.verified_for("0.17.3"));
        assert!(
            !row.verified_for("0.21.0"),
            "another version is another source"
        );
        assert!(table
            .for_field("WebSocketConfig", "max_frame_size")
            .is_none());
    }

    #[test]
    fn ids_are_unique_and_every_row_names_its_source() {
        let mut ids: Vec<&str> = library_limits()
            .limits
            .iter()
            .map(|l| l.id.as_str())
            .collect();
        let before = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(before, ids.len());
        assert!(library_limits().limits.iter().all(|l| !l.source.is_empty()));
    }
}
