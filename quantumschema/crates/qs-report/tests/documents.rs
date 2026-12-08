//! The four documents other than the impact report.

use qs_model::Record;
use qs_report::Decisions;

fn example() -> Record {
    serde_json::from_str(include_str!("../../../spec/example/record.json")).unwrap()
}

fn blank() -> Decisions {
    Decisions::parse(&qs_report::blank_decisions(&example())).unwrap()
}

fn filled() -> Decisions {
    Decisions::parse(include_str!("../../../spec/decisions.example.toml")).unwrap()
}

mod scope {
    use super::*;
    use qs_report::scope;

    #[test]
    fn blanks_are_marked_and_defaults_named() {
        let text = scope(&example(), &blank());
        assert!(text.contains("## Boundary\n\n**not decided**"));
        assert!(text.contains("| Planning year Z | not set: reduced path |"));
        assert!(text.contains("| Mandated deadline D | none applies |"));
        assert!(text.contains("- Boundary recorded: no."));
        assert!(text.contains("Sign-off (system owner): not yet signed"));
    }

    #[test]
    fn decisions_are_shown() {
        let text = scope(&example(), &filled());
        assert!(text.contains("The relay's own repository."));
        assert!(text.contains("| Read-everything threshold | 300 files |"));
        assert!(text.contains("| Miss-rate threshold | 0.1 |"));
        assert!(text.contains("- Boundary recorded: yes."));
    }

    #[test]
    fn every_file_left_out_is_listed_with_its_reason() {
        let record = example();
        let text = scope(&record, &blank());
        for f in &record.ledger.files {
            let left_out = matches!(
                f.examined,
                qs_model::Examined::Skipped | qs_model::Examined::NotExamined
            );
            assert_eq!(
                text.contains(&format!("- `{}`:", f.path)),
                left_out,
                "{}",
                f.path
            );
        }
    }
}

mod inventory {
    use super::*;
    use qs_report::inventory;

    #[test]
    fn every_use_has_one_row() {
        let record = example();
        let text = inventory(&record, &blank());
        for u in &record.uses {
            let rows = text
                .lines()
                .filter(|l| l.starts_with(&format!("| {} |", u.id)))
                .count();
            assert_eq!(rows, 1, "{}", u.id);
        }
        assert!(text.contains("Every use is **capable**; none is observed."));
    }

    #[test]
    fn lifetime_and_class_come_from_the_decisions() {
        let text = inventory(&example(), &filled());
        assert!(
            text.contains("| Events are stored indefinitely: high | B |"),
            "{text}"
        );
        let text = inventory(&example(), &blank());
        assert!(text.contains("| **not decided**: **not decided** | **not decided** |"));
        assert!(text.contains("- Every use has a lifetime and a class: no:"));
    }

    #[test]
    fn a_tool_without_a_measured_miss_rate_says_so() {
        let mut record = example();
        record.coverage.tools[0].miss_rate = None;
        assert!(inventory(&record, &blank()).contains("| not measured | - | - |"));
    }
}
