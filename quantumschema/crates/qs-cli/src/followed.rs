//! What following made objects found, written into the record: the call
//! that makes each object, each place it was followed to, and each place
//! it was lost.

use crate::follow::object_word;
use crate::{follow, Inventory, Made, Program, Sink, Sources, Unit};
use qs_data::{default_limits, known_types, sources as source_table};
use qs_model::{
    Action, BoundedBy, Constraint, ConstraintKind, ConstraintSource, Evidence, Multiplicity,
    Operator, Site, StopReason, Today,
};
use std::collections::BTreeMap;

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FollowSummary {
    /// Calls that make a key or a signature.
    pub made: u64,
    /// Places such an object was followed to.
    pub reached: u64,
    /// Places it was lost.
    pub lost: u64,
    /// Parses into a fixed-size library type that only following saw.
    pub parsed: u64,
    /// Calls that may make one, where the library's method could not be
    /// told from one of the system's own.
    pub undecided: u64,
}

/// The system's functions outside test code, with each file's imports.
fn program(sources: &Sources) -> Program<'_> {
    let mut units = Vec::new();
    let mut imports = BTreeMap::new();
    for (path, file) in &sources.files {
        imports.insert(path.as_str(), file.parsed.import_map());
        for graph in file.parsed.graphs() {
            if !sources.is_test_code(path, graph.line) {
                units.push(Unit { path, graph });
            }
        }
    }
    Program { units, imports }
}

/// Follows every object a call of the sources or known-types table makes
/// or parses, and records what was found.
///
/// A parse the older detector already recorded keeps that site. One it
/// did not see (the type came in by `use library::*`) is recorded here,
/// with the size the library type accepts. Where an older detector has a
/// site on the same line for the same kind of object, the place is not
/// recorded a second time.
pub fn detect_followed(sources: &Sources, inventory: &mut Inventory) -> FollowSummary {
    let program = program(sources);
    let followed = follow(&program);
    let mut summary = FollowSummary::default();
    let path = |unit: usize| program.units[unit].path;

    // How each source row stands for the version this system locks.
    let row_note = |made: &Made, inventory: &Inventory| -> (Option<String>, String) {
        let used = sources
            .use_of_crate
            .get(&made.krate)
            .map(|index| &inventory.uses[*index]);
        let version = used.map(|u| u.package.version.as_str());
        let (table, verified) = if made.parsed {
            let row = known_types().types.iter().find(|r| r.row_id() == made.row);
            (
                "known-types",
                row.zip(version).is_some_and(|(r, v)| r.verified_for(v)),
            )
        } else {
            let row = source_table().by_row_id(&made.row);
            (
                "sources",
                row.zip(version).is_some_and(|(r, v)| r.verified_for(v)),
            )
        };
        let note = match (verified, used) {
            (true, _) => format!(
                "row {} of the {table} table, read for the version this system locks",
                made.row
            ),
            (false, Some(_)) => format!(
                "row {} of the {table} table, not read for the version this system locks",
                made.row
            ),
            (false, None) => format!(
                "row {} of the {table} table; the package was not tied to a use, so the row was not checked against the version this system locks",
                made.row
            ),
        };
        (used.map(|u| u.id.clone()), note)
    };

    // A parse the older detector did not record.
    for made in followed.made.iter().filter(|m| m.parsed) {
        let Some(location) = sources.locate(path(made.unit), made.line, made.line) else {
            continue;
        };
        let known = inventory.sites.iter().any(|s| {
            s.action == Action::Parse
                && s.location.file == location.file
                && s.location.line_start <= made.line
                && made.line <= s.location.line_end
        });
        let row = known_types().types.iter().find(|r| r.row_id() == made.row);
        let Some((row, (length, unit))) = row.and_then(|r| Some((r, r.accepted_length()?))) else {
            continue;
        };
        if known {
            continue;
        }
        summary.parsed += 1;
        let used = sources
            .use_of_crate
            .get(&made.krate)
            .map(|index| &inventory.uses[*index]);
        let verified = used.is_some_and(|u| row.verified_for(&u.package.version));
        let use_id = used.map(|u| u.id.clone());
        let site = inventory.add_site(Site {
            id: String::new(),
            basis: Some(format!(
                "Taken to be a {}: the file imports all of {}",
                made.matched, made.krate
            )),
            use_id,
            object: row.object,
            subject: None,
            location,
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
    }

    for made in followed.made.iter().filter(|m| !m.parsed) {
        let Some(location) = sources.locate(path(made.unit), made.line, made.line) else {
            continue;
        };
        summary.made += 1;
        let (use_id, note) = row_note(made, inventory);
        inventory.add_site(Site {
            id: String::new(),
            use_id,
            basis: Some(format!(
                "Taken to make a {}: {}; {note}",
                object_word(made.object),
                made.matched
            )),
            object: made.object,
            subject: None,
            location,
            action: Action::Create,
            encoding: qs_model::Encoding::Raw,
            multiplicity: Multiplicity::single(),
            enclosing: None,
            today: made.bytes.map(|bytes| Today {
                bytes,
                algorithm: made.algorithm.clone(),
            }),
            route: None,
            evidence: Evidence::located(),
        });
    }

    for reached in &followed.reached {
        let made = &followed.made[reached.made];
        let Some(location) = sources.locate(path(reached.unit), reached.line, reached.line) else {
            continue;
        };
        // An older detector has this place already.
        if made.parsed
            && inventory.sites.iter().any(|s| {
                s.object == reached.fact.object
                    && s.location.file == location.file
                    && s.location.line_start <= reached.line
                    && reached.line <= s.location.line_end
            })
        {
            continue;
        }
        summary.reached += 1;
        let (use_id, note) = row_note(made, inventory);
        let (action, place, limit) = match &reached.sink {
            Sink::Header(name) => (
                Action::Transport,
                format!("set as the HTTP header {name}"),
                default_limits().get("http/header"),
            ),
            Sink::QueryParameter => (
                Action::Store,
                "bound to a database query; which column it goes to was not determined".to_string(),
                None,
            ),
            Sink::Log(name) => (Action::Log, format!("written to a log by {name}!"), None),
        };
        let mut basis = format!(
            "A {} followed from the call that {} it ({}; {note}) and {place}. The steps: {}",
            object_word(made.object),
            if made.parsed { "parses" } else { "makes" },
            made.matched,
            reached.fact.steps.join("; ")
        );
        let repeated = reached.fact.repeated.is_some();
        if repeated {
            basis.push_str(". There is one for each element; what separates them is not counted");
        }
        let subject = match &reached.sink {
            Sink::Header(name) => Some(name.clone()),
            _ => None,
        };
        let site = inventory.add_site(Site {
            id: String::new(),
            use_id,
            basis: Some(basis),
            object: reached.fact.object,
            subject: subject.clone(),
            location,
            action,
            encoding: reached.fact.encoding,
            multiplicity: Multiplicity {
                per_item: 1,
                collection: repeated
                    .then(|| subject.unwrap_or_else(|| "the value written".to_string())),
                overhead_per_entry: match (reached.fact.embedded, repeated) {
                    (Some(extra), _) => Some(extra),
                    (None, true) => Some(0),
                    (None, false) => None,
                },
                bounded_by: if repeated && limit.is_some() {
                    BoundedBy::Bytes
                } else {
                    BoundedBy::Single
                },
            },
            enclosing: None,
            today: reached.fact.bytes.map(|bytes| Today {
                bytes,
                algorithm: made.algorithm.clone(),
            }),
            route: None,
            evidence: Evidence::located(),
        });
        if let Some(row) = limit {
            inventory.add_constraint(Constraint {
                id: String::new(),
                site,
                basis: Some(
                    "The system sets no limit on this header. This is the common default of the servers and proxies a header passes through or arrives at; the receiver's own limit is not known".to_string(),
                ),
                operator: Operator::AtMost,
                value: row.value,
                unit: row.unit,
                kind: ConstraintKind::UpperBound,
                source: ConstraintSource::DefaultLimitsTable,
                location: None,
                table_row: Some(row.id.clone()),
                table_row_verified: Some(row.verified),
                evidence: Evidence::from_table(),
            });
        }
    }

    for undecided in &followed.undecided {
        summary.undecided += 1;
        inventory.add_stop(
            StopReason::NotAttempted,
            sources.locate(path(undecided.unit), undecided.line, undecided.line),
            undecided.note.clone(),
        );
    }

    for lost in &followed.lost {
        let made = &followed.made[lost.made];
        summary.lost += 1;
        inventory.add_stop(
            StopReason::UnsupportedForm,
            sources.locate(path(lost.unit), lost.line, lost.line),
            format!(
                "A {} {} at {}:{} was followed to here and no further: {}. Where it goes from here was not examined. The steps: {}",
                object_word(lost.fact.object),
                if made.parsed { "parsed" } else { "made" },
                path(made.unit),
                made.line,
                lost.at,
                lost.fact.steps.join("; ")
            ),
        );
    }
    summary
}
