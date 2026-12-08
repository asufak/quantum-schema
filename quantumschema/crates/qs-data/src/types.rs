//! Library types that accept exactly one size.

use crate::encoded_len;
use qs_model::{Encoding, Object, Unit};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownType {
    /// The crate, as written in Rust source.
    #[serde(rename = "crate")]
    pub krate: String,
    /// Paths under the crate by which the type is reached.
    pub types: Vec<String>,
    /// The associated function that parses it.
    pub function: String,
    pub object: Object,
    pub algorithm: String,
    pub encoding: Encoding,
    /// Size of the object the function accepts.
    pub bytes: u64,
    /// Versions of the crate whose source was read to confirm this row.
    /// A library can change what a function accepts, so a row is verified
    /// for those versions and no others.
    #[serde(default)]
    pub verified_versions: Vec<String>,
    /// Where in the crate it was read, once verified for any version.
    #[serde(default)]
    pub source: Option<String>,
}

impl KnownType {
    /// Stable id of the row, recorded in every constraint that uses it.
    pub fn row_id(&self) -> String {
        format!("{}/{}/{}", self.krate, self.types[0], self.function)
    }

    /// Whether the row was confirmed against this exact version of the crate.
    pub fn verified_for(&self, version: &str) -> bool {
        self.verified_versions.iter().any(|v| v == version)
    }

    /// The length the function accepts, in the unit its input is counted in:
    /// characters for text, bytes for a slice.
    pub fn accepted_length(&self) -> Option<(u64, Unit)> {
        let unit = if self.encoding == Encoding::Raw {
            Unit::Bytes
        } else {
            Unit::Characters
        };
        encoded_len(self.bytes, self.encoding).map(|length| (length, unit))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownTypeTable {
    pub version: String,
    #[serde(rename = "type")]
    pub types: Vec<KnownType>,
}

impl KnownTypeTable {
    /// The row with a given id, as recorded in a constraint.
    pub fn by_row_id(&self, id: &str) -> Option<&KnownType> {
        self.types.iter().find(|row| row.row_id() == id)
    }

    /// Finds the row for a path as it appears in source with imports
    /// expanded, for example `secp256k1::schnorr::Signature::from_str`.
    pub fn match_path(&self, path: &str) -> Option<&KnownType> {
        let (krate, rest) = path.split_once("::")?;
        let (type_path, function) = rest.rsplit_once("::")?;
        self.types.iter().find(|row| {
            row.krate == krate
                && row.function == function
                && row.types.iter().any(|t| t == type_path)
        })
    }
}

pub fn known_types() -> &'static KnownTypeTable {
    static TABLE: OnceLock<KnownTypeTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/known_types.toml"))
            .expect("known_types.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_ids_are_unique() {
        let mut ids: Vec<String> = known_types().types.iter().map(KnownType::row_id).collect();
        let before = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    #[test]
    fn the_relay_signature_parse_resolves() {
        let row = known_types()
            .match_path("secp256k1::schnorr::Signature::from_str")
            .unwrap();
        assert_eq!(row.row_id(), "secp256k1/schnorr::Signature/from_str");
        assert_eq!(row.object, Object::Signature);
        assert_eq!(row.accepted_length(), Some((128, Unit::Characters)));
        assert!(row.verified_for("0.21.3"));
        assert!(
            !row.verified_for("0.27.0"),
            "another version is another source"
        );
        assert!(!row.verified_for("0.21"));
    }

    #[test]
    fn a_reexported_path_resolves_to_the_same_row() {
        let t = known_types();
        let short = t.match_path("secp256k1::XOnlyPublicKey::from_str").unwrap();
        let long = t
            .match_path("secp256k1::key::XOnlyPublicKey::from_str")
            .unwrap();
        assert_eq!(short.row_id(), long.row_id());
        assert_eq!(short.accepted_length(), Some((64, Unit::Characters)));
    }

    #[test]
    fn a_row_is_found_again_by_its_id() {
        let t = known_types();
        for row in &t.types {
            assert_eq!(t.by_row_id(&row.row_id()).unwrap().row_id(), row.row_id());
        }
        assert!(t.by_row_id("no/such/row").is_none());
    }

    #[test]
    fn a_slice_is_counted_in_bytes() {
        let row = known_types()
            .match_path("secp256k1::XOnlyPublicKey::from_slice")
            .unwrap();
        assert_eq!(row.accepted_length(), Some((32, Unit::Bytes)));
    }

    #[test]
    fn other_functions_and_other_crates_do_not_match() {
        let t = known_types();
        assert!(t
            .match_path("secp256k1::schnorr::Signature::to_string")
            .is_none());
        assert!(t
            .match_path("other::schnorr::Signature::from_str")
            .is_none());
        assert!(t.match_path("secp256k1::Message::from_slice").is_none());
        assert!(t.match_path("from_str").is_none());
    }

    #[test]
    fn no_row_claims_to_be_verified_without_a_source() {
        for row in &known_types().types {
            assert!(
                row.verified_versions.is_empty() || row.source.is_some(),
                "{}",
                row.row_id()
            );
        }
    }

    /// The package the second and third systems sign with. A key pair is
    /// parsed from the 64 bytes of its secret key.
    #[test]
    fn ed25519_compact_rows_read_at_two_versions() {
        let table = known_types();
        for (path, object, bytes) in [
            (
                "ed25519_compact::PublicKey::from_slice",
                Object::PublicKey,
                32,
            ),
            (
                "ed25519_compact::SecretKey::from_slice",
                Object::PrivateKey,
                64,
            ),
            (
                "ed25519_compact::KeyPair::from_slice",
                Object::PrivateKey,
                64,
            ),
            (
                "ed25519_compact::Signature::from_slice",
                Object::Signature,
                64,
            ),
        ] {
            let row = table.match_path(path).unwrap_or_else(|| panic!("{path}"));
            assert_eq!((row.object, row.bytes), (object, bytes), "{path}");
            assert!(row.verified_for("2.6.0") && row.verified_for("2.6.1"));
            assert!(!row.verified_for("2.5.0"));
        }
    }
}
