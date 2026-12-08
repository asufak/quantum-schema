//! Classical object sizes as search leads (PQ-Trace Annex B).

use crate::encoded_len;
use qs_model::{Encoding, Unit};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassicalSize {
    pub bytes: u64,
    /// Upper end, for sizes that vary (a DER signature).
    #[serde(default)]
    pub bytes_to: Option<u64>,
    pub may_be: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassicalTable {
    pub version: String,
    #[serde(rename = "size")]
    pub sizes: Vec<ClassicalSize>,
}

/// A way a literal number could be a classical size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadMatch {
    pub bytes: u64,
    pub encoding: Encoding,
    pub may_be: String,
}

impl ClassicalTable {
    /// Every row a literal `value` could be, read as raw bytes, hex
    /// characters or Base64 characters.
    ///
    /// In systems that carry keys as text the check in code is usually on
    /// the character length, so all three readings are tried when the unit
    /// is characters, and only raw when it is bytes.
    pub fn leads_for(&self, value: u64, unit: Unit) -> Vec<LeadMatch> {
        let encodings: &[Encoding] = match unit {
            Unit::Bytes => &[Encoding::Raw],
            Unit::Characters => &[Encoding::Raw, Encoding::Hex, Encoding::Base64],
            Unit::Bits | Unit::Items => &[],
        };
        let mut out = Vec::new();
        for row in &self.sizes {
            for bytes in row.bytes..=row.bytes_to.unwrap_or(row.bytes) {
                for &encoding in encodings {
                    if encoded_len(bytes, encoding) == Some(value) {
                        out.push(LeadMatch {
                            bytes,
                            encoding,
                            may_be: row.may_be.clone(),
                        });
                    }
                }
            }
        }
        out
    }
}

pub fn classical_sizes() -> &'static ClassicalTable {
    static TABLE: OnceLock<ClassicalTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/classical_sizes.toml"))
            .expect("classical_sizes.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixty_four_characters_has_two_readings() {
        // The pilot's false lead: `len() == 64` on a string.
        let leads = classical_sizes().leads_for(64, Unit::Characters);
        assert!(leads
            .iter()
            .any(|l| l.bytes == 32 && l.encoding == Encoding::Hex));
        assert!(leads
            .iter()
            .any(|l| l.bytes == 64 && l.encoding == Encoding::Raw));
    }

    #[test]
    fn bytes_are_read_as_raw_only() {
        let leads = classical_sizes().leads_for(64, Unit::Bytes);
        assert!(leads.iter().all(|l| l.encoding == Encoding::Raw));
        assert_eq!(leads.len(), 1);
    }

    #[test]
    fn ranges_are_covered() {
        assert!(!classical_sizes().leads_for(71, Unit::Bytes).is_empty());
    }

    #[test]
    fn unrelated_numbers_give_no_lead() {
        assert!(classical_sizes().leads_for(1000, Unit::Bytes).is_empty());
    }
}
