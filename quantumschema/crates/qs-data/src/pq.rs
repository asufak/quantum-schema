//! Post-quantum object sizes (pqtrace Annex C).

use qs_model::Object;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlgorithmKind {
    Kem,
    Signature,
    HybridKem,
}

/// One row of the table.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PqAlgorithm {
    pub name: String,
    pub kind: AlgorithmKind,
    pub standard: String,
    pub public_key: u64,
    #[serde(default)]
    pub private_key: Option<u64>,
    /// The short form a private key may be kept in instead.
    #[serde(default)]
    pub private_key_seed: Option<u64>,
    #[serde(default)]
    pub signature: Option<u64>,
    #[serde(default)]
    pub ciphertext: Option<u64>,
    /// Whether a person has checked this row against the standard.
    pub verified: bool,
    /// Where it was checked, once verified.
    #[serde(default)]
    pub source: Option<String>,
}

impl PqAlgorithm {
    /// Size in bytes of one kind of object, if the algorithm has it.
    pub fn size_of(&self, object: Object) -> Option<u64> {
        match object {
            Object::PublicKey => Some(self.public_key),
            Object::PrivateKey => self.private_key,
            Object::Signature => self.signature,
            Object::Ciphertext => self.ciphertext,
            // For a key exchange the client sends the public key and the
            // server answers with the ciphertext; the larger is the one that
            // matters for a single-message limit.
            Object::KeyShare => Some(self.public_key.max(self.ciphertext.unwrap_or(0))),
            Object::SharedSecret | Object::Certificate | Object::Container => None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PqTable {
    pub version: String,
    #[serde(rename = "algorithm")]
    pub algorithms: Vec<PqAlgorithm>,
}

/// Lower-cases and drops separators, so that `ml-dsa-44`, `ML_DSA_44` and
/// `mldsa44` all name the same row.
fn normalise(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

impl PqTable {
    pub fn find(&self, name: &str) -> Option<&PqAlgorithm> {
        let wanted = normalise(name);
        self.algorithms
            .iter()
            .find(|a| normalise(&a.name) == wanted)
    }

    pub fn names(&self) -> Vec<&str> {
        self.algorithms.iter().map(|a| a.name.as_str()).collect()
    }
}

/// The table compiled into the binary.
pub fn pq_sizes() -> &'static PqTable {
    static TABLE: OnceLock<PqTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/pq_sizes.toml")).expect("pq_sizes.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_loads_and_names_are_unique() {
        let t = pq_sizes();
        let mut names: Vec<String> = t.algorithms.iter().map(|a| normalise(&a.name)).collect();
        let before = names.len();
        names.sort();
        names.dedup();
        assert_eq!(before, names.len());
        assert!(before >= 13);
    }

    #[test]
    fn lookup_ignores_case_and_separators() {
        let t = pq_sizes();
        for name in ["ML-DSA-44", "ml-dsa-44", "ML_DSA_44", "mldsa44"] {
            assert_eq!(t.find(name).unwrap().public_key, 1312, "{name}");
        }
        assert!(t.find("ML-DSA-45").is_none());
    }

    #[test]
    fn signature_schemes_have_signatures_and_kems_have_ciphertexts() {
        for a in &pq_sizes().algorithms {
            match a.kind {
                AlgorithmKind::Signature => assert!(a.signature.is_some(), "{}", a.name),
                AlgorithmKind::Kem | AlgorithmKind::HybridKem => {
                    assert!(a.ciphertext.is_some(), "{}", a.name)
                }
            }
        }
    }

    #[test]
    fn no_row_claims_to_be_verified_without_a_source() {
        for a in &pq_sizes().algorithms {
            assert!(
                !a.verified || a.source.is_some(),
                "{} is verified with no source",
                a.name
            );
        }
    }

    #[test]
    fn size_of_objects() {
        let a = pq_sizes().find("ML-DSA-44").unwrap();
        assert_eq!(a.size_of(Object::Signature), Some(2420));
        assert_eq!(a.size_of(Object::Ciphertext), None);
        let h = pq_sizes().find("X25519MLKEM768").unwrap();
        assert_eq!(h.size_of(Object::KeyShare), Some(1216));
    }

    #[test]
    fn only_the_lattice_schemes_have_a_seed_and_it_is_the_shorter_form() {
        for a in &pq_sizes().algorithms {
            let expected = match a.name.get(..6) {
                Some("ML-DSA") => Some(32),
                Some("ML-KEM") => Some(64),
                _ => None,
            };
            assert_eq!(a.private_key_seed, expected, "{}", a.name);
            assert!(a.private_key_seed < a.private_key || expected.is_none());
        }
    }
}
