//! Checks a record for the things its JSON schema cannot express.
//!
//! A record that fails any check is invalid and must not be rendered
//! (PQ-Trace 4.4: "a coverage statement whose numbers do not add up is
//! invalid").

use crate::{impact_class_names, Examined, LedgerTotals, Record, Status, StatusCounts};
use std::collections::BTreeSet;

/// Runs every check and returns one message per problem found.
/// An empty list means the record is valid.
pub fn validate(record: &Record) -> Vec<String> {
    let mut problems = Vec::new();
    check_header(record, &mut problems);
    check_ledger(record, &mut problems);
    check_references(record, &mut problems);
    check_origins(record, &mut problems);
    check_statuses(record, &mut problems);
    check_impact_classes(record, &mut problems);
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
        match &site.use_id {
            Some(use_id) if !uses.contains(use_id.as_str()) => {
                problems.push(format!("site {}: unknown use {use_id}", site.id));
            }
            None if site.basis.as_deref().unwrap_or("").trim().is_empty() => {
                problems.push(format!(
                    "site {}: tied to no use and gives no basis for being recorded",
                    site.id
                ));
            }
            _ => {}
        }
        if let Some(route) = &site.route {
            if !sites.contains(route.from.as_str()) {
                problems.push(format!(
                    "site {}: its route starts at {}, which is not a site",
                    site.id, route.from
                ));
            }
            if route.from == site.id {
                problems.push(format!("site {}: its route starts at itself", site.id));
            }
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
        if let Some(use_id) = &finding.use_id {
            if !uses.contains(use_id.as_str()) {
                problems.push(format!("finding {}: unknown use {use_id}", finding.id));
            }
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

/// What a fact stated by an assistant must carry: the hash of the lines
/// it cites, computed by the engine, and for a site the sentence saying
/// what those lines show. Without them a reader has nothing to check
/// the statement against.
fn check_origins(record: &Record, problems: &mut Vec<String>) {
    use crate::Origin::Assistant;
    let hashed = |location: Option<&crate::Location>| {
        location.is_some_and(|l| l.text_sha256.as_deref().is_some_and(|h| !h.is_empty()))
    };
    let stated = record.sites.iter().any(|s| s.evidence.origin == Assistant)
        || record
            .constraints
            .iter()
            .any(|c| c.evidence.origin == Assistant)
        || record.uses.iter().any(|u| u.evidence.origin == Assistant)
        || record.stops.iter().any(|s| s.origin == Assistant);
    if stated && !record.assisted {
        problems.push(
            "the record holds facts stated by an assistant but does not say it is assisted"
                .to_string(),
        );
    }
    for site in &record.sites {
        if site.evidence.origin != Assistant {
            continue;
        }
        if !hashed(Some(&site.location)) {
            problems.push(format!(
                "site {}: stated by an assistant but its lines carry no hash",
                site.id
            ));
        }
        if site.basis.as_deref().unwrap_or("").trim().is_empty() {
            problems.push(format!(
                "site {}: stated by an assistant but does not say what the cited lines show",
                site.id
            ));
        }
    }
    for constraint in &record.constraints {
        if constraint.evidence.origin == Assistant
            && !constraint.source.is_table()
            && !hashed(constraint.location.as_ref())
        {
            problems.push(format!(
                "constraint {}: stated by an assistant but its lines carry no hash",
                constraint.id
            ));
        }
    }
    for found in &record.uses {
        if found.evidence.origin == Assistant && !found.locations.iter().any(|l| hashed(Some(l))) {
            problems.push(format!(
                "use {}: stated by an assistant but cites no hashed lines",
                found.id
            ));
        }
    }
}

/// The rules of PQ-Trace 4.2 that a record can be held to.
fn check_statuses(record: &Record, problems: &mut Vec<String>) {
    let mut counted = StatusCounts::default();
    for finding in &record.findings {
        match finding.status {
            Status::Provisional => {
                counted.provisional += 1;
                if !finding.assumptions.is_empty() {
                    problems.push(format!(
                        "finding {}: provisional but lists assumptions; it should be conditional",
                        finding.id
                    ));
                }
                if finding.lines_to_read.is_empty() {
                    problems.push(format!(
                        "finding {}: provisional but names no lines to read",
                        finding.id
                    ));
                }
            }
            Status::Conditional => {
                counted.conditional += 1;
                if finding.assumptions.is_empty() {
                    problems.push(format!(
                        "finding {}: conditional but lists no assumption",
                        finding.id
                    ));
                }
            }
            Status::Unresolved => counted.unresolved += 1,
            Status::Contradictory => {
                counted.contradictory += 1;
                if finding.constraints.len() < 2 {
                    problems.push(format!(
                        "finding {}: contradictory but gives only one side",
                        finding.id
                    ));
                }
            }
            Status::NoImpactFoundProvisional => counted.no_impact_found += 1,
        }
    }
    let stated = record.coverage.findings_by_status;
    if stated.established != 0 {
        problems.push(
            "coverage: a record cannot contain established findings; only a person's check can establish one"
                .to_string(),
        );
    }
    if stated != counted {
        problems.push(format!(
            "coverage: findings by status say {stated:?} but the findings count as {counted:?}"
        ));
    }
    if record.coverage.incidental_count != record.incidental.len() as u64 {
        problems.push(format!(
            "coverage: incidental_count is {} but {} are listed",
            record.coverage.incidental_count,
            record.incidental.len()
        ));
    }
}

fn check_impact_classes(record: &Record, problems: &mut Vec<String>) {
    let mut listed: Vec<String> = record
        .impact_classes
        .iter()
        .map(|c| c.class.clone())
        .collect();
    listed.sort();
    let mut expected = impact_class_names();
    expected.sort();
    if listed != expected {
        problems.push(
            "impact_classes: all fourteen classes must be listed exactly once, each checked, not applicable or deferred"
                .to_string(),
        );
    }
    for entry in &record.impact_classes {
        if entry.reason.trim().is_empty() {
            problems.push(format!("impact class {}: no reason given", entry.class));
        }
    }
}
