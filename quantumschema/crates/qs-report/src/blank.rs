//! The decisions file as the engine first writes it: ids in, values blank.

use crate::DECISIONS_FORMAT;
use qs_model::{Record, Status};

/// A TOML string, escaped.
fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// The decisions file for a record, with nothing decided.
///
/// One block per use, one check per finding a person can move, and one
/// block per assumption of each conditional finding, with its text copied
/// so that it can be matched again.
pub fn blank_decisions(record: &Record) -> String {
    let mut out = String::new();
    out.push_str(
        "# decisions.toml: everything PQ-Trace reserves for people.\n\
         #\n\
         # Written once by the engine with the values blank. It is never overwritten.\n\
         # Fill it in, then run `quantumschema render <this directory>`.\n\
         # An empty string means \"not decided yet\" and is rendered as such.\n\n",
    );
    out.push_str(&format!("format_version = {}\n", quoted(DECISIONS_FORMAT)));
    out.push_str(&format!(
        "record_revision = {}\n",
        quoted(&record.system.revision)
    ));

    out.push_str(
        "\n# ---- stage 1: scope\n[scope]\n\
         boundary_notes = \"\"\n\
         external_parties = []\n\
         planning_year = \"\"   # Z; empty = reduced path\n\
         deadline = \"\"        # D; empty = none applies\n\
         # read_all_threshold_files = 300\n\
         # miss_rate_threshold = 0.10\n",
    );

    out.push_str("\n# ---- stages 4 and 5: one block per use\n");
    for u in &record.uses {
        out.push_str(&format!(
            "\n# {} {}: {}\n[[use]]\nid = {}\n",
            u.package.name,
            u.package.version,
            u.operation.replace('\n', " "),
            quoted(&u.id)
        ));
        out.push_str(
            "x = \"\"            # low | medium | high, or years\n\
             x_basis = \"\"\n\
             y = \"\"\n\
             y_basis = \"\"\n\
             exposure = \"\"\n\
             class = \"\"        # A | B | C | D\n\
             disposition = \"\"  # migrate | retire | isolate | delegate | redesign | await | accept\n\
             target = \"\"\n\
             candidate_target = \"\"\n\
             hybrid = \"\"\n\
             hybrid_exit = \"\"\n\
             fallback = \"\"\n\
             awaited = \"\"\n\
             watcher = \"\"\n\
             preparatory_steps = []\n\
             review_date = \"\"\n\
             reason = \"\"\n\
             approved_by = \"\"\n",
        );
    }

    out.push_str(
        "\n# ---- checks: a person who is not the originator reads the lines the finding lists.\n\
         # agrees = true moves a provisional finding to established; false withdraws it.\n\
         # A conditional finding is moved only after every one of its assumptions is confirmed.\n",
    );
    for f in &record.findings {
        if !matches!(f.status, Status::Provisional | Status::Conditional) {
            continue;
        }
        out.push_str(&format!(
            "\n[[check]]\nfinding = {}\nreader = \"\"\ndate = \"\"\nagrees = false\nnote = \"\"\n",
            quoted(&f.id)
        ));
    }

    out.push_str("\n# ---- assumptions: confirm each against a named source.\n");
    for f in &record.findings {
        for assumption in &f.assumptions {
            out.push_str(&format!(
                "\n[[assumption]]\nfinding = {}\ntext = {}\nconfirmed = false\nsource = \"\"   # document, version and section\nby = \"\"\ndate = \"\"\n",
                quoted(&f.id),
                quoted(assumption)
            ));
        }
    }

    out.push_str("\n# ---- sign-offs\n[signoff]\n");
    for (stage, role) in [
        (1, "system owner"),
        (2, "assessor"),
        (3, "assessor"),
        (4, "system owner"),
        (5, "system owner"),
        (6, "reviewer"),
    ] {
        out.push_str(&format!(
            "stage_{stage} = {{ name = \"\", role = {}, date = \"\" }}\n",
            quoted(role)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Decisions;

    fn example() -> Record {
        serde_json::from_str(include_str!("../../../spec/example/record.json")).unwrap()
    }

    #[test]
    fn the_blank_file_is_read_back_with_nothing_decided() {
        let record = example();
        let d = Decisions::parse(&blank_decisions(&record)).unwrap();
        assert_eq!(d.record_revision, record.system.revision);
        assert_eq!(d.uses.len(), record.uses.len());
        assert!(d
            .uses
            .iter()
            .all(|u| u.class.is_empty() && u.disposition.is_empty()));
        assert!(d.checks.iter().all(|c| !c.is_made()));
        assert!(d.assumptions.iter().all(|a| !a.is_confirmed()));
        assert!(!d.signoff.stage_1.is_signed());
        assert_eq!(d.signoff.stage_6.role, "reviewer");
    }

    #[test]
    fn every_assumption_is_listed_with_its_exact_text() {
        let record = example();
        let d = Decisions::parse(&blank_decisions(&record)).unwrap();
        let expected: usize = record.findings.iter().map(|f| f.assumptions.len()).sum();
        assert_eq!(d.assumptions.len(), expected);
        for f in &record.findings {
            for a in &f.assumptions {
                assert!(d
                    .assumptions
                    .iter()
                    .any(|x| x.finding == f.id && &x.text == a));
            }
        }
    }

    #[test]
    fn text_with_quotes_survives() {
        let mut record = example();
        record.findings[0].assumptions = vec!["a \"quoted\" \\ thing".to_string()];
        let d = Decisions::parse(&blank_decisions(&record)).unwrap();
        assert!(d
            .assumptions
            .iter()
            .any(|a| a.text == "a \"quoted\" \\ thing"));
    }

    #[test]
    fn the_same_record_gives_the_same_file() {
        assert_eq!(blank_decisions(&example()), blank_decisions(&example()));
    }
}
