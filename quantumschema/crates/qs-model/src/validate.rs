//! Checks a record for the things its JSON schema cannot express.
//!
//! A record that fails any check is invalid and must not be rendered
//! (PQ-Trace 4.4: "a coverage statement whose numbers do not add up is
//! invalid").

use crate::{Examined, LedgerTotals, Record};
use std::collections::BTreeSet;

/// Runs every check and returns one message per problem found.
/// An empty list means the record is valid.
pub fn validate(record: &Record) -> Vec<String> {
    let mut problems = Vec::new();
    check_header(record, &mut problems);
    check_ledger(record, &mut problems);
    check_references(record, &mut problems);
    problems
}

fn check_header(record: &Record, problems: &mut Vec<String>) {
    if record.schema_version != crate::SCHEMA_VERSION {
        problems.push(format!(
            "schema_version is {:?}; this tool reads {:?}",
            record.schema_version,
            crate::SCHEMA_VERSION
        ));
    }
}

fn check_ledger(record: &Record, problems: &mut Vec<String>) {
    let stated = record.ledger.totals;
    if !stated.adds_up() {
        problems.push("ledger: totals do not add up".to_string());
    }
    let counted = LedgerTotals::count(&record.ledger.files);
    if counted != stated {
        problems.push(format!(
            "ledger: totals say {} files in scope but {} are listed, or the parts differ",
            stated.in_scope, counted.in_scope
        ));
    }
    for file in &record.ledger.files {
        let needs_reason = matches!(file.examined, Examined::Skipped | Examined::NotExamined);
        if needs_reason && file.reason.as_deref().unwrap_or("").is_empty() {
            problems.push(format!(
                "ledger: {} is {:?} with no reason",
                file.path, file.examined
            ));
        }
        if file.sha256.len() != 64 || !file.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            problems.push(format!("ledger: {} has a malformed sha256", file.path));
        }
    }
    let mut paths: Vec<&str> = record
        .ledger
        .files
        .iter()
        .map(|f| f.path.as_str())
        .collect();
    paths.sort_unstable();
    for pair in paths.windows(2) {
        if pair[0] == pair[1] {
            problems.push(format!("ledger: {} is listed twice", pair[0]));
        }
    }
}

/// Reports ids that are used twice.
fn unique<'a>(
    kind: &str,
    ids: impl Iterator<Item = &'a str>,
    problems: &mut Vec<String>,
) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            problems.push(format!("{kind}: id {id} is used twice"));
        }
    }
    seen
}

fn check_references(record: &Record, problems: &mut Vec<String>) {
    let uses = unique("uses", record.uses.iter().map(|u| u.id.as_str()), problems);
    let sites = unique(
        "sites",
        record.sites.iter().map(|s| s.id.as_str()),
        problems,
    );
    let constraints = unique(
        "constraints",
        record.constraints.iter().map(|c| c.id.as_str()),
        problems,
    );
    unique(
        "findings",
        record.findings.iter().map(|f| f.id.as_str()),
        problems,
    );

    for site in &record.sites {
        if !uses.contains(site.use_id.as_str()) {
            problems.push(format!("site {}: unknown use {}", site.id, site.use_id));
        }
    }
    for constraint in &record.constraints {
        if !sites.contains(constraint.site.as_str()) {
            problems.push(format!(
                "constraint {}: unknown site {}",
                constraint.id, constraint.site
            ));
        }
        if constraint.source.is_table() && constraint.table_row.is_none() {
            problems.push(format!(
                "constraint {}: comes from a table but names no row",
                constraint.id
            ));
        }
    }
    for finding in &record.findings {
        if !uses.contains(finding.use_id.as_str()) {
            problems.push(format!(
                "finding {}: unknown use {}",
                finding.id, finding.use_id
            ));
        }
        if !sites.contains(finding.site.as_str()) {
            problems.push(format!(
                "finding {}: unknown site {}",
                finding.id, finding.site
            ));
        }
        for id in &finding.constraints {
            if !constraints.contains(id.as_str()) {
                problems.push(format!("finding {}: unknown constraint {id}", finding.id));
            }
        }
        for row in &finding.sizes {
            if !finding.constraints.contains(&row.constraint) {
                problems.push(format!(
                    "finding {}: a size row compares against {}, which the finding does not list",
                    finding.id, row.constraint
                ));
            }
        }
    }
    for stop in &record.stops {
        if let Some(use_id) = &stop.use_id {
            if !uses.contains(use_id.as_str()) {
                problems.push(format!("stop {}: unknown use {use_id}", stop.id));
            }
        }
    }
}
