//! The method's ten artefacts, written from the state.
//!
//! Each document says under its title what the result may be called,
//! who carried it out, and whether the stage is signed; then what is
//! recorded; then what is still owed and the questions left open. What
//! an assistant recorded and what a person decided are told apart on
//! every entry.

use crate::args::{self, today, Answer};
use crate::asking::open_questions;
use crate::gate::{
    finding_status, level, overtaken_by, owes, planned_steps, state_of, uses_in_order, From, State,
};
use crate::limits::broken;
use crate::method::{self, Scope, METHOD};
use crate::state::{Entry, Work};
use crate::urgency::urgency;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fmt::Write;

/// File name and stage of each document.
pub const DOCUMENTS: &[(&str, u8)] = &[
    ("01-scope.md", 1),
    ("02-inventory.md", 2),
    ("03-flow-map.md", 3),
    ("04-priority-register.md", 4),
    ("05-disposition-register.md", 5),
    ("06-impact-report.md", 6),
    ("07-migration-plan.md", 7),
    ("08-change-log.md", 8),
    ("09-validation-record.md", 9),
    ("10-sustainment-record.md", 10),
];

/// Text from an entry, safe to put in a line or a cell: on one line, and
/// nothing in it read as markup. It may quote the examined system.
fn plain(text: &str) -> String {
    let mut out = String::new();
    for c in text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
    {
        if matches!(c, '\\' | '|' | '<' | '>' | '*' | '`' | '[' | ']' | '#') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => plain(text),
        Value::Null => "—".to_string(),
        other => other.to_string(),
    }
}

fn line(out: &mut String, text: impl AsRef<str>) {
    out.push_str(text.as_ref());
    out.push('\n');
}

/// One entry, with every field it was given.
fn entry_block(out: &mut String, work: &Work, entry: &Entry) {
    let _ = writeln!(out, "**{}** ({})", entry.id, entry.kind.replace('_', " "));
    line(out, "");
    let Some(kind) = method::kind(&entry.kind) else {
        return;
    };
    for field in kind.fields {
        if let Some(value) = entry.fields.get(field.name) {
            let _ = writeln!(out, "- {}: {}", field.name.replace('_', " "), shown(value));
        }
    }
    if matches!(entry.kind.as_str(), "impact") {
        let _ = writeln!(out, "- status: {}", finding_status(work, entry));
        if let Some(corrected) = overtaken_by(work, entry) {
            let _ = writeln!(
                out,
                "- a challenge changed it: {} holds in its place",
                corrected.id
            );
        }
    }
    let _ = writeln!(out, "- basis: {}", plain(&entry.evidence()));
    if !entry.cites.is_empty() {
        let places: Vec<String> = entry.cites.iter().map(|c| plain(&c.display())).collect();
        let _ = writeln!(out, "- lines: {}", places.join(", "));
    }
    line(out, "");
}

/// Entries of these kinds for the system or a use; whether any was there.
fn blocks(out: &mut String, work: &Work, stage: u8, use_id: Option<&str>, except: &[&str]) -> bool {
    let entries: Vec<&Entry> = work
        .state
        .live()
        .filter(|entry| {
            entry.stage == stage
                && entry.use_id.as_deref() == use_id
                && entry.kind != "question"
                && !except.contains(&entry.kind.as_str())
        })
        .collect();
    for entry in &entries {
        entry_block(out, work, entry);
    }
    !entries.is_empty()
}

fn heading(out: &mut String, work: &Work, stage: u8) {
    let Some(row) = method::stage(stage) else {
        return;
    };
    let name = work
        .state
        .of("system", None)
        .next()
        .map_or("the system (not yet named)".to_string(), |entry| {
            plain(entry.text("name"))
        });
    let _ = writeln!(out, "# {}: {name}\n", row.artefact);
    let _ = writeln!(out, "**{}.**\n", level(work).1);
    let _ = writeln!(
        out,
        "{METHOD}, stage {stage} ({}) · revision {} · {} files, boundary hash `{}` · carried out by an AI assistant{} · written {}\n",
        row.name,
        work.state.revision.as_deref().unwrap_or("not known: the files are not in a git work tree"),
        work.state.files,
        work.state.boundary_sha256.get(..16).unwrap_or(""),
        work.state.client.as_deref().map_or(String::new(), |client| format!(" ({})", plain(client))),
        today(),
    );
    line(out, "This document describes where a system's cryptography is weak. Protect it as sensitive information (method 4.5). An entry marked E3 is the assistant's assertion until a person has read the lines it cites; a decision is recorded as the assistant was told it.\n");
}

/// The state and the signatures of the stage, and what it still owes.
fn standing(out: &mut String, work: &Work, stage: u8) {
    line(out, "## Standing and sign-off\n");
    let Some(row) = method::stage(stage) else {
        return;
    };
    let signers: Vec<&str> = row.signs.iter().map(|role| role.title()).collect();
    let _ = writeln!(out, "Signed by: {}.\n", signers.join(" and "));
    let mut parts: Vec<(Option<&str>, Option<&str>)> = Vec::new();
    if matches!(stage, 1 | 2 | 7 | 10) {
        parts.push((None, None));
    }
    if method::kinds_of(stage).any(|kind| kind.scope != Scope::System) {
        for entry in uses_in_order(work) {
            if matches!(stage, 8 | 9) {
                parts.extend(
                    planned_steps(work, &entry.id)
                        .into_iter()
                        .map(|step| (Some(entry.id.as_str()), Some(step))),
                );
            } else {
                parts.push((Some(entry.id.as_str()), None));
            }
        }
    }
    if parts.is_empty() {
        line(out, "Nothing has reached this stage.\n");
    } else {
        line(out, "| For | State | Signatures |\n|---|---|---|");
    }
    let mut owed_lines = Vec::new();
    for (use_id, step) in parts {
        let what = match (use_id, step) {
            (Some(id), Some(step)) => format!("{id}, {step}"),
            (Some(id), None) => id.to_string(),
            _ => "the system".to_string(),
        };
        let state = state_of(work, stage, use_id, step);
        let signatures: Vec<String> = work
            .state
            .signed
            .iter()
            .filter(|s| {
                s.stage == stage
                    && s.use_id.as_deref() == use_id
                    && s.rollout_step.as_deref() == step
            })
            .map(|s| {
                format!(
                    "{} ({}), {}{}",
                    plain(&s.name),
                    s.role.replace('_', " "),
                    s.on,
                    if s.lapsed {
                        ", lapsed: something was recorded since"
                    } else {
                        ""
                    }
                )
            })
            .collect();
        let _ = writeln!(
            out,
            "| {what} | {} | {} |",
            state.word().replace('_', " "),
            if signatures.is_empty() {
                "unsigned".to_string()
            } else {
                signatures.join("; ")
            }
        );
        if let State::Open | State::Awaiting = state {
            for owed in owes(work, stage, use_id, step) {
                let from = if owed.from == From::Person {
                    "a person"
                } else {
                    "the assistant"
                };
                owed_lines.push(format!("- {what}, from {from}: {}", plain(&owed.what)));
            }
        }
    }
    line(out, "");
    if !owed_lines.is_empty() {
        line(out, "Still owed:\n");
        for owed in owed_lines {
            line(out, owed);
        }
        line(out, "");
    }
    let questions: Vec<&Entry> = open_questions(work)
        .into_iter()
        .filter(|q| q.stage == stage)
        .collect();
    if !questions.is_empty() {
        line(out, "## Questions for a person\n");
        for q in questions {
            let _ = writeln!(
                out,
                "- **{}**{}: {} Found: {}{}{}",
                q.id,
                q.use_id
                    .as_deref()
                    .map_or(String::new(), |id| format!(" ({id})")),
                plain(q.text("question")),
                plain(q.text("found")),
                if q.text("proposal").is_empty() {
                    String::new()
                } else {
                    format!(" The assistant proposes: {}", plain(q.text("proposal")))
                },
                if q.is("asked", "yes") {
                    " Asked, and not answered yet."
                } else {
                    ""
                }
            );
        }
        line(out, "");
    }
}

fn each_use(out: &mut String, work: &Work, stage: u8, except: &[&str]) {
    let uses = uses_in_order(work);
    if uses.is_empty() {
        line(out, "No use of cryptography is recorded.\n");
    }
    for entry in uses {
        let _ = writeln!(
            out,
            "## {}: {} ({})\n",
            entry.id,
            plain(entry.text("algorithm")),
            entry.text("role").replace('_', " ")
        );
        if stage >= 3 && !work.state.is_traced(&entry.id) {
            line(
                out,
                "Class D: not traced or migrated. Its strength is to be checked against policy.\n",
            );
            continue;
        }
        if !blocks(out, work, stage, Some(&entry.id), except) {
            line(out, "Nothing recorded.\n");
        }
    }
}

fn inventory(out: &mut String, work: &Work) {
    let uses = uses_in_order(work);
    if !uses.is_empty() {
        line(out, "## Uses\n\n| Use | Algorithm | Role | Side | Negotiated | Protects | For | Class | Rests on |\n|---|---|---|---|---|---|---|---|---|");
        for u in &uses {
            let rung = if u.text("rung").is_empty() {
                "source_code"
            } else {
                u.text("rung")
            };
            let observed = matches!(rung, "measured_exchange" | "peer_advertised");
            let _ = writeln!(
                out,
                "| {} | {} {} | {} | {} | {} | {} | {} | {} | {} ({}) |",
                u.id,
                plain(u.text("algorithm")),
                plain(u.text("parameters")),
                u.text("role").replace('_', " "),
                u.text("side"),
                u.text("negotiated"),
                plain(u.text("protects")),
                plain(u.text("protected_for")),
                work.state.class_of(&u.id),
                rung.replace('_', " "),
                if observed { "observed" } else { "capable" },
            );
        }
        line(out, "");
        for u in uses {
            entry_block(out, work, u);
        }
    }
    line(out, "## Sources, packages and completeness\n");
    if !blocks(out, work, 2, None, &["use"]) {
        line(out, "Nothing recorded.\n");
    }
}

fn priorities(out: &mut String, work: &Work) {
    let mut rows: Vec<(&Entry, &Entry)> = uses_in_order(work)
        .into_iter()
        .filter_map(|u| {
            work.state
                .of("priority", Some(&u.id))
                .next()
                .map(|p| (u, p))
        })
        .collect();
    if !rows.is_empty() {
        let level = |p: &Entry, name: &str| match p.text(&format!("{name}_level")) {
            "low" => 1,
            "medium" => 2,
            "high" => 3,
            _ => p.number(&format!("{name}_years")).unwrap_or(0),
        };
        // Planning order: the longest X + Y first.
        rows.sort_by_key(|(_, p)| std::cmp::Reverse(level(p, "x").saturating_add(level(p, "y"))));
        line(out, "## Planning order\n\nLongest X + Y first: these need the earliest start. The execution order, low-risk pilots first, is set in the plan.\n\n| Use | Class | X | Y | Urgent | Tests |\n|---|---|---|---|---|---|");
        for (u, p) in &rows {
            let of = |name: &str| match p.number(&format!("{name}_years")) {
                Some(years) => format!("{years} years"),
                None => p.text(&format!("{name}_level")).to_string(),
            };
            let tested = urgency(work, &u.id, &today());
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} |",
                u.id,
                p.text("class"),
                of("x"),
                of("y"),
                match tested.as_ref().and_then(|t| t.urgent) {
                    Some(true) => "yes",
                    Some(false) => "no",
                    None => "not tested",
                },
                tested.map_or(String::new(), |t| plain(&t.tests.join("; "))),
            );
        }
        line(out, "");
    }
    each_use(out, work, 4, &[]);
}

/// The size findings again, by the limit they break.
fn limits_that_break(out: &mut String, work: &Work) {
    let groups = broken(work);
    if groups.is_empty() {
        return;
    }
    let findings: usize = groups.iter().map(|group| group.findings.len()).sum();
    line(out, "## Limits that break\n");
    let _ = writeln!(
        out,
        "{findings} size finding{} on {} limit{}. Findings are put together when they break the same limit in the same place; the sums are further down. One limit is not always one change: every place that depends on it has to follow. Impacts that are not a matter of size are not in this list.\n",
        if findings == 1 { " rests" } else { "s rest" },
        groups.len(),
        if groups.len() == 1 { "" } else { "s" },
    );
    for (n, group) in groups.iter().enumerate() {
        let places: Vec<String> = group.places().iter().map(|place| plain(place)).collect();
        let _ = writeln!(
            out,
            "{}. **{}** ({}), broken by: {}. Furthest off: {}.{} Uses: {}. Findings: {}.",
            n + 1,
            group.limit(),
            if places.is_empty() {
                "no lines cited".to_string()
            } else {
                places.join(", ")
            },
            group.objects().join(", "),
            plain(group.worst()),
            match group.seed_fits() {
                Some(true) => " A private key kept as its seed would satisfy it.",
                Some(false) => " A private key kept as its seed would not satisfy it either.",
                None => "",
            },
            group.uses().join(", "),
            group.ids().join(", "),
        );
    }
    line(out, "");
}

fn findings(out: &mut String, work: &Work) {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for entry in work
        .state
        .live()
        .filter(|e| matches!(e.kind.as_str(), "size_finding" | "impact"))
    {
        *counts.entry(finding_status(work, entry)).or_default() += 1;
    }
    line(out, "## Results by status\n");
    if counts.is_empty() {
        line(out, "No impact class has been checked yet.\n");
    } else {
        for (status, n) in &counts {
            let _ = writeln!(out, "- {status}: {n}");
        }
        line(out, "\nNothing is Established: an assessment by an AI agent alone can reach Provisional and no further (method 4.2).\n");
    }
    limits_that_break(out, work);
    for u in uses_in_order(work) {
        let sizes: Vec<&Entry> = work.state.of("size_finding", Some(&u.id)).collect();
        if sizes.is_empty() {
            continue;
        }
        let _ = writeln!(out, "## {}: sizes against limits\n", u.id);
        for f in sizes {
            let Some(c) = &f.computed else { continue };
            let _ = writeln!(
                out,
                "**{}** {}, {}: {}\n",
                f.id,
                f.text("class"),
                finding_status(work, f),
                match c["result"].as_str() {
                    _ if overtaken_by(work, f).is_some() => "see the corrected finding",
                    Some("violated") => "**the object does not satisfy the limit**",
                    Some("fits") => "the object satisfies the limit",
                    _ => "could not be computed",
                }
            );
            if let Some(corrected) = overtaken_by(work, f) {
                let _ = writeln!(
                    out,
                    "- a challenge changed it: {} holds in its place",
                    corrected.id
                );
            }
            if let Some(sum) = c["arithmetic"].as_str() {
                let _ = writeln!(out, "- {}", plain(sum));
                let _ = writeln!(
                    out,
                    "- before: {} ({})",
                    shown(&c["size_before"]),
                    shown(&c["size_before_is"])
                );
            }
            if let Some(sum) = c["as_seed"]["arithmetic"].as_str() {
                let _ = writeln!(
                    out,
                    "- if the key is kept as its seed instead: {}; it {} the limit",
                    plain(sum),
                    if c["as_seed"]["fits"] == true {
                        "satisfies"
                    } else {
                        "does not satisfy"
                    }
                );
            }
            if let Some(when) = c["condition"].as_str() {
                let _ = writeln!(out, "- the limit applies when: {}", plain(when));
            }
            if let Some(missing) = c["missing"].as_str() {
                let _ = writeln!(out, "- missing: {}", plain(missing));
            }
            for a in c["assumptions"].as_array().into_iter().flatten() {
                let _ = writeln!(out, "- assumes: {}", shown(a));
            }
            let lines: Vec<String> = c["lines_to_read"]
                .as_array()
                .into_iter()
                .flatten()
                .map(shown)
                .collect();
            let _ = writeln!(
                out,
                "- a person must read: {}",
                if lines.is_empty() {
                    "no lines are cited".to_string()
                } else {
                    lines.join(", ")
                }
            );
            let _ = writeln!(
                out,
                "- rests on step {} and constraint {}; to be fixed by: {}\n",
                f.text("step"),
                f.text("constraint"),
                f.text("party").replace('_', " ")
            );
        }
    }
    each_use(out, work, 6, &["size_finding", "incidental"]);
    line(out, "## Incidental findings\n");
    let incidental: Vec<&Entry> = work.state.of_kind("incidental").collect();
    if incidental.is_empty() {
        line(out, "None recorded.\n");
    }
    for entry in incidental {
        entry_block(out, work, entry);
    }
    coverage(out, work);
}

/// The coverage statement (method 4.4).
fn coverage(out: &mut String, work: &Work) {
    let state = &work.state;
    let t = work.builder.snapshot().totals;
    line(out, "## Coverage statement\n");
    let _ = writeln!(
        out,
        "- Files: {} in scope = {} read in full + {} read in part + {} searched only + {} skipped + {} not examined. \"Read\" means served to the assistant; it does not show that they were understood.",
        t.in_scope, t.read_full, t.read_part, t.searched, t.skipped, t.not_examined
    );
    let of = |answer: &str| -> Vec<String> {
        state
            .of("asset_source", None)
            .filter(|e| e.is("examined", answer))
            .map(|e| e.text("source").replace('_', " "))
            .collect()
    };
    let unmarked: Vec<String> = method::ASSET_SOURCES
        .iter()
        .filter(|s| !state.of("asset_source", None).any(|e| e.is("source", s)))
        .map(|s| s.replace('_', " "))
        .collect();
    for (label, list) in [
        ("examined", of("yes")),
        ("not examined", of("no")),
        ("not yet marked", unmarked),
    ] {
        let _ = writeln!(
            out,
            "- Asset sources {label}: {}",
            if list.is_empty() {
                "none".to_string()
            } else {
                list.join(", ")
            }
        );
    }
    for u in uses_in_order(work)
        .into_iter()
        .filter(|u| state.is_traced(&u.id))
    {
        let unchecked: Vec<&str> = method::IMPACT_CLASSES
            .iter()
            .filter(|class| {
                !state.live().any(|e| {
                    e.stage == 6 && e.use_id.as_deref() == Some(&u.id) && e.is("class", class)
                })
            })
            .copied()
            .collect();
        let _ = writeln!(
            out,
            "- Impact classes not checked for {}: {}",
            u.id,
            if unchecked.is_empty() {
                "none".to_string()
            } else {
                unchecked.join(", ")
            }
        );
    }
    for entry in state
        .of("component", None)
        .filter(|e| e.is("boundary", "outside"))
    {
        let _ = writeln!(
            out,
            "- Outside the boundary: {} ({})",
            plain(entry.text("name")),
            plain(entry.text("reason"))
        );
    }
    match state.of("completeness_estimate", None).next() {
        Some(e) => {
            let _ = writeln!(
                out,
                "- Inventory completeness: {} Basis: {}",
                plain(e.text("estimate")),
                plain(e.text("basis"))
            );
        }
        None => line(out, "- Inventory completeness: not estimated"),
    }
    let stops = state.of_kind("stop").count();
    let _ = writeln!(out, "- Stops, where a path could not be followed: {stops}");
    let _ = writeln!(
        out,
        "- Tool: quantumschema method server {}, size table {}, limit table {}. It serves files, checks citations and does sums; it finds nothing by itself. Blind spots: whatever the assistant did not look for or misread. Miss rate: none was measured (no planted controls, method 4.7).\n",
        env!("CARGO_PKG_VERSION"),
        qs_data::pq_sizes().version,
        qs_data::default_limits().version
    );
}

/// Posture (method 7.2), from the steps whose validation is signed.
pub fn posture(work: &Work, use_id: &str) -> u8 {
    let passed = |step: &str| crate::gate::is_signed(work, 9, Some(use_id), Some(step));
    if !["R0", "R1", "R2"].iter().all(|step| passed(step)) {
        return 0;
    }
    1 + ["R3", "R4", "R5", "R6", "R7"]
        .iter()
        .take_while(|step| passed(step))
        .count() as u8
}

/// One document.
pub fn document(work: &Work, stage: u8) -> String {
    let mut out = String::new();
    heading(&mut out, work, stage);
    match stage {
        1 | 10 => {
            line(&mut out, "## Recorded\n");
            if !blocks(&mut out, work, stage, None, &[]) {
                line(&mut out, "Nothing recorded.\n");
            }
        }
        2 => inventory(&mut out, work),
        4 => priorities(&mut out, work),
        5 => {
            line(&mut out, "A working assumption is not a disposition: it only lets impact analysis go on until a person decides.\n");
            each_use(&mut out, work, 5, &[]);
        }
        6 => findings(&mut out, work),
        7 => {
            each_use(&mut out, work, 7, &[]);
            line(&mut out, "## For the system\n");
            if !blocks(&mut out, work, 7, None, &[]) {
                line(&mut out, "Nothing recorded.\n");
            }
        }
        _ => each_use(&mut out, work, stage, &[]),
    }
    if stage == 9 {
        line(&mut out, "## Posture\n\nCounted from rollout steps whose validation is signed. 0 is classical, 6 is retired; R0 to R2 together give 1 (method 7.2).\n");
        for u in uses_in_order(work)
            .into_iter()
            .filter(|u| work.state.is_traced(&u.id))
        {
            let _ = writeln!(out, "- {}: {}", u.id, posture(work, &u.id));
        }
        line(&mut out, "");
    }
    standing(&mut out, work, stage);
    while out.ends_with("\n\n") {
        out.pop();
    }
    out
}

/// Writes every document to the output directory, over the last ones.
pub fn write_artefacts(work: &mut Work, arguments: &Map<String, Value>) -> Answer {
    args::check_names("write_artefacts", &[], &[], arguments)?;
    let Some(out) = work.out() else {
        return Err(
            "this assessment has no output directory; start the server with --out".to_string(),
        );
    };
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut written = Vec::new();
    for (name, stage) in DOCUMENTS {
        let file = out.join(name);
        std::fs::write(&file, document(work, *stage))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        written.push(file.display().to_string());
    }
    Ok(json!({
        "written": written,
        "result": level(work).1,
        "limits_that_break": broken(work).iter().map(|group| group.said()).collect::<Vec<_>>(),
        "tell_the_user": "Which limits break, from limits_that_break: every one of them, counted as limits and not as findings. Then the impacts that are not a matter of size, what could not be determined, where the documents are, what the result may be called, how many questions are open, and which stages await a signature. Then ask only what method_status gives under ask_now.",
    }))
}
