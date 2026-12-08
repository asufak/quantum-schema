//! Stage 2: the cryptographic inventory.

use crate::{cell, decided, header_line, listed, table, word, yes_no, Decisions};
use qs_model::{Built, Evidence, Record};

pub(crate) fn evidence_text(evidence: &Evidence) -> String {
    format!(
        "text {}, meaning {}",
        word(&evidence.text),
        word(&evidence.meaning)
    )
}

/// Ids shown in an exit criterion: all of a few, the first of many.
pub(crate) fn some_ids(ids: &[&str]) -> String {
    const SHOWN: usize = 8;
    if ids.len() <= SHOWN {
        ids.join(", ")
    } else {
        format!(
            "{}, and {} more",
            ids[..SHOWN].join(", "),
            ids.len() - SHOWN
        )
    }
}

/// Whether each tool's measured miss rate is within the threshold set at
/// stage 1. Not measured, or no threshold, is said and is not a pass.
fn miss_rate_line(record: &Record, decisions: &Decisions) -> String {
    let Some(threshold) = decisions.scope.miss_rate_threshold else {
        return "not decided: no threshold is set in `decisions.toml`".to_string();
    };
    let mut parts = Vec::new();
    let mut within = true;
    for tool in &record.coverage.tools {
        match tool.miss_rate {
            None => {
                within = false;
                parts.push(format!("{}: not measured", tool.name));
            }
            Some(m) if m.planted == 0 => {
                within = false;
                parts.push(format!("{}: nothing was planted", tool.name));
            }
            Some(m) => {
                let rate = f64::from(m.missed) / f64::from(m.planted);
                within &= rate <= threshold;
                parts.push(format!(
                    "{}: {} of {} missed ({rate:.2}){}",
                    tool.name,
                    m.missed,
                    m.planted,
                    if m.self_graded { ", self-graded" } else { "" }
                ));
            }
        }
    }
    format!(
        "{} against a threshold of {threshold:.2} ({}). Where it is not, an absence of findings in searched files is not evidence of absence",
        yes_no(within && !parts.is_empty()),
        parts.join("; ")
    )
}

/// The stage 2 document.
pub fn inventory(record: &Record, decisions: &Decisions) -> String {
    let mut out = format!(
        "# Stage 2: Cryptographic inventory: {}\n\n{}. Every use is **capable**; none is observed.\n",
        record.system.name,
        header_line(record)
    );

    out.push_str("\n## Asset sources\n\n");
    let rows: Vec<Vec<String>> = record
        .coverage
        .asset_sources
        .iter()
        .map(|s| vec![cell(&s.source), word(&s.state), cell(&s.note)])
        .collect();
    out.push_str(&table(&["Source", "State", "Note"], &rows));

    out.push_str("\n## Uses\n\n");
    let rows: Vec<Vec<String>> = record
        .uses
        .iter()
        .map(|u| {
            let d = decisions.for_use(&u.id);
            let locations: Vec<String> = u
                .locations
                .iter()
                .map(|l| format!("`{}`", l.display()))
                .collect();
            vec![
                u.id.clone(),
                cell(&u.operation),
                word(&u.side),
                cell(&u.algorithm),
                word(&u.role),
                word(&u.negotiated),
                format!("{} {}", u.package.name, u.package.version),
                listed(&u.package.parents),
                word(&u.package.built),
                listed(&locations),
                format!(
                    "{}: {}",
                    decided(d.map_or("", |d| d.x_basis.as_str())),
                    decided(d.map_or("", |d| d.x.as_str()))
                ),
                decided(d.map_or("", |d| d.class.as_str())),
                evidence_text(&u.evidence),
            ]
        })
        .collect();
    out.push_str(&table(
        &[
            "ID",
            "Operation",
            "Side",
            "Algorithm",
            "Role",
            "Negotiated",
            "Package",
            "Brought in by",
            "Built",
            "Location",
            "Protects, and for how long (X)",
            "Class",
            "Evidence",
        ],
        &rows,
    ));

    out.push_str("\n## Packages not known to be built\n\n");
    let mut any = false;
    for u in record
        .uses
        .iter()
        .filter(|u| u.package.built != Built::Built)
    {
        any = true;
        let reason = u
            .package
            .built_reason
            .as_deref()
            .map_or(String::new(), |r| format!(" ({})", cell(r)));
        out.push_str(&format!(
            "- {} {}, brought in by {}: {}{reason}\n",
            u.package.name,
            u.package.version,
            listed(&u.package.parents),
            word(&u.package.built)
        ));
    }
    if !any {
        out.push_str("None.\n");
    }

    out.push_str("\n## Tools and miss rate\n\n");
    let rows: Vec<Vec<String>> = record
        .coverage
        .tools
        .iter()
        .map(|t| {
            let (planted, missed, graded) = match t.miss_rate {
                Some(m) => (
                    m.planted.to_string(),
                    m.missed.to_string(),
                    yes_no(m.self_graded).to_string(),
                ),
                None => ("not measured".to_string(), "-".to_string(), "-".to_string()),
            };
            vec![
                cell(&t.name),
                cell(&t.version),
                cell(&t.blind_spots.join("; ")),
                planted,
                missed,
                graded,
            ]
        })
        .collect();
    out.push_str(&table(
        &[
            "Tool",
            "Version",
            "Known blind spots",
            "Planted",
            "Missed",
            "Self-graded",
        ],
        &rows,
    ));

    out.push_str(&format!(
        "\n## Completeness\n\n{}\n",
        crate::completeness_text(record)
    ));

    let blank: Vec<&str> = record
        .uses
        .iter()
        .filter(|u| {
            decisions.for_use(&u.id).is_none_or(|d| {
                d.x.trim().is_empty() || d.x_basis.trim().is_empty() || d.class.trim().is_empty()
            })
        })
        .map(|u| u.id.as_str())
        .collect();
    let lifetime = if blank.is_empty() {
        "yes".to_string()
    } else {
        format!(
            "no: {} of {} uses have a blank ({})",
            blank.len(),
            record.uses.len(),
            some_ids(&blank)
        )
    };
    let miss = miss_rate_line(record, decisions);
    out.push_str(&format!(
        "\n## Exit criteria\n\n\
         - Every use has role, negotiated flag and evidence: yes (the record cannot be written without them).\n\
         - Every use has a lifetime and a class: {lifetime}.\n\
         - Every asset source marked: {}.\n\
         - Miss rate within the threshold: {miss}.\n",
        yes_no(!record.coverage.asset_sources.is_empty())
    ));
    out.push_str(&format!(
        "\nSign-off (assessor): {}\n",
        decisions.signoff.stage_2.line()
    ));
    out
}
