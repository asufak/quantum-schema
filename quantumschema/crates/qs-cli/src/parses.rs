//! Detector: parses into library types that accept exactly one size.
//!
//! `schnorr::Signature::from_str(text)` accepts 128 hex characters and
//! nothing else. A larger signature cannot pass through that line. The size
//! comes from the known-types table, not from the library's source, so the
//! constraint is marked as resting on an unverified table row.

use crate::{Inventory, Sources};
use qs_data::known_types;
use qs_model::{
    Action, Constraint, ConstraintKind, ConstraintSource, Evidence, Multiplicity, Operator, Site,
};

/// Records a site and a fixed-size constraint for every such parse, and an
/// incidental finding where `unwrap` or `expect` is called directly on one.
/// Returns how many parses were found.
pub fn detect_fixed_size_parses(sources: &Sources, inventory: &mut Inventory) -> u64 {
    let mut count = 0;
    for (path, file) in &sources.files {
        for call in file.parsed.calls(&sources.watched) {
            let Some(row) = known_types().match_path(&call.path) else {
                continue;
            };
            if sources.is_test_code(path, call.line) {
                continue;
            }
            let (Some((length, unit)), Some(location)) = (
                row.accepted_length(),
                sources.locate(path, call.line, call.line_end),
            ) else {
                continue;
            };
            count += 1;
            let used = sources
                .use_of_crate
                .get(&row.krate)
                .map(|index| &inventory.uses[*index]);
            let use_id = used.map(|u| u.id.clone());
            // The row counts as verified only for the version this system
            // locks. With no use to take a version from, it does not.
            let verified = used.is_some_and(|u| row.verified_for(&u.package.version));
            let site = inventory.add_site(Site {
                id: String::new(),
                basis: use_id.is_none().then(|| format!("Call to {}", call.path)),
                use_id,
                object: row.object,
                // What is parsed, as written. Where the result goes is
                // not followed here.
                subject: call.argument.clone(),
                location: location.clone(),
                action: Action::Parse,
                encoding: row.encoding,
                multiplicity: Multiplicity::single(),
                enclosing: None,
                today: None,
                route: None,
                evidence: Evidence::located(),
            });
            inventory.add_constraint(Constraint {
                id: String::new(),
                site,
                basis: None,
                operator: Operator::Exactly,
                value: length,
                unit,
                kind: ConstraintKind::Fixed,
                source: ConstraintSource::KnownTypesTable,
                location: None,
                table_row: Some(row.row_id()),
                table_row_verified: Some(verified),
                evidence: Evidence::from_table(),
            });
            if let Some(method) = &call.panics_with {
                inventory.add_incidental(
                    location,
                    format!(
                        "{method}() directly on {}: if the value can come from outside, a malformed one panics instead of being rejected",
                        call.path
                    ),
                );
            }
        }
    }
    count
}
