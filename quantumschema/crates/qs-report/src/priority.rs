//! Stages 4 and 5: priorities and dispositions.
//!
//! Everything here is a person's decision. The engine supplies only the
//! list of uses.

use crate::{cell, decided, header_line, some_ids, table, Decisions, UseDecision};
use qs_model::Record;

/// Where a class sorts: A first, blank last.
fn class_rank(class: &str) -> u8 {
    match class.trim() {
        "A" => 0,
        "B" => 1,
        "C" => 2,
        "D" => 3,
        _ => 4,
    }
}

/// Where a lifetime sorts within a class: longest first. Years are
/// compared as numbers and come before the words.
fn x_rank(x: &str) -> (u8, i64) {
    let x = x.trim();
    if let Ok(years) = x.parse::<i64>() {
        return (0, -years);
    }
    match x {
        "high" => (1, 0),
        "medium" => (1, 1),
        "low" => (1, 2),
        _ => (2, 0),
    }
}

/// What a disposition must also state, and does not.
fn missing(d: &UseDecision) -> Vec<&'static str> {
    let blank = |text: &str| text.trim().is_empty();
    let mut out = Vec::new();
    match d.disposition.trim() {
        "migrate" => {
            if blank(&d.target) {
                out.push("target");
            }
        }
        "await" => {
            if blank(&d.awaited) {
                out.push("awaited condition");
            }
            if blank(&d.watcher) {
                out.push("watcher");
            }
            if blank(&d.review_date) {
                out.push("review date");
            }
        }
        "accept" => {
            if blank(&d.reason) {
                out.push("reason");
            }
            if blank(&d.review_date) {
                out.push("review date");
            }
        }
        _ => {}
    }
    if matches!(d.disposition.trim(), "accept" | "await")
        && matches!(d.class.trim(), "A" | "B")
        && blank(&d.approved_by)
    {
        out.push("approval (required for accept or await on class A or B)");
    }
    out
}

/// The stages 4 and 5 document.
pub fn priorities(record: &Record, decisions: &Decisions) -> String {
    let mut out = format!(
        "# Stages 4 and 5: Priorities and dispositions: {}\n\n{}\n\n\
         Everything on this page comes from `decisions.toml`. The engine supplies only the list of uses.\n",
        record.system.name,
        header_line(record)
    );
    let blank = UseDecision::default();
    let mut uses: Vec<_> = record
        .uses
        .iter()
        .map(|u| (u, decisions.for_use(&u.id).unwrap_or(&blank)))
        .collect();
    // Stable: uses with equal class and lifetime stay in record order.
    uses.sort_by_key(|(_, d)| (class_rank(&d.class), x_rank(&d.x)));

    out.push_str("\n## Stage 4: Priority register\n\n");
    let rows: Vec<Vec<String>> = uses
        .iter()
        .map(|(u, d)| {
            vec![
                u.id.clone(),
                cell(&u.operation),
                decided(&d.x),
                decided(&d.x_basis),
                decided(&d.y),
                decided(&d.y_basis),
                decided(&d.exposure),
                decided(&d.class),
            ]
        })
        .collect();
    out.push_str(&table(
        &["ID", "Use", "X", "Basis", "Y", "Basis", "Exposure", "Class"],
        &rows,
    ));
    out.push_str("\nOrdered by class, then by X, longest first. Undecided uses come last.\n");

    out.push_str("\n## Stage 5: Disposition register\n\n");
    let or_dash = |text: &str| {
        if text.trim().is_empty() {
            "-".to_string()
        } else {
            cell(text)
        }
    };
    let rows: Vec<Vec<String>> = uses
        .iter()
        .map(|(u, d)| {
            let target = if d.target.trim().is_empty() && !d.candidate_target.trim().is_empty() {
                format!("{} (candidate)", cell(&d.candidate_target))
            } else {
                or_dash(&d.target)
            };
            let awaited = match (d.awaited.trim(), d.watcher.trim()) {
                ("", "") => "-".to_string(),
                (a, "") => format!("{}; watcher {}", cell(a), crate::NOT_DECIDED),
                (a, w) => format!("{}; watcher {}", cell(a), cell(w)),
            };
            vec![
                u.id.clone(),
                decided(&d.disposition),
                target,
                or_dash(&d.hybrid),
                or_dash(&d.fallback),
                awaited,
                if d.preparatory_steps.is_empty() {
                    "-".to_string()
                } else {
                    cell(&d.preparatory_steps.join(", "))
                },
                or_dash(&d.review_date),
                or_dash(&d.approved_by),
            ]
        })
        .collect();
    out.push_str(&table(
        &[
            "ID",
            "Disposition",
            "Target or candidate",
            "Hybrid",
            "Fallback",
            "Awaited condition and watcher",
            "Preparatory steps",
            "Review date",
            "Approved by",
        ],
        &rows,
    ));

    out.push_str("\n## Not decided\n\n");
    let undecided: Vec<&str> = uses
        .iter()
        .filter(|(_, d)| d.class.trim().is_empty() || d.disposition.trim().is_empty())
        .map(|(u, _)| u.id.as_str())
        .collect();
    if undecided.is_empty() {
        out.push_str("Every use has a class and a disposition.\n");
    } else {
        out.push_str(&format!(
            "{} of {} uses have no class or no disposition: {}.\n",
            undecided.len(),
            record.uses.len(),
            some_ids(&undecided)
        ));
    }
    let incomplete: Vec<String> = uses
        .iter()
        .filter_map(|(u, d)| {
            let gaps = missing(d);
            (!gaps.is_empty()).then(|| {
                format!(
                    "- {}: {} needs {}\n",
                    u.id,
                    d.disposition.trim(),
                    gaps.join(", ")
                )
            })
        })
        .collect();
    if !incomplete.is_empty() {
        out.push_str("\nDispositions that are not complete:\n\n");
        out.push_str(&incomplete.concat());
    }

    out.push_str(&format!(
        "\nSign-off stage 4 (system owner): {}\n\nSign-off stage 5 (system owner): {}\n",
        decisions.signoff.stage_4.line(),
        decisions.signoff.stage_5.line()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_sort_a_first_and_blank_last() {
        let mut classes = vec!["", "C", "A", "D", "B"];
        classes.sort_by_key(|c| class_rank(c));
        assert_eq!(classes, ["A", "B", "C", "D", ""]);
    }

    #[test]
    fn longer_lifetimes_sort_first() {
        let mut xs = vec!["low", "", "5", "high", "30", "medium"];
        xs.sort_by_key(|x| x_rank(x));
        assert_eq!(xs, ["30", "5", "high", "medium", "low", ""]);
    }

    #[test]
    fn await_on_class_b_needs_watcher_date_and_approval() {
        let d = UseDecision {
            class: "B".into(),
            disposition: "await".into(),
            awaited: "a specification".into(),
            ..UseDecision::default()
        };
        assert_eq!(
            missing(&d),
            [
                "watcher",
                "review date",
                "approval (required for accept or await on class A or B)"
            ]
        );
        let d = UseDecision {
            class: "C".into(),
            disposition: "retire".into(),
            ..d
        };
        assert!(missing(&d).is_empty());
    }
}
