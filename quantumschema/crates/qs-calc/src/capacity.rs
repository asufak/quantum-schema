//! How many entries of a list of keys fit under a size limit.
//!
//! Tracing can show that a list holds keys before it can show which limit
//! bounds the list. Until it can, the arithmetic is done for each byte
//! limit found in the system and reported as a stop, not as a finding:
//! the figures are right if the limit applies, and nothing says it does.

use crate::{encoded_size, grouped, references, target_size, NewStop, Reference};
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
    capacity_after(limit, 0, object, overhead)
}

/// As [`capacity`], with `base` taken off the limit first: what the
/// message holds besides the list. A base larger than the limit leaves
/// room for nothing.
pub fn capacity_after(limit: u64, base: u64, object: u64, overhead: u64) -> Option<Capacity> {
    let per_entry = object.checked_add(overhead)?;
    (per_entry > 0).then(|| Capacity {
        per_entry,
        fits: limit.saturating_sub(base) / per_entry,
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

/// What a list of keys or signatures costs: one entry, and the single
/// objects that every message holding the list holds too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListCost<'a> {
    pub site: &'a Site,
    pub collection: &'a str,
    /// Characters or bytes around the object in one entry.
    pub overhead: u64,
    /// Size of the object alone, today.
    pub object_today: u64,
    /// Target name and size of the object alone.
    pub object_after: Vec<(&'a str, u64)>,
    /// Sites of the single objects counted in the base.
    pub counted: Vec<&'a str>,
    pub base_today: u64,
    /// One per entry of `object_after`.
    pub base_after: Vec<u64>,
}

impl ListCost<'_> {
    /// The type that holds the list, as tracing named it.
    pub fn holder(&self) -> &str {
        self.site
            .enclosing
            .as_deref()
            .unwrap_or("value")
            .trim_start_matches("field of ")
    }

    pub fn fits_today(&self, limit: u64) -> Option<u64> {
        capacity_after(limit, self.base_today, self.object_today, self.overhead).map(|c| c.fits)
    }

    /// Entries that fit with the target at `index` of `object_after`.
    pub fn fits_after(&self, limit: u64, index: usize) -> Option<u64> {
        let (_, size) = self.object_after.get(index)?;
        capacity_after(limit, *self.base_after.get(index)?, *size, self.overhead).map(|c| c.fits)
    }

    /// The entry and the base, written out.
    pub fn text(&self) -> String {
        let overhead = self.overhead;
        let mut text = format!(
            "List {} holds {} ({}). An entry is {} + {overhead} = {} today",
            self.collection,
            plural(self.site.object),
            self.site.id,
            grouped(self.object_today as i64),
            grouped((self.object_today + overhead) as i64),
        );
        for (name, size) in &self.object_after {
            text.push_str(&format!(
                ", {} + {overhead} = {} with {name}",
                grouped(*size as i64),
                grouped((*size + overhead) as i64)
            ));
        }
        if !self.counted.is_empty() {
            text.push_str(&format!(
                ". The same {} holds {}, taken off the limit first: {} today",
                self.holder(),
                self.counted.join(" and "),
                grouped(self.base_today as i64)
            ));
            for ((name, _), base) in self.object_after.iter().zip(&self.base_after) {
                text.push_str(&format!(", {} with {name}", grouped(*base as i64)));
            }
        }
        text
    }
}

/// The cost of the list at `site`, if it is a list of objects whose size
/// today is known from the system's parse sites and whose entry overhead
/// is known.
pub fn list_cost<'a>(
    site: &'a Site,
    sites: &'a [Site],
    refs: &[Reference],
    targets: &[&'a PqAlgorithm],
) -> Option<ListCost<'a>> {
    let collection = site.multiplicity.collection.as_deref()?;
    let overhead = site.multiplicity.overhead_per_entry?;
    let reference = refs.iter().find(|r| r.object == site.object)?;
    let object_today = encoded_size(reference.bytes, site.encoding)?.value;
    // Targets that have this object at all, in the order given.
    let usable: Vec<&PqAlgorithm> = targets
        .iter()
        .copied()
        .filter(|t| target_size(t, site.object, site.encoding).is_some())
        .collect();
    if usable.is_empty() {
        return None;
    }
    let object_after = usable
        .iter()
        .filter_map(|t| {
            Some((
                t.name.as_str(),
                target_size(t, site.object, site.encoding)?.value,
            ))
        })
        .collect();
    let mut cost = ListCost {
        site,
        collection,
        overhead,
        object_today,
        object_after,
        counted: Vec::new(),
        base_today: 0,
        base_after: vec![0; usable.len()],
    };
    // Single objects that tracing tied to the same type.
    for sibling in sites {
        let same_holder = sibling.id != site.id
            && site.enclosing.is_some()
            && sibling.enclosing == site.enclosing
            && sibling.multiplicity.collection.is_none();
        if !same_holder {
            continue;
        }
        let Some(reference) = refs.iter().find(|r| r.object == sibling.object) else {
            continue;
        };
        let sizes: Option<Vec<u64>> = usable
            .iter()
            .map(|t| Some(target_size(t, sibling.object, sibling.encoding)?.value))
            .collect();
        let (Some(now), Some(sizes)) = (encoded_size(reference.bytes, sibling.encoding), sizes)
        else {
            continue;
        };
        cost.base_today += now.value;
        for (total, size) in cost.base_after.iter_mut().zip(sizes) {
            *total += size;
        }
        cost.counted.push(&sibling.id);
    }
    Some(cost)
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
        if site.multiplicity.bounded_by != BoundedBy::Unknown {
            continue;
        }
        let Some(cost) = list_cost(site, sites, &refs, targets) else {
            continue;
        };
        let mut note = cost.text();
        note.push_str(
            ". Which size limit bounds the list was not traced, so this is not a finding",
        );
        if limits.is_empty() {
            note.push_str(". No byte limit was found in the system to compare it with");
        } else {
            note.push_str(if cost.counted.is_empty() {
                ". If one of the byte limits found does bound it, at most this many entries fit, with nothing else under the limit and one byte for each character"
            } else {
                ". If one of the byte limits found does bound it, at most this many entries fit, with nothing else counted and one byte for each character"
            });
            for (limit, at) in &limits {
                let Some(now) = cost.fits_today(*limit) else {
                    continue;
                };
                note.push_str(&format!(
                    "; under {} bytes ({}): {} today",
                    grouped(*limit as i64),
                    at.join(", "),
                    grouped(now as i64)
                ));
                for (index, (name, _)) in cost.object_after.iter().enumerate() {
                    if let Some(then) = cost.fits_after(*limit, index) {
                        note.push_str(&format!(", {} with {name}", grouped(then as i64)));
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

    #[test]
    fn what_else_the_message_holds_comes_off_the_limit_first() {
        // The pilot's figures for p tags: every event carries its own
        // key and signature, 2,624 + 4,840 characters with ML-DSA-44.
        assert_eq!(capacity_after(262_144, 7_464, 2_624, 9).unwrap().fits, 96);
        assert_eq!(capacity_after(131_072, 7_464, 2_624, 9).unwrap().fits, 46);
        assert_eq!(capacity_after(262_144, 192, 64, 9).unwrap().fits, 3_588);
        assert_eq!(capacity_after(100, 7_464, 2_624, 9).unwrap().fits, 0);
    }
}
