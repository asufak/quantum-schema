//! Stage 3: the flow map.

use crate::{cell, evidence_text, header_line, some_ids, table, word, yes_no, Decisions};
use qs_calc::{grouped, operator_word, unit_word};
use qs_model::{Record, Site, Stop};

const HEADERS: &[&str] = &[
    "Site",
    "Object",
    "Action",
    "Location",
    "Encoding",
    "Per item",
    "Collection",
    "Bounded by",
    "Embedded in",
    "Constraint",
    "Fixed or bound",
    "Source",
    "Evidence",
];

/// One row per constraint of a site; a site with none has one row with an
/// empty constraint.
fn site_rows(record: &Record, site: &Site) -> Vec<Vec<String>> {
    let start = |constraint: [String; 3]| {
        let [limit, kind, source] = constraint;
        vec![
            site.id.clone(),
            match &site.subject {
                Some(subject) => format!("{} (`{}`)", word(&site.object), cell(subject)),
                None => word(&site.object),
            },
            word(&site.action),
            format!("`{}`", site.location.display()),
            word(&site.encoding),
            site.multiplicity.per_item.to_string(),
            site.multiplicity
                .collection
                .as_deref()
                .map_or("-".to_string(), cell),
            word(&site.multiplicity.bounded_by),
            site.enclosing.as_deref().map_or("-".to_string(), cell),
            limit,
            kind,
            source,
            evidence_text(&site.evidence),
        ]
    };
    let own: Vec<_> = record
        .constraints
        .iter()
        .filter(|c| c.site == site.id)
        .collect();
    if own.is_empty() {
        let dash = || "-".to_string();
        return vec![start([dash(), dash(), dash()])];
    }
    own.iter()
        .map(|c| {
            let place = match (&c.location, &c.table_row) {
                (Some(location), _) => format!(" `{}`", location.display()),
                (None, Some(row)) => {
                    let verified = if c.table_row_verified == Some(true) {
                        ""
                    } else {
                        ", unverified"
                    };
                    format!(" row `{row}`{verified}")
                }
                (None, None) => String::new(),
            };
            start([
                format!(
                    "{} {} {} ({})",
                    operator_word(c.operator),
                    grouped(c.value as i64),
                    unit_word(c.unit),
                    c.id
                ),
                word(&c.kind),
                format!("{}{place}", word(&c.source)),
            ])
        })
        .collect()
}

/// The stage 3 document.
pub fn flow_map(record: &Record, decisions: &Decisions) -> String {
    let mut out = format!(
        "# Stage 3: Flow map: {}\n\n{}\n",
        record.system.name,
        header_line(record)
    );

    for u in &record.uses {
        let rows: Vec<Vec<String>> = record
            .sites
            .iter()
            .filter(|s| s.use_id.as_deref() == Some(u.id.as_str()))
            .flat_map(|s| site_rows(record, s))
            .collect();
        if rows.is_empty() {
            continue;
        }
        out.push_str(&format!("\n## {}: {}\n\n", u.id, cell(&u.operation)));
        out.push_str(&table(HEADERS, &rows));
        // Sites reached by tracing say how they were reached.
        let traced: Vec<&Site> = record
            .sites
            .iter()
            .filter(|s| s.use_id.as_deref() == Some(u.id.as_str()) && s.basis.is_some())
            .collect();
        if !traced.is_empty() {
            out.push_str("\nReached by tracing:\n\n");
            for site in traced {
                out.push_str(&format!(
                    "- {}: {}\n",
                    site.id,
                    site.basis.as_deref().unwrap_or("")
                ));
            }
        }
    }

    let by_name: Vec<&Site> = record.sites.iter().filter(|s| s.use_id.is_none()).collect();
    out.push_str(
        "\n## Sites found by name\n\nTied to no use: nothing was traced to them. Each states what it rests on.\n\n",
    );
    let rows: Vec<Vec<String>> = by_name.iter().flat_map(|s| site_rows(record, s)).collect();
    out.push_str(&table(HEADERS, &rows));
    for site in &by_name {
        if let Some(basis) = &site.basis {
            out.push_str(&format!("- {}: {}\n", site.id, basis));
        }
    }

    out.push_str("\n## Stops\n\n");
    out.push_str(&stops_section(record));

    out.push_str("\n## Leads not tied to a cryptographic object\n\n");
    let rows: Vec<Vec<String>> = record
        .leads
        .iter()
        .map(|l| {
            vec![
                l.id.clone(),
                format!("`{}`", l.location.display()),
                format!("{} {}", grouped(l.value as i64), unit_word(l.unit)),
                cell(&l.note),
            ]
        })
        .collect();
    out.push_str(&table(&["ID", "Location", "Value", "Note"], &rows));

    // A use is covered when it has a site or a stop of its own.
    let uncovered: Vec<&str> = record
        .uses
        .iter()
        .filter(|u| {
            let id = Some(u.id.as_str());
            !record.sites.iter().any(|s| s.use_id.as_deref() == id)
                && !record.stops.iter().any(|s| s.use_id.as_deref() == id)
        })
        .map(|u| u.id.as_str())
        .collect();
    let covered = if uncovered.is_empty() {
        "yes".to_string()
    } else {
        format!(
            "no: {} of {} uses have neither ({})",
            uncovered.len(),
            record.uses.len(),
            some_ids(&uncovered)
        )
    };
    out.push_str(&format!(
        "\n## Exit criteria\n\n\
         - Every use has a flow map or a stop: {covered}.\n\
         - Every stop has a reason: {}.\n",
        yes_no(record.stops.iter().all(|s| !s.note.trim().is_empty()))
    ));
    out.push_str(&format!(
        "\nSign-off (assessor): {}\n",
        decisions.signoff.stage_3.line()
    ));
    out
}

/// A stop's reason and the file it is in.
type StopKey = (String, Option<String>);

/// As many stops of one reason in one file as this are shown as one row.
const STOPS_SHOWN_TOGETHER: usize = 4;

/// The stops, with those that stand alone first. Many stops of one
/// reason in one file are one row: on a schema of thirty migrations the
/// indexed columns passed over would otherwise bury every other stop.
/// None is dropped: the row gives every id, and the record has each one's
/// own text.
fn stops_section(record: &Record) -> String {
    let key = |s: &Stop| (word(&s.reason), s.location.as_ref().map(|l| l.file.clone()));
    let mut groups: Vec<(StopKey, Vec<&Stop>)> = Vec::new();
    for stop in &record.stops {
        let k = key(stop);
        match groups.iter_mut().find(|(other, _)| *other == k) {
            Some((_, members)) => members.push(stop),
            None => groups.push((k, vec![stop])),
        }
    }
    let together = |members: &Vec<&Stop>| {
        members.len() >= STOPS_SHOWN_TOGETHER && members[0].location.is_some()
    };
    let row = |s: &Stop| {
        vec![
            s.id.clone(),
            s.use_id.clone().unwrap_or_else(|| "-".to_string()),
            s.location
                .as_ref()
                .map_or("-".to_string(), |l| format!("`{}`", l.display())),
            word(&s.reason),
            cell(&s.note),
        ]
    };
    let mut rows: Vec<Vec<String>> = groups
        .iter()
        .filter(|(_, members)| !together(members))
        .flat_map(|(_, members)| members.iter().map(|s| row(s)))
        .collect();
    let mut collapsed = 0;
    for ((reason, file), members) in groups.iter().filter(|(_, m)| together(m)) {
        collapsed += members.len();
        let ids: Vec<&str> = members.iter().map(|s| s.id.as_str()).collect();
        let uses: Vec<String> = {
            let mut uses: Vec<String> = members.iter().filter_map(|s| s.use_id.clone()).collect();
            uses.dedup();
            uses
        };
        rows.push(vec![
            ids.join(", "),
            if uses.is_empty() {
                "-".to_string()
            } else {
                uses.join(", ")
            },
            format!("`{}`", file.as_deref().unwrap_or("-")),
            reason.clone(),
            cell(&format!(
                "{} stops for this reason in this file, each with its own text in the record. The first: {}",
                members.len(),
                members[0].note
            )),
        ]);
    }
    let mut out = String::new();
    if collapsed > 0 {
        out.push_str(&format!(
            "{} stops in all. {} of them are shown together, one row for each file with {} or more stops for one reason; they come after the others. Every stop is in the record with its own text.\n\n",
            record.stops.len(),
            collapsed,
            STOPS_SHOWN_TOGETHER
        ));
    }
    out.push_str(&table(&["ID", "Use", "Location", "Reason", "Note"], &rows));
    out
}
