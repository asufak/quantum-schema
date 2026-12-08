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
//! A limit may instead be handed to a library, which does the checking:
//! `WebSocketConfig { max_message_size: … }`. The library-limits table
//! says what such a setting bounds. The engine ties it to a list when a
//! text taken from the library's message (`Message::Text(m)`) is parsed
//! into a type that holds the list. That the configuration built in one
//! place is the one used for the connection the text arrives on is taken
//! on trust.
//!
//! What is taken on trust, and said in every chain: that the comparison
//! leads to the message being refused, and that the limit passed is the
//! one defined under that name. Enum variants matched around the check
//! narrow the types the limit applies to; that the matched value is the
//! parsed one is not checked.

use crate::fields::{callee_of, system_functions};
use crate::{setting_key, Inventory, Sources};
use qs_data::library_limits;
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

/// A text parsed into one of the system's types, with where the text
/// comes from as far as it has been followed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Parsed {
    subject: Origin,
    type_name: String,
    parsed_at: (String, u32),
    via: Vec<(String, u32)>,
}

/// One limit to tie: the name it is defined under, the type it bounds,
/// and how to word the chain.
struct Tie<'a> {
    name: &'a str,
    type_name: &'a str,
    variants: &'a [String],
    /// Row of the library-limits table the tie rests on, and whether it
    /// was read for the locked version.
    row: Option<(&'a str, bool)>,
    /// Told apart from other ties of the same limit to the same list.
    key: String,
    /// Given the limit's site, the place it is defined, and how the type
    /// holds the list.
    describe: &'a dyn Fn(&str, &str, &str) -> String,
}

/// Copies the byte limits defined under a name onto every list inside a
/// type. Returns how many constraints were added.
fn tie(
    inventory: &mut Inventory,
    graph: &TypeGraph,
    done: &mut BTreeSet<(String, String, u64, String)>,
    tie: &Tie,
) -> u64 {
    let limits: Vec<String> = inventory
        .sites
        .iter()
        .filter(|s| {
            s.object == Object::Container
                && s.subject
                    .as_deref()
                    .is_some_and(|n| setting_key(n) == setting_key(tie.name))
        })
        .map(|s| s.id.clone())
        .collect();
    if limits.is_empty() {
        return 0;
    }
    let mut added = 0;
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
        let path = if tie.variants.is_empty() {
            graph.path(tie.type_name, None, holder)
        } else {
            tie.variants
                .iter()
                .find_map(|v| graph.path(tie.type_name, Some(v), holder))
        };
        let Some(path) = path else {
            continue;
        };
        let through = if path.is_empty() {
            format!("{holder} is that type")
        } else {
            format!(
                "{} holds {holder} through {}",
                tie.type_name,
                path.join(", then ")
            )
        };
        let list_id = list.id.clone();
        let originals: Vec<qs_model::Constraint> = inventory
            .constraints
            .iter()
            .filter(|c| {
                limits.contains(&c.site)
                    && c.basis.is_none()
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
                tie.key.clone(),
            )) {
                continue;
            }
            let basis = (tie.describe)(&original.site, &place, &through);
            let (table_row, table_row_verified) = match tie.row {
                Some((id, verified)) => (Some(id.to_string()), Some(verified)),
                None => (original.table_row.clone(), original.table_row_verified),
            };
            inventory.add_constraint(qs_model::Constraint {
                id: String::new(),
                site: list_id.clone(),
                basis: Some(basis),
                table_row,
                table_row_verified,
                ..original
            });
            added += 1;
            tied = true;
        }
        if tied {
            inventory.sites[list_index].multiplicity.bounded_by = BoundedBy::Bytes;
        }
    }
    added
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

    // Limits the system checks itself.
    for check in checks.iter().flatten() {
        let name = match &check.limit {
            Origin::Named(name) | Origin::Field { name, .. } => name,
            _ => continue,
        };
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
        let describe = |site: &str, place: &str, through: &str| {
            format!(
                "Limit {name} ({site}, defined at {place}).{route} The length of a text is compared with it at {}:{} (length {} limit){inside}. The same text is parsed into {} at {}:{}; {through}. Taken on trust: that the comparison refuses the message, and that the value passed is the limit defined under that name.",
                check.checked_at.0,
                check.checked_at.1,
                check.operator,
                check.type_name,
                check.parsed_at.0,
                check.parsed_at.1,
            )
        };
        added += tie(
            inventory,
            &graph,
            &mut done,
            &Tie {
                name,
                type_name: &check.type_name,
                variants: &check.variants,
                row: None,
                key: format!("check {}:{}", check.checked_at.0, check.checked_at.1),
                describe: &describe,
            },
        );
    }

    // Limits handed to a library that does the checking.
    let mut parsed: Vec<Vec<Parsed>> = functions
        .iter()
        .map(|(path, function)| {
            function
                .parsed_as
                .iter()
                .map(|p| Parsed {
                    subject: p.subject.clone(),
                    type_name: p.type_name.clone(),
                    parsed_at: (path.to_string(), p.line),
                    via: Vec::new(),
                })
                .collect()
        })
        .collect();
    for _ in 0..4 {
        let mut grew = false;
        for caller in 0..functions.len() {
            for call in &functions[caller].1.calls {
                let Ok(Some(callee)) = callee_of(&functions, caller, &call.callee, call.on_self)
                else {
                    continue;
                };
                if callee == caller {
                    continue;
                }
                let lifted: Vec<Parsed> = parsed[callee]
                    .iter()
                    .filter_map(|p| {
                        let Origin::Param(index) = p.subject else {
                            return None;
                        };
                        let subject = call.arguments.get(index)?.clone()?;
                        let mut via = p.via.clone();
                        via.push((functions[caller].0.to_string(), call.line));
                        Some(Parsed {
                            subject,
                            via,
                            ..p.clone()
                        })
                    })
                    .collect();
                for p in lifted {
                    if !parsed[caller].contains(&p) {
                        parsed[caller].push(p);
                        grew = true;
                    }
                }
            }
        }
        if !grew {
            break;
        }
    }
    for (path, function) in &functions {
        for configured in &function.configured {
            let Some(row) = library_limits().for_field(&configured.struct_name, &configured.field)
            else {
                continue;
            };
            let name = match &configured.value {
                Origin::Named(name) | Origin::Field { name, .. } => name,
                _ => continue,
            };
            // The row applies only if the system locks that crate.
            let Some(version) = inventory
                .locked
                .iter()
                .find(|(package, _)| package.replace('-', "_") == row.krate)
                .map(|(_, version)| version.clone())
            else {
                continue;
            };
            let verified = row.verified_for(&version);
            for p in parsed.iter().flatten() {
                let Origin::Variant(variant) = &p.subject else {
                    continue;
                };
                if !row.bounds.contains(variant) {
                    continue;
                }
                let taken = p
                    .via
                    .last()
                    .map_or(String::new(), |(file, line)| format!(" ({file}:{line})"));
                let describe = |site: &str, place: &str, through: &str| {
                    format!(
                        "Limit {name} ({site}, defined at {place}) is given to {}.{} at {path}:{}. In {} {version} that setting bounds {} (row {}, {}). A text taken from {variant}{taken} is parsed into {} at {}:{}; {through}. Taken on trust: that the configuration built there is the one used for the connection the text arrives on, and that the value passed is the limit defined under that name.",
                        row.struct_name,
                        row.field,
                        configured.line,
                        row.krate,
                        row.what,
                        row.id,
                        if verified {
                            "read in the source of this version"
                        } else {
                            "not read for this version"
                        },
                        p.type_name,
                        p.parsed_at.0,
                        p.parsed_at.1,
                    )
                };
                added += tie(
                    inventory,
                    &graph,
                    &mut done,
                    &Tie {
                        name,
                        type_name: &p.type_name,
                        variants: &[],
                        row: Some((&row.id, verified)),
                        key: format!("library {path}:{}", configured.line),
                        describe: &describe,
                    },
                );
            }
        }
    }
    added
}
