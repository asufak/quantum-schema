//! Detector: what a protocol says a message holds.
//!
//! Tracing ties a field to a key only where the code parses or compares
//! it. A relay forwards an event's tags untouched, so nothing in its code
//! shows that a `p` tag carries a public key. The protocol table supplies
//! that rule. A struct is taken to be the protocol's message when it has
//! all the fields the table names; that is recognition by name, and every
//! site made here says so.

use crate::{Inventory, Sources};
use qs_data::protocols;
use qs_model::{Action, BoundedBy, Evidence, Multiplicity, Site};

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
                        evidence: Evidence::located(),
                    });
                }
            }
        }
    }
    count
}
