//! Tracing: which size limit bounds which list.
//!
//! A limit is defined in one place and enforced in another. The engine
//! ties the two when it can read every step in the source:
//!
//! 1. a function compares the length of a text with a value
//!    (`msg.len() > max_size`);
//! 2. the same function parses that text into one of the system's types
//!    (`serde_json::from_str(msg)` declared as `NostrMessage`);
//! 3. the value comes, through direct calls, from something named like a
//!    limit the engine found (`settings.limits.max_event_bytes`);
//! 4. the type holds, through enum variants and struct fields, the type
//!    whose field is a traced list.
//!
//! The limit's constraints are then copied onto the list's site, each
//! with the chain written out, and the list is marked as bounded in bytes.
//!
//! What is taken on trust, and said in every chain: that the comparison
//! leads to the message being refused, and that the limit passed is the
//! one defined under that name. Enum variants matched around the check
//! narrow the types the limit applies to; that the matched value is the
//! parsed one is not checked.

use crate::fields::{callee_of, system_functions};
use crate::{setting_key, Inventory, Sources};
use qs_model::{BoundedBy, Object, Operator, Unit};
use qs_rust::{Origin, TypeGraph};
use std::collections::BTreeSet;

/// A length check on a text of known type, with where its limit comes
/// from as far as it has been followed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Check {
    limit: Origin,
    type_name: String,
    /// Variants of `type_name` matched around the check.
    variants: Vec<String>,
    operator: String,
    checked_at: (String, u32),
    parsed_at: (String, u32),
    /// Calls the limit was passed through, innermost first.
    via: Vec<(String, u32)>,
}

/// Ties limits to lists. Returns how many constraints were added.
pub fn link_limits_to_lists(sources: &Sources, inventory: &mut Inventory) -> u64 {
    let functions = system_functions(sources);
    let mut graph = TypeGraph::default();
    for (path, file) in &sources.files {
        for definition in file.parsed.structs() {
            if !sources.is_test_code(path, definition.line) {
                graph.add_struct(&definition);
            }
        }
        for definition in file.parsed.enums() {
            if !sources.is_test_code(path, definition.line) {
                graph.add_enum(&definition);
            }
        }
    }

    // Checks as each function states them.
    let mut checks: Vec<Vec<Check>> = vec![Vec::new(); functions.len()];
    for (index, (path, function)) in functions.iter().enumerate() {
        for length in &function.length_checks {
            for parsed in function
                .parsed_as
                .iter()
                .filter(|p| p.subject == length.subject)
            {
                let prefix = format!("{}::", parsed.type_name);
                checks[index].push(Check {
                    limit: length.limit.clone(),
                    type_name: parsed.type_name.clone(),
                    variants: length
                        .within
                        .iter()
                        .filter_map(|w| w.strip_prefix(&prefix).map(str::to_string))
                        .collect(),
                    operator: length.operator.clone(),
                    checked_at: (path.to_string(), length.line),
                    parsed_at: (path.to_string(), parsed.line),
                    via: Vec::new(),
                });
            }
        }
    }
    // A limit that is a parameter comes from the callers.
    for _ in 0..4 {
        let mut added = false;
        for caller in 0..functions.len() {
            for call in &functions[caller].1.calls {
                let Ok(Some(callee)) = callee_of(&functions, caller, &call.callee, call.on_self)
                else {
                    continue;
                };
                if callee == caller {
                    continue;
                }
                let lifted: Vec<Check> = checks[callee]
                    .iter()
                    .filter_map(|check| {
                        let Origin::Param(index) = check.limit else {
                            return None;
                        };
                        let limit = call.arguments.get(index)?.clone()?;
                        let mut via = check.via.clone();
                        via.push((functions[caller].0.to_string(), call.line));
                        Some(Check {
                            limit,
                            via,
                            ..check.clone()
                        })
                    })
                    .collect();
                for check in lifted {
                    if !checks[caller].contains(&check) {
                        checks[caller].push(check);
                        added = true;
                    }
                }
            }
        }
        if !added {
            break;
        }
    }

    let mut added = 0;
    let mut done: BTreeSet<(String, String, u64, String)> = BTreeSet::new();
    for check in checks.iter().flatten() {
        let name = match &check.limit {
            Origin::Named(name) | Origin::Field { name, .. } => name,
            Origin::Param(_) => continue,
        };
        // Limit sites defined under that name.
        let limits: Vec<String> = inventory
            .sites
            .iter()
            .filter(|s| {
                s.object == Object::Container
                    && s.subject
                        .as_deref()
                        .is_some_and(|n| setting_key(n) == setting_key(name))
            })
            .map(|s| s.id.clone())
            .collect();
        if limits.is_empty() {
            continue;
        }
        // Lists inside the checked type.
        for list_index in 0..inventory.sites.len() {
            let list = &inventory.sites[list_index];
            let (Some(_), Some(holder)) = (
                &list.multiplicity.collection,
                list.enclosing
                    .as_deref()
                    .and_then(|e| e.strip_prefix("field of ")),
            ) else {
                continue;
            };
            if list.object == Object::Container {
                continue;
            }
            let path = if check.variants.is_empty() {
                graph.path(&check.type_name, None, holder)
            } else {
                check
                    .variants
                    .iter()
                    .find_map(|v| graph.path(&check.type_name, Some(v), holder))
            };
            let Some(path) = path else {
                continue;
            };
            let list_id = list.id.clone();
            let mut route = String::new();
            for (file, line) in &check.via {
                route.push_str(&format!(" It is passed on at {file}:{line}."));
            }
            let inside = if check.variants.is_empty() {
                String::new()
            } else {
                format!(
                    ", inside a match on {}",
                    check
                        .variants
                        .iter()
                        .map(|v| format!("{}::{v}", check.type_name))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let through = if path.is_empty() {
                format!("{holder} is that type")
            } else {
                format!(
                    "{} holds {holder} through {}",
                    check.type_name,
                    path.join(", then ")
                )
            };
            let originals: Vec<qs_model::Constraint> = inventory
                .constraints
                .iter()
                .filter(|c| {
                    limits.contains(&c.site)
                        && c.operator == Operator::AtMost
                        && c.unit == Unit::Bytes
                })
                .cloned()
                .collect();
            let mut tied = false;
            for original in originals {
                let place = original
                    .location
                    .as_ref()
                    .map_or(String::new(), |l| l.display());
                if !done.insert((
                    list_id.clone(),
                    place.clone(),
                    original.value,
                    check.checked_at.0.clone(),
                )) {
                    continue;
                }
                let basis = format!(
                    "Limit {name} ({}, defined at {place}).{route} The length of a text is compared with it at {}:{} (length {} limit){inside}. The same text is parsed into {} at {}:{}; {through}. Taken on trust: that the comparison refuses the message, and that the value passed is the limit defined under that name.",
                    original.site,
                    check.checked_at.0,
                    check.checked_at.1,
                    check.operator,
                    check.type_name,
                    check.parsed_at.0,
                    check.parsed_at.1,
                );
                inventory.add_constraint(qs_model::Constraint {
                    id: String::new(),
                    site: list_id.clone(),
                    basis: Some(basis),
                    ..original
                });
                added += 1;
                tied = true;
            }
            if tied {
                inventory.sites[list_index].multiplicity.bounded_by = BoundedBy::Bytes;
            }
        }
    }
    added
}
