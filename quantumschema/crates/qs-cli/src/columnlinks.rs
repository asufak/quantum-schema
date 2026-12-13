//! Ties a traced value to the indexed column it is written to.
//!
//! The SQL detector picks out key columns by name. A column named `value`
//! or `author` is passed over, with a stop if it is indexed and could hold
//! a key. Here the route comes from the other end: a field tied to a key
//! by tracing is bound to a query parameter, and the query's text says
//! which column that parameter goes to. Where that column is in an index,
//! the stop becomes a site with the index's limit, and a column already
//! found by name gets the trace added to what it rests on.
//!
//! Taken on trust, and said at each site: that the table the query names
//! is the one whose definition was read (same name, and a file path that
//! says the same database, or says none).

use crate::sqlsites::Dialect;
use crate::{Inventory, PlacedValue};
use qs_data::default_limits;
use qs_model::{
    Action, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Multiplicity, Object,
    Operator, Site, StopReason,
};

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ColumnSummary {
    /// Indexed columns not named for a key that a traced value reaches.
    pub found: u64,
    /// Columns found by name that a traced value also reaches.
    pub confirmed: u64,
}

fn same_database(query_path: &str, schema_path: &str) -> Option<&'static str> {
    match (Dialect::of_path(query_path), Dialect::of_path(schema_path)) {
        (a, b) if a == b && a != Dialect::Unknown => Some(""),
        (Dialect::Unknown, _) | (_, Dialect::Unknown) => Some(
            " Which database the query runs on is not known from the paths of the files; the table is matched by its name alone.",
        ),
        _ => None,
    }
}

/// Ties each value written to a column to the indexes that column is in.
pub fn link_values_to_columns(placed: &[PlacedValue], inventory: &mut Inventory) -> ColumnSummary {
    let mut summary = ColumnSummary::default();
    for index in 0..inventory.indexed.len() {
        let column = inventory.indexed[index].clone();
        // Values written to this column, with what to say about the match.
        let writers: Vec<(&PlacedValue, &str, Site)> = placed
            .iter()
            .filter(|p| p.written && p.table == column.table && p.column == column.column)
            .filter_map(|p| {
                let note = same_database(&p.path, &column.path)?;
                let value = inventory.sites.iter().find(|s| s.id == p.site)?.clone();
                Some((p, note, value))
            })
            .collect();
        if writers.is_empty() {
            continue;
        }
        let traced = |writers: &[&(&PlacedValue, &str, Site)]| {
            let places: Vec<String> = writers
                .iter()
                .map(|(p, _, _)| format!("{}:{} ({})", p.path, p.line, p.site))
                .collect();
            format!(
                "A value tied to a key or signature by tracing or by the protocol table is written to this column at {}.{}",
                places.join(", "),
                writers[0].1
            )
        };
        if let Some(site_id) = &column.site {
            let all: Vec<&(&PlacedValue, &str, Site)> = writers.iter().collect();
            let text = traced(&all);
            if let Some(site) = inventory.sites.iter_mut().find(|s| &s.id == site_id) {
                let basis = site.basis.take().unwrap_or_default();
                site.basis = Some(format!("{basis}. Also traced: {text}"));
                summary.confirmed += 1;
            }
            continue;
        }
        // The stop that said the column was passed over is answered.
        inventory.stops.retain(|stop| {
            !(stop.reason == StopReason::NotAttempted
                && stop.location.as_ref() == Some(&column.location)
                && stop.note.contains(&format!("column {} (", column.column)))
        });
        for (number, stop) in inventory.stops.iter_mut().enumerate() {
            stop.id = format!("T-{}", number + 1);
        }
        // One site for each form the value arrives in: the same column
        // may be given a key alone and a key inside a longer text.
        let mut forms: Vec<(Object, Encoding, Option<u64>)> = Vec::new();
        for (_, _, value) in &writers {
            let form = (
                value.object,
                value.encoding,
                value.multiplicity.overhead_per_entry,
            );
            if !forms.contains(&form) {
                forms.push(form);
            }
        }
        for form in forms {
            let same: Vec<&(&PlacedValue, &str, Site)> = writers
                .iter()
                .filter(|(_, _, v)| {
                    (v.object, v.encoding, v.multiplicity.overhead_per_entry) == form
                })
                .collect();
            let value = &same[0].2;
            let site = inventory.add_site(Site {
                id: String::new(),
                use_id: value.use_id.clone(),
                basis: Some(format!(
                    "Column {} of table {}: its name does not say what it holds. {}",
                    column.column,
                    column.table,
                    traced(&same)
                )),
                object: value.object,
                subject: value.subject.clone(),
                location: column.location.clone(),
                action: Action::Index,
                encoding: value.encoding,
                multiplicity: Multiplicity {
                    overhead_per_entry: value.multiplicity.overhead_per_entry,
                    ..Multiplicity::single()
                },
                enclosing: Some(column.enclosing.clone()),
                today: None,
                route: None,
                evidence: Evidence::located(),
            });
            inventory.indexed[index].site = Some(site.clone());
            summary.found += 1;
            if let Some(row) = column
                .limit_row
                .as_deref()
                .and_then(|id| default_limits().get(id))
            {
                inventory.add_constraint(Constraint {
                    id: String::new(),
                    site,
                    basis: None,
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
    }
    summary
}
