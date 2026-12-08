//! How many entries of a list of keys fit under a size limit.
//!
//! Tracing can show that a list holds keys before it can show which limit
//! bounds the list. Until it can, the arithmetic is done for each byte
//! limit found in the system and reported as a stop, not as a finding:
//! the figures are right if the limit applies, and nothing says it does.

use crate::{encoded_size, grouped, references, target_size, NewStop};
use qs_data::PqAlgorithm;
use qs_model::{BoundedBy, Constraint, Object, Operator, Site, StopReason, Unit};
use std::collections::BTreeMap;

/// What one entry of a list costs, and how many fit under a limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capacity {
    /// Size of one entry, overhead included.
    pub per_entry: u64,
    /// Entries that fit when the list is all there is under the limit.
    pub fits: u64,
}

/// `limit / (object + overhead)`, rounded down. `None` for an empty entry.
pub fn capacity(limit: u64, object: u64, overhead: u64) -> Option<Capacity> {
    let per_entry = object.checked_add(overhead)?;
    (per_entry > 0).then(|| Capacity {
        per_entry,
        fits: limit / per_entry,
    })
}

fn plural(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "public keys",
        Object::PrivateKey => "private keys",
        Object::Signature => "signatures",
        _ => "cryptographic objects",
    }
}

/// One stop per list of keys or signatures whose bound is not known,
/// with the capacity under each byte limit found in the system.
pub fn list_capacity_stops(
    sites: &[Site],
    constraints: &[Constraint],
    targets: &[&PqAlgorithm],
) -> Vec<NewStop> {
    let refs = references(sites, constraints);
    // Byte limits on containers: value -> the sites that carry it.
    let mut limits: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
    for constraint in constraints {
        let on_container = sites
            .iter()
            .any(|s| s.id == constraint.site && s.object == Object::Container);
        if on_container && constraint.operator == Operator::AtMost && constraint.unit == Unit::Bytes
        {
            let at = limits.entry(constraint.value).or_default();
            if !at.contains(&constraint.site.as_str()) {
                at.push(&constraint.site);
            }
        }
    }

    let mut stops = Vec::new();
    for site in sites {
        let (Some(collection), BoundedBy::Unknown) =
            (&site.multiplicity.collection, site.multiplicity.bounded_by)
        else {
            continue;
        };
        let Some(reference) = refs.iter().find(|r| r.object == site.object) else {
            continue;
        };
        let (Some(overhead), Some(today)) = (
            site.multiplicity.overhead_per_entry,
            encoded_size(reference.bytes, site.encoding),
        ) else {
            continue;
        };
        let after: Vec<(&str, u64)> = targets
            .iter()
            .filter_map(|t| {
                Some((
                    t.name.as_str(),
                    target_size(t, site.object, site.encoding)?.value,
                ))
            })
            .collect();
        if after.is_empty() {
            continue;
        }
        let mut note = format!(
            "List {collection} holds {} ({}). An entry is {} + {overhead} = {} today",
            plural(site.object),
            site.id,
            grouped(today.value as i64),
            grouped((today.value + overhead) as i64),
        );
        for (name, size) in &after {
            note.push_str(&format!(
                ", {} + {overhead} = {} with {name}",
                grouped(*size as i64),
                grouped((*size + overhead) as i64)
            ));
        }
        note.push_str(
            ". Which size limit bounds the list was not traced, so this is not a finding",
        );
        if limits.is_empty() {
            note.push_str(". No byte limit was found in the system to compare it with");
        } else {
            note.push_str(
                ". If one of the byte limits found does bound it, at most this many entries fit, with nothing else under the limit and one byte for each character",
            );
            for (limit, at) in &limits {
                let Some(now) = capacity(*limit, today.value, overhead) else {
                    continue;
                };
                note.push_str(&format!(
                    "; under {} bytes ({}): {} today",
                    grouped(*limit as i64),
                    at.join(", "),
                    grouped(now.fits as i64)
                ));
                for (name, size) in &after {
                    if let Some(then) = capacity(*limit, *size, overhead) {
                        note.push_str(&format!(", {} with {name}", grouped(then.fits as i64)));
                    }
                }
            }
        }
        stops.push(NewStop {
            reason: StopReason::NotAttempted,
            location: Some(site.location.clone()),
            note,
        });
    }
    stops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_under_a_limit_round_down() {
        // The pilot's figures for authors in a subscription request.
        assert_eq!(
            capacity(262_144, 2_624, 3),
            Some(Capacity {
                per_entry: 2_627,
                fits: 99
            })
        );
        assert_eq!(
            capacity(262_144, 64, 3),
            Some(Capacity {
                per_entry: 67,
                fits: 3_912
            })
        );
        assert_eq!(
            capacity(131_072, 2_624, 3),
            Some(Capacity {
                per_entry: 2_627,
                fits: 49
            })
        );
        assert_eq!(capacity(100, 2_624, 3).unwrap().fits, 0);
        assert_eq!(capacity(100, 0, 0), None);
    }
}
