//! All five documents from one record and one decisions file.

use crate::{flow_map, impact_report, inventory, priorities, scope, Decisions};
use qs_model::Record;

/// File names of the documents, in stage order.
pub const DOCUMENTS: [&str; 5] = [
    "01-scope.md",
    "02-inventory.md",
    "03-flow-map.md",
    "04-05-priority-and-disposition.md",
    "06-impact-report.md",
];

/// What is wrong with a decisions file for this record, if anything.
///
/// Decisions made about one revision say nothing about another, and a
/// decision about an id the record does not have is a mistake to be fixed,
/// not ignored.
pub fn check_decisions(record: &Record, decisions: &Decisions) -> Vec<String> {
    let mut problems = Vec::new();
    if decisions.record_revision != record.system.revision {
        problems.push(format!(
            "decisions were made about revision {}, but the record is of revision {}",
            decisions.record_revision, record.system.revision
        ));
        return problems;
    }
    for u in &decisions.uses {
        if !record.uses.iter().any(|r| r.id == u.id) {
            problems.push(format!("[[use]] {:?}: the record has no such use", u.id));
        }
    }
    for (index, u) in decisions.uses.iter().enumerate() {
        if decisions.uses[..index].iter().any(|other| other.id == u.id) {
            problems.push(format!("[[use]] {:?} appears more than once", u.id));
        }
    }
    let finding = |id: &str| record.findings.iter().find(|f| f.id == id);
    for c in &decisions.checks {
        if finding(&c.finding).is_none() {
            problems.push(format!(
                "[[check]] {:?}: the record has no such finding",
                c.finding
            ));
        }
    }
    for a in &decisions.assumptions {
        match finding(&a.finding) {
            None => problems.push(format!(
                "[[assumption]] {:?}: the record has no such finding",
                a.finding
            )),
            Some(f) if !f.assumptions.contains(&a.text) => problems.push(format!(
                "[[assumption]] for {}: the finding has no assumption with this text: {:?}",
                a.finding, a.text
            )),
            Some(_) => {}
        }
    }
    problems
}

/// The five documents as (file name, text), or the reasons they cannot be
/// rendered.
pub fn render_all(
    record: &Record,
    decisions: &Decisions,
) -> Result<Vec<(&'static str, String)>, Vec<String>> {
    let problems = check_decisions(record, decisions);
    if !problems.is_empty() {
        return Err(problems);
    }
    let texts = [
        scope(record, decisions),
        inventory(record, decisions),
        flow_map(record, decisions),
        priorities(record, decisions),
        impact_report(record, decisions),
    ];
    Ok(DOCUMENTS.into_iter().zip(texts).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blank_decisions;

    fn example() -> Record {
        serde_json::from_str(include_str!("../../../spec/example/record.json")).unwrap()
    }

    fn with(extra: &str) -> Decisions {
        Decisions::parse(&format!("{}{extra}", blank_decisions(&example()))).unwrap()
    }

    #[test]
    fn five_documents_each_ending_with_a_sign_off() {
        let record = example();
        let rendered = render_all(&record, &with("")).unwrap();
        assert_eq!(
            rendered.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            DOCUMENTS
        );
        for (name, text) in &rendered {
            assert!(text.starts_with("# Stage"), "{name}");
            assert!(text.contains(&record.system.revision), "{name}");
            let last = text.trim_end().lines().last().unwrap();
            assert!(last.starts_with("Sign-off"), "{name}: {last}");
            assert!(text.ends_with('\n'));
        }
    }

    #[test]
    fn decisions_about_another_revision_are_refused() {
        let mut d = with("");
        d.record_revision = "0000".into();
        let problems = render_all(&example(), &d).unwrap_err();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("0000"));
    }

    #[test]
    fn decisions_about_ids_the_record_lacks_are_refused() {
        let mut d = with("");
        d.uses.push(crate::UseDecision {
            id: "U-999".into(),
            ..Default::default()
        });
        d.checks.push(crate::Check {
            finding: "F-999".into(),
            ..Default::default()
        });
        let problems = check_decisions(&example(), &d);
        assert!(problems.iter().any(|p| p.contains("U-999")));
        assert!(problems.iter().any(|p| p.contains("F-999")));
    }

    #[test]
    fn an_assumption_whose_text_was_altered_is_refused() {
        let record = example();
        let mut d = with("");
        d.assumptions[0].text.push_str(" (edited)");
        let problems = check_decisions(&record, &d);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("no assumption with this text"));
    }

    #[test]
    fn a_use_decided_twice_is_refused() {
        let mut d = with("");
        let again = d.uses[0].clone();
        d.uses.push(again);
        assert!(check_decisions(&example(), &d)
            .iter()
            .any(|p| p.contains("more than once")));
    }

    #[test]
    fn rendering_twice_gives_the_same_text() {
        let record = example();
        assert_eq!(
            render_all(&record, &with("")),
            render_all(&record, &with(""))
        );
    }
}
