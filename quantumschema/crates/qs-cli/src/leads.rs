//! Detector: length checks equal to a classical size.
//!
//! `x.len() == 64` may be a check on a hex-encoded 32-byte key, on a raw
//! 64-byte signature, or on something that has nothing to do with
//! cryptography. The engine does not know which, so it reports a lead for
//! a person to follow, and never a finding.

use crate::{Inventory, Sources};
use qs_data::classical_sizes;
use qs_model::{Encoding, Lead, Unit};

/// Records a lead for every length comparison whose number is a classical
/// size in raw, hex or Base64 form. Returns how many were recorded.
pub fn detect_length_leads(sources: &Sources, inventory: &mut Inventory) -> u64 {
    let mut count = 0;
    for (path, file) in &sources.files {
        for check in file.parsed.length_checks() {
            let Ok(value) = u64::try_from(check.value) else {
                continue;
            };
            let readings = classical_sizes().leads_for(value, Unit::Characters);
            let Some(location) = sources.locate(path, check.line, check.line) else {
                continue;
            };
            if readings.is_empty() || sources.is_test_code(path, check.line) {
                continue;
            }
            let mut described: Vec<String> = readings
                .iter()
                .map(|r| {
                    let form = match r.encoding {
                        Encoding::Hex => "hex of",
                        Encoding::Base64 => "Base64 of",
                        _ => "raw",
                    };
                    format!("{form} {} bytes ({})", r.bytes, r.may_be)
                })
                .collect();
            described.dedup();
            count += 1;
            inventory.add_lead(Lead {
                id: String::new(),
                location,
                value,
                // `.len()` counts bytes; for ASCII text that is also characters.
                unit: Unit::Bytes,
                note: format!(
                    "{}.len() {} {value}. Not tied to a key or signature by the engine. If it is one, {value} could be: {}",
                    check.subject,
                    check.operator,
                    described.join("; ")
                ),
            });
        }
    }
    count
}
