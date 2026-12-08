//! Stage 6: the impact report.

use crate::{cell, header_line, shown_counts, shown_status, table, word, yes_no, Decisions, Shown};
use qs_calc::{grouped, operator_word, signed, unit_word};
use qs_model::{Constraint, Finding, Record, Site, Status};

fn constraint_text(c: &Constraint) -> String {
    format!(
        "{} {} {}",
        operator_word(c.operator),
        grouped(c.value as i64),
        unit_word(c.unit)
    )
}

fn object_text(site: Option<&Site>) -> String {
    match site {
        Some(site) => format!("{}, {}", word(&site.object), word(&site.encoding)),
        None => "-".to_string(),
    }
}

fn findings_table(record: &Record, decisions: &Decisions) -> String {
    let mut rows = Vec::new();
    for f in &record.findings {
        let site = record.sites.iter().find(|s| s.id == f.site);
        let constraint = |id: &str| record.constraints.iter().find(|c| c.id == id);
        let fixed =
            |target: String, limit: String, before: String, after: String, margin: String| {
                vec![
                    f.id.clone(),
                    f.use_id
                        .clone()
                        .unwrap_or_else(|| "none (by name)".to_string()),
                    f.impact_class.clone(),
                    site.map_or("-".to_string(), |s| format!("`{}`", s.location.display())),
                    object_text(site),
                    limit,
                    target,
                    before,
                    after,
                    margin,
                    shown_status(f, decisions).word(),
                    word(&f.remediating_party),
                ]
            };
        if f.sizes.is_empty() {
            let limits: Vec<String> = f
                .constraints
                .iter()
                .filter_map(|id| constraint(id))
                .map(constraint_text)
                .collect();
            let dash = || "-".to_string();
            rows.push(fixed(dash(), limits.join(" / "), dash(), dash(), dash()));
        }
        // For a list under a limit the row gives the cost of one entry
        // and, in place of a margin, how many entries fit.
        let capacity = site.is_some_and(|s| s.multiplicity.collection.is_some());
        let unknown = || "not known".to_string();
        for row in &f.sizes {
            let (before, after, margin) = if capacity {
                (
                    row.before
                        .map_or(unknown(), |b| format!("{} per entry", grouped(b))),
                    format!("{} per entry", grouped(row.after)),
                    format!("{} fit", grouped(row.margin)),
                )
            } else {
                (
                    row.before.map_or(unknown(), grouped),
                    grouped(row.after),
                    signed(row.margin),
                )
            };
            rows.push(fixed(
                row.target.clone(),
                constraint(&row.constraint).map_or("-".to_string(), constraint_text),
                before,
                after,
                margin,
            ));
        }
    }
    table(
        &[
            "ID",
            "Use",
            "Class",
            "Location",
            "Object, encoding",
            "Constraint",
            "Target",
            "Before",
            "After",
            "Margin",
            "Status",
            "Who fixes",
        ],
        &rows,
    )
}

fn detail(f: &Finding, decisions: &Decisions) -> String {
    let mut out = format!(
        "**{}**: {}\n",
        f.id,
        f.summary.as_deref().unwrap_or("No summary.")
    );
    out.push_str(&format!("\n- Arithmetic: {}\n", f.arithmetic));
    let lines: Vec<String> = f
        .lines_to_read
        .iter()
        .map(|l| format!("`{}`", l.display()))
        .collect();
    if !lines.is_empty() {
        out.push_str(&format!("- To check, read: {}\n", lines.join(", ")));
    }
    if !f.assumptions.is_empty() {
        out.push_str("- Rests on:\n");
        for a in &f.assumptions {
            let mark = if decisions.is_confirmed(&f.id, a) {
                let by = decisions
                    .assumptions
                    .iter()
                    .find(|d| d.finding == f.id && &d.text == a && d.is_confirmed());
                by.map_or(String::new(), |d| {
                    format!(" (confirmed by {} against {})", d.by, d.source)
                })
            } else {
                String::new()
            };
            out.push_str(&format!("  - {a}{mark}\n"));
        }
    }
    if let Some(check) = decisions.check_of(&f.id) {
        let verdict = if check.agrees {
            "agrees"
        } else {
            "does not agree"
        };
        let moved = match shown_status(f, decisions) {
            Shown::Established | Shown::Withdrawn => "",
            _ => " The check does not change the status: see the assumptions",
        };
        let note = if check.note.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", check.note.trim())
        };
        out.push_str(&format!(
            "- Checked by {} on {}: {verdict}.{note}{moved}\n",
            check.reader.trim(),
            check.date.trim()
        ));
    }
    out
}

fn coverage(record: &Record, decisions: &Decisions) -> String {
    let t = &record.ledger.totals;
    let (c, withdrawn) = shown_counts(&record.findings, decisions);
    let mut findings = format!(
        "{} established · {} provisional · {} conditional · {} unresolved · {} contradictory · {} no impact found",
        c.established, c.provisional, c.conditional, c.unresolved, c.contradictory, c.no_impact_found
    );
    if withdrawn > 0 {
        findings.push_str(&format!(" · {withdrawn} withdrawn after a check"));
    }
    let tools: Vec<String> = record
        .coverage
        .tools
        .iter()
        .map(|tool| {
            let rate = match tool.miss_rate {
                Some(m) => format!(
                    "{} of {} planted cases missed{}",
                    m.missed,
                    m.planted,
                    if m.self_graded { " (self-graded)" } else { "" }
                ),
                None => "miss rate not measured".to_string(),
            };
            format!("{} {}: {rate}", tool.name, tool.version)
        })
        .collect();
    let blind: Vec<String> = record
        .coverage
        .tools
        .iter()
        .flat_map(|tool| tool.blind_spots.iter().cloned())
        .collect();
    let d = &record.tool.data_tables;
    let rows = vec![
        vec!["Revision".to_string(), format!("`{}`", record.system.revision)],
        vec!["Method".to_string(), format!("{} {}", record.method.name, record.method.version)],
        vec!["Observed sources examined".to_string(), "None: static only".to_string()],
        vec![
            "Files".to_string(),
            format!(
                "{} in scope = {} read in full + {} in part + {} searched + {} skipped + {} not examined",
                t.in_scope, t.read_full, t.read_part, t.searched, t.skipped, t.not_examined
            ),
        ],
        vec!["Findings".to_string(), findings],
        vec!["Incidental findings".to_string(), record.coverage.incidental_count.to_string()],
        vec!["Stops".to_string(), record.stops.len().to_string()],
        vec!["Tool, version, miss rate".to_string(), cell(&tools.join("; "))],
        vec!["Blind spots".to_string(), cell(&blind.join("; "))],
        vec![
            "Data tables".to_string(),
            format!(
                "sizes `{}` · classical `{}` · limits `{}` · types `{}`{}{}",
                d.pq_sizes,
                d.classical_sizes,
                d.default_limits,
                d.known_types,
                d.protocols
                    .as_ref()
                    .map_or(String::new(), |p| format!(" · protocols `{p}`")),
                d.library_limits
                    .as_ref()
                    .map_or(String::new(), |l| format!(" · library limits `{l}`"))
            ),
        ],
        vec![
            "Completeness".to_string(),
            cell(&crate::completeness_text(record)),
        ],
    ];
    table(&["Item", "Value"], &rows)
}

/// The stage 6 document.
pub fn impact_report(record: &Record, decisions: &Decisions) -> String {
    let mut out = format!("# Stage 6: Impact report: {}\n\n", record.system.name);
    out.push_str(&format!("{}\n\n", header_line(record)));
    let also = if record.target.also.is_empty() {
        String::new()
    } else {
        format!("; also {}", record.target.also.join(", "))
    };
    out.push_str(&format!(
        "Target {}{also}. Sizes from table `{}`.\n\n",
        record.target.algorithm, record.tool.data_tables.pq_sizes
    ));

    out.push_str("## Findings\n\n");
    out.push_str(&findings_table(record, decisions));
    if !record.findings.is_empty() {
        out.push_str("\n### Detail\n\n");
        for f in &record.findings {
            out.push_str(&detail(f, decisions));
            out.push('\n');
        }
    }

    out.push_str(
        "\n## Incidental findings\n\nNot about migration. Passed to the system owner.\n\n",
    );
    let rows: Vec<Vec<String>> = record
        .incidental
        .iter()
        .map(|i| {
            vec![
                i.id.clone(),
                format!("`{}`", i.location.display()),
                cell(&i.description),
            ]
        })
        .collect();
    out.push_str(&table(&["ID", "Location", "Description"], &rows));

    out.push_str("\n## Impact classes\n\n");
    let rows: Vec<Vec<String>> = record
        .impact_classes
        .iter()
        .map(|c| vec![c.class.clone(), word(&c.state), cell(&c.reason)])
        .collect();
    out.push_str(&table(&["Class", "State", "Reason"], &rows));

    out.push_str("\n## Coverage statement\n\n");
    out.push_str(&coverage(record, decisions));

    let provisional_listed = record
        .findings
        .iter()
        .filter(|f| f.status == Status::Provisional)
        .all(|f| !f.lines_to_read.is_empty());
    let conditional_listed = record
        .findings
        .iter()
        .filter(|f| f.status == Status::Conditional)
        .all(|f| !f.assumptions.is_empty());
    let classes = record.impact_classes.len() == 14
        && record
            .impact_classes
            .iter()
            .all(|c| !c.reason.trim().is_empty());
    let open = record
        .findings
        .iter()
        .filter(|f| {
            matches!(
                shown_status(f, decisions),
                Shown::Recorded(Status::Provisional) | Shown::ProvisionalAfterConfirmation
            )
        })
        .count();
    out.push_str(&format!(
        "\n## Exit criteria\n\n\
         - All fourteen classes checked, not applicable or deferred, each with a reason: {}.\n\
         - Every provisional finding lists lines to read: {}.\n\
         - Every conditional finding lists assumptions: {}.\n\
         - Provisional findings still waiting for a person's check: {open}. A check is a person's task and is recorded in `decisions.toml`.\n",
        yes_no(classes),
        yes_no(provisional_listed),
        yes_no(conditional_listed)
    ));

    let s = &decisions.signoff;
    let reviewer = s.stage_6.name.trim();
    let same = s.stage_6.is_signed()
        && [&s.stage_2, &s.stage_3]
            .iter()
            .any(|a| a.is_signed() && a.name.trim() == reviewer);
    let invalid = if same {
        " (**not valid**: the reviewer must differ from the assessor)"
    } else {
        ""
    };
    out.push_str(&format!(
        "\nSign-off (reviewer): {}{invalid}\n",
        s.stage_6.line()
    ));
    out
}
