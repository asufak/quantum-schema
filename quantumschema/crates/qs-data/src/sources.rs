//! Calls that make a cryptographic object.

use qs_model::Object;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// Called by path: `KeyPair::generate()`.
    Function,
    /// Called on a value: `key.sign(message, noise)`.
    Method,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The crate, as written in Rust source.
    #[serde(rename = "crate")]
    pub krate: String,
    /// The type the function belongs to.
    pub on: String,
    pub name: String,
    pub kind: SourceKind,
    /// For a method: how many arguments besides the value it is called on.
    #[serde(default)]
    pub arguments: Option<usize>,
    pub object: Object,
    /// Size today, raw, where the algorithm fixes it.
    #[serde(default)]
    pub bytes: Option<u64>,
    pub algorithm: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub verified_versions: Vec<String>,
    #[serde(default)]
    pub source: Option<String>,
}

impl Source {
    /// Stable id of the row, recorded in the site it gives rise to.
    pub fn row_id(&self) -> String {
        format!("{}/{}/{}", self.krate, self.on, self.name)
    }

    /// Whether the row was confirmed against this exact version of the crate.
    pub fn verified_for(&self, version: &str) -> bool {
        self.verified_versions.iter().any(|v| v == version)
    }
}

/// What a named field of a type from a crate is: `pair.pk`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    #[serde(rename = "crate")]
    pub krate: String,
    pub of: String,
    pub field: String,
    pub object: Object,
    #[serde(default)]
    pub bytes: Option<u64>,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceTable {
    pub version: String,
    #[serde(rename = "source")]
    pub sources: Vec<Source>,
    #[serde(rename = "part", default)]
    pub parts: Vec<Part>,
}

impl SourceTable {
    /// The row for a function called by its path, with imports expanded:
    /// `ed25519_compact::KeyPair::generate`.
    pub fn match_function(&self, path: &str) -> Option<&Source> {
        let (krate, rest) = path.split_once("::")?;
        let (on, name) = rest.rsplit_once("::")?;
        // The type may be reached through a module of the crate.
        let on = on.rsplit("::").next()?;
        self.sources.iter().find(|row| {
            row.kind == SourceKind::Function
                && row.krate == krate
                && row.on == on
                && row.name == name
        })
    }

    /// Rows for a method called by this name with this many arguments,
    /// among the crates a file imports. More than one row means the call
    /// cannot be told apart by name: the caller decides what to do.
    pub fn match_method<'a>(
        &'a self,
        name: &str,
        arguments: usize,
        imported: impl Fn(&str) -> bool,
    ) -> Vec<&'a Source> {
        self.sources
            .iter()
            .filter(|row| {
                row.kind == SourceKind::Method
                    && row.name == name
                    && row.arguments == Some(arguments)
                    && imported(&row.krate)
            })
            .collect()
    }

    /// What a field of a type of a crate is.
    pub fn part(&self, krate: &str, of: &str, field: &str) -> Option<&Part> {
        self.parts
            .iter()
            .find(|p| p.krate == krate && p.of == of && p.field == field)
    }

    /// The row with a given id.
    pub fn by_row_id(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|row| row.row_id() == id)
    }
}

pub fn sources() -> &'static SourceTable {
    static TABLE: OnceLock<SourceTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/sources.toml")).expect("sources.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_ids_are_unique_and_methods_state_their_arguments() {
        let table = sources();
        let mut ids: Vec<String> = table.sources.iter().map(Source::row_id).collect();
        let before = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(before, ids.len());
        for row in &table.sources {
            assert_eq!(
                row.kind == SourceKind::Method,
                row.arguments.is_some(),
                "{}",
                row.row_id()
            );
            // Nothing claims to have been read without saying where.
            assert!(row.verified_versions.is_empty() || row.source.is_some());
        }
    }

    #[test]
    fn a_function_is_matched_by_its_path() {
        let table = sources();
        let row = table
            .match_function("ed25519_compact::KeyPair::from_seed")
            .unwrap();
        assert_eq!((row.object, row.bytes), (Object::PrivateKey, Some(64)));
        assert!(row.verified_for("2.6.0") && !row.verified_for("2.0.4"));
        assert!(table
            .match_function("ed25519_compact::KeyPair::sign")
            .is_none());
        assert!(table.match_function("other::KeyPair::from_seed").is_none());
        assert!(table.match_function("from_seed").is_none());
    }

    #[test]
    fn a_method_is_matched_by_name_and_arguments_where_the_crate_is_imported() {
        let table = sources();
        let imports = |krate: &str| krate == "ed25519_compact";
        let found = table.match_method("sign", 2, imports);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].object, found[0].bytes),
            (Object::Signature, Some(64))
        );
        // The system's own `sign(&self, key, bytes)` has the same shape:
        // only the import tells them apart, and without it nothing matches.
        assert!(table.match_method("sign", 2, |_| false).is_empty());
        assert!(table.match_method("sign", 1, imports).is_empty());
        assert!(table
            .match_function("ed25519_compact::SecretKey::sign")
            .is_none());
    }

    #[test]
    fn a_field_of_a_key_pair_is_one_half_of_it() {
        let table = sources();
        let pk = table.part("ed25519_compact", "KeyPair", "pk").unwrap();
        assert_eq!((pk.object, pk.bytes), (Object::PublicKey, Some(32)));
        let sk = table.part("ed25519_compact", "KeyPair", "sk").unwrap();
        assert_eq!(sk.object, Object::PrivateKey);
        assert!(table.part("ed25519_compact", "KeyPair", "other").is_none());
    }
}
