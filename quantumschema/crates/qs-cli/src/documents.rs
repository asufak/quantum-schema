//! Detector: a document the system fetches and parses without a type.
//!
//! A NIP-05 names document is read as untyped JSON, so no struct shows
//! that it maps names to public keys. The protocol table recognises it by
//! the path of its URL, written in a string literal, and says what an
//! entry holds. The list of entries becomes a site at that literal.
//!
//! A size limit is tied to the list when it is defined inside the function
//! that holds the URL's text, or inside a function that calls the function
//! that does. A method call is matched to that function by its name, and
//! only when one function in the system has the name. That the limit is
//! applied to the body of the response is taken on trust: the comparison
//! is not traced. Every constraint tied here says so.

use crate::fields::{callee_of, system_functions};
use crate::{Inventory, Sources};
use qs_data::protocols;
use qs_model::{
    Action, BoundedBy, Constraint, Evidence, Multiplicity, Object, Operator, Site, Unit,
};
use std::collections::BTreeSet;

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DocumentSummary {
    /// Documents of the protocol table recognised in the code.
    pub found: u64,
    /// Limits tied to their lists of entries.
    pub limits_tied: u64,
}

pub fn detect_documents(sources: &Sources, inventory: &mut Inventory) -> DocumentSummary {
    let mut summary = DocumentSummary::default();
    let functions = system_functions(sources);
    for document in &protocols().documents {
        for (path, file) in &sources.files {
            for literal in file.parsed.string_literals() {
                let Some(offset) = literal.source.find(&document.recognised_by_text) else {
                    continue;
                };
                let line = literal.line_at(offset);
                if sources.is_test_code(path, line) {
                    continue;
                }
                let Some(location) = sources.locate(path, line, line) else {
                    continue;
                };
                // The innermost function the text is in.
                let builder = functions
                    .iter()
                    .enumerate()
                    .filter(|(_, (p, f))| {
                        *p == path.as_str() && f.line <= line && line <= f.line_end
                    })
                    .min_by_key(|(_, (_, f))| f.line_end - f.line)
                    .map(|(index, _)| index);
                // The use of the one kind of object the entries hold, if
                // the system has exactly one.
                let uses: BTreeSet<&str> = inventory
                    .sites
                    .iter()
                    .filter(|s| s.object == document.object)
                    .filter_map(|s| s.use_id.as_deref())
                    .collect();
                let use_id = (uses.len() == 1).then(|| uses.iter().next().unwrap().to_string());
                summary.found += 1;
                let list = inventory.add_site(Site {
                    id: String::new(),
                    use_id,
                    basis: Some(format!(
                        "Protocol table: the text {} is the URL of a {} (row {}, {}), which maps {}s to {}. The code names no type for the document. An entry is counted in its shortest form, {}…{}{}",
                        document.recognised_by_text,
                        document.name,
                        document.id,
                        if document.verified { "read in its source" } else { "not verified" },
                        document.what,
                        match document.object {
                            Object::PublicKey => "public keys",
                            Object::Signature => "signatures",
                            _ => "cryptographic objects",
                        },
                        document.before,
                        document.after,
                        document
                            .longer
                            .as_ref()
                            .map_or(String::new(), |l| format!(". {l}"))
                    )),
                    object: document.object,
                    subject: None,
                    location,
                    action: Action::Transport,
                    encoding: document.encoding,
                    multiplicity: Multiplicity {
                        per_item: 1,
                        collection: Some(format!("{}s ({})", document.what, document.name)),
                        overhead_per_entry: Some(document.overhead()),
                        bounded_by: BoundedBy::Unknown,
                    },
                    enclosing: Some(document.name.clone()),
                    today: None,
                    route: None,
                    evidence: Evidence::located(),
                });
                let Some(builder) = builder else { continue };
                let (builder_path, builder_fn) = &functions[builder];
                let same_name = functions
                    .iter()
                    .filter(|(_, f)| f.name == builder_fn.name)
                    .count();

                // Functions that hold the text or call the one that does.
                let mut tied = false;
                for (index, (holder_path, holder)) in functions.iter().enumerate() {
                    let how = if index == builder {
                        Some("holds that text".to_string())
                    } else if let Some(call) = holder.calls.iter().find(|c| {
                        matches!(callee_of(&functions, index, &c.callee, c.on_self), Ok(Some(i)) if i == builder)
                    }) {
                        Some(format!(
                            "calls {} at {holder_path}:{}, which holds that text",
                            builder_fn.name, call.line
                        ))
                    } else {
                        holder
                            .methods_called
                            .iter()
                            .find(|(_, name)| name == &builder_fn.name && same_name == 1)
                            .map(|(call_line, _)| {
                                format!(
                                    "calls {} at {holder_path}:{call_line}, matched by name to the one function so named ({builder_path}:{}), which holds that text",
                                    builder_fn.name, builder_fn.line
                                )
                            })
                    };
                    let Some(how) = how else { continue };
                    let limits: Vec<(String, String)> = inventory
                        .sites
                        .iter()
                        .filter(|s| {
                            s.object == Object::Container
                                && s.location.file == *holder_path
                                && holder.line <= s.location.line_start
                                && s.location.line_start <= holder.line_end
                        })
                        .map(|s| (s.id.clone(), s.subject.clone().unwrap_or_default()))
                        .collect();
                    for (limit_site, name) in limits {
                        let originals: Vec<Constraint> = inventory
                            .constraints
                            .iter()
                            .filter(|c| {
                                c.site == limit_site
                                    && c.basis.is_none()
                                    && c.operator == Operator::AtMost
                                    && c.unit == Unit::Bytes
                            })
                            .cloned()
                            .collect();
                        for original in originals {
                            let place = original
                                .location
                                .as_ref()
                                .map_or(String::new(), |l| l.display());
                            inventory.add_constraint(Constraint {
                                id: String::new(),
                                site: list.clone(),
                                basis: Some(format!(
                                    "Limit {name} ({limit_site}, defined at {place}) is defined inside {} ({holder_path}:{}), which {how}. Taken on trust: that the limit is applied to the body of the response that carries the document; the comparison was not traced.",
                                    holder.name, holder.line
                                )),
                                ..original
                            });
                            summary.limits_tied += 1;
                            tied = true;
                        }
                    }
                }
                if tied {
                    if let Some(site) = inventory.sites.iter_mut().find(|s| s.id == list) {
                        site.multiplicity.bounded_by = BoundedBy::Bytes;
                    }
                }
            }
        }
    }
    summary
}
