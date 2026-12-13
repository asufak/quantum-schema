//! Detector: what a protocol says a message holds.
//!
//! Tracing ties a field to a key only where the code parses or compares
//! it. A relay forwards an event's tags untouched, so nothing in its code
//! shows that a `p` tag carries a public key. The protocol table supplies
//! that rule. A struct is taken to be the protocol's message when it has
//! all the fields the table names; that is recognition by name, and every
//! site made here says so.

use crate::fields::{column_of, system_functions};
use crate::{Inventory, PlacedValue, Sources};
use qs_data::protocols;
use qs_model::{Action, BoundedBy, Encoding, Evidence, Multiplicity, Site};
use qs_rust::{Origin, UseKind};
use std::collections::{BTreeMap, BTreeSet};

/// Records a list site for each entry of each protocol message found among
/// the system's structs. Returns how many.
pub fn detect_protocol_sites(sources: &Sources, inventory: &mut Inventory) -> u64 {
    let mut count = 0;
    for (path, file) in &sources.files {
        for definition in file.parsed.structs() {
            if sources.is_test_code(path, definition.line) {
                continue;
            }
            for protocol in &protocols().protocols {
                if !protocol.recognises(definition.fields.iter().map(|f| f.name.as_str())) {
                    continue;
                }
                for entry in &protocol.entries {
                    let Some(field) = definition.field(&entry.list_field) else {
                        continue;
                    };
                    // The row describes entries of a list.
                    if field.list_depth == 0 {
                        continue;
                    }
                    let Some(location) = sources.locate(path, field.line, field.line) else {
                        continue;
                    };
                    // The use that tracing tied this type's own object of
                    // the same kind to, if it did.
                    let enclosing = format!("field of {}", definition.name);
                    let use_id = inventory
                        .sites
                        .iter()
                        .find(|s| {
                            s.object == entry.object
                                && s.enclosing.as_deref() == Some(enclosing.as_str())
                        })
                        .and_then(|s| s.use_id.clone());
                    let checked = |verified: bool| {
                        if verified {
                            "read in its source"
                        } else {
                            "not verified"
                        }
                    };
                    count += 1;
                    inventory.add_site(Site {
                        id: String::new(),
                        use_id,
                        basis: Some(format!(
                            "Protocol table: {} has the fields of a {} ({}), so it is taken to be one (row {}, {}). In that protocol a {} carries {} (row {}, {}). The code itself does not say so. An entry is counted in its shortest form, {}…{}",
                            definition.name,
                            protocol.name,
                            protocol.recognised_by_fields.join(", "),
                            protocol.id,
                            checked(protocol.verified),
                            entry.what,
                            match entry.object {
                                qs_model::Object::PublicKey => "a public key",
                                qs_model::Object::Signature => "a signature",
                                _ => "a cryptographic object",
                            },
                            entry.id,
                            checked(entry.verified),
                            entry.before,
                            entry.after
                        )),
                        object: entry.object,
                        subject: None,
                        location,
                        action: Action::Transport,
                        encoding: entry.encoding,
                        multiplicity: Multiplicity {
                            per_item: 1,
                            collection: Some(format!("{} ({}s)", field.name, entry.what)),
                            overhead_per_entry: Some(entry.overhead()),
                            bounded_by: BoundedBy::Unknown,
                        },
                        enclosing: Some(enclosing),
                        today: None,
                        route: None,
                        evidence: Evidence::located(),
                    });
                }
            }
        }
    }
    count
}

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ValueSummary {
    /// Sites recorded where a value the protocol table describes is used.
    pub used: u64,
    /// Uses passed over because the value, as the table describes it,
    /// cannot go through what the code does to it on the way.
    pub cannot_reach: u64,
    /// Of the sites, the query parameters whose column was worked out.
    pub placed: Vec<PlacedValue>,
}

/// Follows what the protocol table says stands at a position of an entry
/// (the value of a tag) to where the code binds it to a query, logs it or
/// formats it. One site for each kind of value the table has a row for.
///
/// The code does not look at which tag it is handling, and the engine
/// does not evaluate the conditions around a use. Every site says so.
pub fn detect_protocol_value_uses(sources: &Sources, inventory: &mut Inventory) -> ValueSummary {
    let mut summary = ValueSummary::default();
    // Which protocol each of the system's structs is taken to be.
    let mut recognised = BTreeMap::new();
    for (path, file) in &sources.files {
        for definition in file.parsed.structs() {
            if sources.is_test_code(path, definition.line) {
                continue;
            }
            for protocol in &protocols().protocols {
                if protocol.recognises(definition.fields.iter().map(|f| f.name.as_str())) {
                    recognised.insert(definition.name.clone(), protocol);
                }
            }
        }
    }
    if recognised.is_empty() {
        return summary;
    }
    let mut seen = BTreeSet::new();
    for (path, function) in system_functions(sources) {
        for used in &function.used {
            let Origin::Part {
                owner,
                name,
                position,
            } = &used.origin
            else {
                continue;
            };
            let Some(protocol) = recognised.get(owner) else {
                continue;
            };
            for value in protocol
                .values
                .iter()
                .filter(|v| &v.list_field == name && v.position == *position)
            {
                if !seen.insert((path.to_string(), used.line, used.kind, value.id.clone())) {
                    continue;
                }
                // Decoding hex gives the raw object, and only a value that
                // is the object alone can be decoded.
                let decoded = used.through.iter().any(|t| t == "hex::decode");
                if decoded && !(value.is_whole() && value.encoding == Encoding::Hex) {
                    summary.cannot_reach += 1;
                    continue;
                }
                let Some(location) = sources.locate(path, used.line, used.line) else {
                    continue;
                };
                let (action, what) = match used.kind {
                    UseKind::QueryParameter => (Action::Transport, "parameter of a database query"),
                    UseKind::Logged => (Action::Log, "log line"),
                    UseKind::Formatted => (Action::Embed, "formatted text"),
                };
                let through = if used.through.is_empty() {
                    String::new()
                } else {
                    format!(", after {}", used.through.join(", then "))
                };
                let form = if value.is_whole() {
                    "the object and nothing else".to_string()
                } else {
                    format!(
                        "the object inside a longer text, at its shortest {}…{}{}",
                        value.before,
                        value.after,
                        value
                            .longer
                            .as_ref()
                            .map_or(String::new(), |l| format!(". {l}"))
                    )
                };
                let (column_note, placed) = column_of(used, path);
                let enclosing = format!("field of {owner}");
                let use_id = inventory
                    .sites
                    .iter()
                    .find(|s| {
                        s.object == value.object
                            && s.enclosing.as_deref() == Some(enclosing.as_str())
                    })
                    .and_then(|s| s.use_id.clone());
                summary.used += 1;
                let site = inventory.add_site(Site {
                    id: String::new(),
                    use_id,
                    basis: Some(format!(
                        "Protocol table: {owner} has the fields of a {} (row {}). Position {position} of an entry of {name} may be the {}: {form} (row {}, {}). It is used here{through}.{column_note} The code does not look at which kind of entry it has, and conditions around this line were not evaluated: whether this kind of value reaches it was not checked",
                        protocol.name,
                        protocol.id,
                        value.what,
                        value.id,
                        if value.verified { "read in its source" } else { "not verified" },
                    )),
                    object: value.object,
                    subject: Some(format!("{owner}.{name}, position {position} of an entry: {}", value.what)),
                    location,
                    action,
                    encoding: if decoded { Encoding::Raw } else { value.encoding },
                    multiplicity: Multiplicity {
                        overhead_per_entry: (value.extra() > 0).then(|| value.extra()),
                        ..Multiplicity::single()
                    },
                    enclosing: Some(what.to_string()),
                    today: None,
                    route: None,
                    evidence: Evidence::located(),
                });
                if let Some((table, column, written)) = placed {
                    summary.placed.push(PlacedValue {
                        site,
                        path: path.to_string(),
                        line: used.line,
                        table,
                        column,
                        written,
                    });
                }
            }
        }
    }
    summary
}

/// What the protocol table says a key or signature is today, for each
/// protocol the inventory has a site from. Handed to the arithmetic,
/// which uses it only where no library parse in the system shows a size.
pub fn protocol_references(sites: &[Site]) -> Vec<qs_calc::Reference> {
    let table = qs_data::protocols();
    let mut out: Vec<qs_calc::Reference> = Vec::new();
    for protocol in &table.protocols {
        // Every site made from one of the protocol's rows names the row.
        let rows: Vec<&str> = protocol
            .entries
            .iter()
            .map(|e| e.id.as_str())
            .chain(protocol.values.iter().map(|v| v.id.as_str()))
            .chain(
                table
                    .documents
                    .iter()
                    .filter(|d| d.protocol.as_deref() == Some(protocol.id.as_str()))
                    .map(|d| d.id.as_str()),
            )
            .collect();
        let from_rows: Vec<String> = sites
            .iter()
            .filter(|site| {
                site.basis.as_deref().is_some_and(|basis| {
                    rows.iter().any(|row| {
                        basis.contains(&format!("row {row},"))
                            || basis.contains(&format!("row {row})"))
                    })
                })
            })
            .map(|site| site.id.clone())
            .collect();
        if from_rows.is_empty() {
            continue;
        }
        for today in &protocol.today {
            if out.iter().any(|r| r.object == today.object) {
                continue;
            }
            out.push(qs_calc::Reference {
                object: today.object,
                bytes: today.bytes,
                text_encoding: None,
                algorithm: today.algorithm.clone(),
                sites: from_rows.clone(),
                defined_by: Some(format!(
                    "{} (protocol table, {})",
                    today.source,
                    if today.verified {
                        "read in its source"
                    } else {
                        "not verified"
                    }
                )),
            });
        }
    }
    out
}
