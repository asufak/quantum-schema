//! Checks a record for the things its JSON schema cannot express.
//!
//! A record that fails any check is invalid and must not be rendered
//! (PQ-Trace 4.4: "a coverage statement whose numbers do not add up is
//! invalid").

use crate::{Examined, LedgerTotals, Record};

/// Runs every check and returns one message per problem found.
/// An empty list means the record is valid.
pub fn validate(record: &Record) -> Vec<String> {
    let mut problems = Vec::new();
    check_header(record, &mut problems);
    check_ledger(record, &mut problems);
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
