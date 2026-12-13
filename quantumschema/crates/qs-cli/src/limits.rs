//! Detector: size limits in constants and defaults.
//!
//! A limit on the size of a message does not mention keys or signatures,
//! but everything the message carries must fit under it. The engine finds
//! such limits by name. It does not yet know what each message carries, so
//! the site is a container tied to no use, and says on what basis it was
//! recorded.

use crate::{Inventory, Sources};
use qs_data::{size_limit_unit, size_multiple, words};
use qs_model::{
    Action, BoundedBy, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Location,
    Multiplicity, Object, Operator, Site, Unit,
};
use qs_rust::ValueKind;
use std::collections::BTreeMap;

/// A setting's name in one spelling: `maxEventBytes` and `MAX_EVENT_BYTES`
/// both give `max_event_bytes`.
pub fn setting_key(name: &str) -> String {
    words(name).join("_")
}

/// A site for something whose size is limited, found by its name. The
/// name is kept as the site's subject, so that the limit can be matched
/// where code passes it around.
pub(crate) fn container_site(location: Location, name: &str, basis: String) -> Site {
    Site {
        id: String::new(),
        use_id: None,
        basis: Some(basis),
        object: Object::Container,
        subject: Some(name.to_string()),
        location,
        action: Action::Validate,
        encoding: Encoding::Unknown,
        multiplicity: Multiplicity {
            per_item: 1,
            collection: None,
            overhead_per_entry: None,
            bounded_by: BoundedBy::Bytes,
        },
        enclosing: None,
        today: None,
        route: None,
        evidence: Evidence::located(),
    }
}

pub(crate) fn upper_bound(
    site: String,
    value: u64,
    unit: Unit,
    source: ConstraintSource,
    location: Location,
) -> Constraint {
    Constraint {
        id: String::new(),
        site,
        basis: None,
        operator: Operator::AtMost,
        value,
        unit,
        kind: ConstraintKind::UpperBound,
        source,
        location: Some(location),
        table_row: None,
        table_row_verified: None,
        evidence: Evidence::located(),
    }
}

/// Records a container site and an upper bound for every constant and
/// struct-literal field whose name says it is a size limit.
///
/// Returns the first site recorded for each setting name, so that the same
/// setting in a configuration file can be attached to it.
pub fn detect_code_limits(
    sources: &Sources,
    inventory: &mut Inventory,
) -> BTreeMap<String, String> {
    let mut by_name = BTreeMap::new();
    for (path, file) in &sources.files {
        for named in file.parsed.named_values() {
            let (Some(unit), Ok(value)) =
                (size_limit_unit(&named.name), u64::try_from(named.value))
            else {
                continue;
            };
            // Zero commonly means "no limit"; it is not an upper bound. A value
            // set in a test is not a default of the system.
            if value == 0 || sources.is_test_code(path, named.line) {
                continue;
            }
            let Some(location) = sources.locate(path, named.line, named.line_end) else {
                continue;
            };
            // A unit in the name scales the value: `upload_limit_mb: 10`.
            let (value, scaled) = match size_multiple(&named.name) {
                None => (value, String::new()),
                Some(multiple) => match multiple.bytes(value) {
                    Some((bytes, note)) => (bytes, format!(". {note}")),
                    None => continue,
                },
            };
            let what = match named.kind {
                ValueKind::Constant => "Constant",
                ValueKind::Field => "Field",
            };
            let site = inventory.add_site(container_site(
                location.clone(),
                &named.name,
                format!(
                    "{what} named {}: taken to be a size limit by its name{scaled}",
                    named.name
                ),
            ));
            inventory.add_constraint(upper_bound(
                site.clone(),
                value,
                unit,
                ConstraintSource::Code,
                location,
            ));
            by_name.entry(setting_key(&named.name)).or_insert(site);
        }
    }
    by_name
}
