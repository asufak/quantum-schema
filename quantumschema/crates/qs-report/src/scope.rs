//! Stage 1: scope.

use crate::{cell, decided, header_line, table, word, yes_no, Decisions};
use qs_model::{Examined, Record};

/// The stage 1 document.
pub fn scope(record: &Record, decisions: &Decisions) -> String {
    let s = &decisions.scope;
    let mut out = format!(
        "# Stage 1: Scope: {}\n\n{}\n",
        record.system.name,
        header_line(record)
    );

    out.push_str(&format!(
        "\n## Boundary\n\n{}\n",
        decided(&s.boundary_notes)
    ));
    out.push_str(&format!(
        "\n**Outside parties:** {}\n",
        if s.external_parties.is_empty() {
            crate::NOT_DECIDED.to_string()
        } else {
            cell(&s.external_parties.join("; "))
        }
    ));

    let or = |text: &str, blank: &str| {
        if text.trim().is_empty() {
            blank.to_string()
        } else {
            cell(text)
        }
    };
    let also = if record.target.also.is_empty() {
        String::new()
    } else {
        format!("; also {}", record.target.also.join(", "))
    };
    let rows = vec![
        vec![
            "Planning year Z".to_string(),
            or(&s.planning_year, "not set: reduced path"),
        ],
        vec![
            "Mandated deadline D".to_string(),
            or(&s.deadline, "none applies"),
        ],
        vec![
            "Target for analysis".to_string(),
            format!("{}{also}", record.target.algorithm),
        ],
        vec![
            "Read-everything threshold".to_string(),
            s.read_all_threshold_files
                .map_or(crate::NOT_DECIDED.to_string(), |n| format!("{n} files")),
        ],
        vec![
            "Miss-rate threshold".to_string(),
            s.miss_rate_threshold
                .map_or(crate::NOT_DECIDED.to_string(), |r| r.to_string()),
        ],
    ];
    out.push_str("\n## Planning inputs\n\n");
    out.push_str(&table(&["Input", "Value"], &rows));

    let t = &record.ledger.totals;
    out.push_str("\n## Files inside the boundary\n\n");
    out.push_str(&table(
        &[
            "In scope",
            "Read in full",
            "Read in part",
            "Searched only",
            "Skipped",
            "Not examined",
        ],
        &[vec![
            t.in_scope.to_string(),
            t.read_full.to_string(),
            t.read_part.to_string(),
            t.searched.to_string(),
            t.skipped.to_string(),
            t.not_examined.to_string(),
        ]],
    ));
    let left_out: Vec<_> = record
        .ledger
        .files
        .iter()
        .filter(|f| matches!(f.examined, Examined::Skipped | Examined::NotExamined))
        .collect();
    if !left_out.is_empty() {
        out.push('\n');
    }
    for f in left_out {
        out.push_str(&format!(
            "- `{}`: {}: {}\n",
            f.path,
            word(&f.examined),
            f.reason.as_deref().unwrap_or("no reason recorded")
        ));
    }

    let boundary = !s.boundary_notes.trim().is_empty();
    out.push_str(&format!(
        "\n## Exit criteria\n\n\
         - Boundary recorded: {}.\n\
         - Planning year or reduced path recorded: {}.\n\
         - File counts add up: {}.\n",
        yes_no(boundary),
        if s.planning_year.trim().is_empty() {
            "reduced path (no planning year)"
        } else {
            "yes"
        },
        yes_no(t.adds_up())
    ));
    out.push_str(&format!(
        "\nSign-off (system owner): {}\n",
        decisions.signoff.stage_1.line()
    ));
    out
}
