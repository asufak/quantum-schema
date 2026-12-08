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
    fn the_miss_rate_is_compared_with_the_threshold() {
        let mut record = example();
        record.coverage.tools[0].miss_rate = Some(qs_model::MissRate {
            planted: 12,
            missed: 5,
            self_graded: true,
        });
        let text = inventory(&record, &filled());
        assert!(
            text.contains("- Miss rate within the threshold: no against a threshold of 0.10"),
            "{text}"
        );
        assert!(text.contains("5 of 12 missed (0.42), self-graded"));
        record.coverage.tools[0].miss_rate = Some(qs_model::MissRate {
            planted: 20,
            missed: 1,
            self_graded: false,
        });
        let text = inventory(&record, &filled());
        assert!(text.contains("- Miss rate within the threshold: yes against"));
        record.coverage.tools[0].miss_rate = None;
        assert!(inventory(&record, &filled()).contains("threshold: no against"));
        assert!(inventory(&record, &blank()).contains("threshold: not decided"));
    }

    #[test]
    fn a_tool_without_a_measured_miss_rate_says_so() {
        let mut record = example();
        record.coverage.tools[0].miss_rate = None;
        assert!(inventory(&record, &blank()).contains("| not measured | - | - |"));
    }
}

mod flow_map {
    use super::*;
    use qs_report::flow_map;

    #[test]
    fn every_site_appears_once_per_constraint() {
        let record = example();
        let text = flow_map(&record, &blank());
        for s in &record.sites {
            let constraints = record.constraints.iter().filter(|c| c.site == s.id).count();
            let rows = text
                .lines()
                .filter(|l| l.starts_with(&format!("| {} |", s.id)))
                .count();
            assert_eq!(rows, constraints.max(1), "{}", s.id);
        }
    }

    #[test]
    fn a_traced_site_says_how_it_was_reached_under_its_use() {
        let mut record = example();
        let mut site = record.sites[0].clone();
        assert!(site.use_id.is_some());
        site.id = "S-98".into();
        site.basis = Some("Field pubkey of Event is what S-1 parses".into());
        record.sites.push(site);
        let text = flow_map(&record, &blank());
        let (head, _) = text.split_once("## Sites found by name").unwrap();
        assert!(head.contains("Reached by tracing:"));
        assert!(head.contains("- S-98: Field pubkey of Event is what S-1 parses"));
    }

    #[test]
    fn sites_found_by_name_are_set_apart_with_their_basis() {
        let mut record = example();
        let mut site = record.sites[0].clone();
        site.id = "S-99".into();
        site.use_id = None;
        site.basis = Some("Column pubkey: taken to hold a public key by its name".into());
        record.sites.push(site);
        let text = flow_map(&record, &blank());
        let (_, tail) = text.split_once("## Sites found by name").unwrap();
        assert!(tail.contains("| S-99 |"));
        assert!(tail.contains("- S-99: Column pubkey: taken to hold a public key by its name"));
    }

    #[test]
    fn stops_and_leads_are_listed() {
        let record = example();
        let text = flow_map(&record, &blank());
        for s in &record.stops {
            assert!(text.contains(&format!("| {} |", s.id)));
        }
        for l in &record.leads {
            assert!(text.contains(&format!("| {} |", l.id)));
        }
    }

    /// Many stops of one reason in one file are one row that names
    /// every id; a stop that stands alone keeps its own row and comes
    /// first.
    #[test]
    fn many_stops_for_one_reason_in_one_file_are_one_row() {
        let mut record = example();
        let mut alone = record.stops[0].clone();
        let mut template = alone.clone();
        template.use_id = None;
        template.reason = qs_model::StopReason::NotAttempted;
        template.location.as_mut().unwrap().file = "migrations/V1__init.sql".into();
        record.stops.clear();
        for n in 1..=5 {
            let mut stop = template.clone();
            stop.id = format!("T-{n}");
            stop.note = format!("column c{n} is indexed and was not traced");
            record.stops.push(stop);
        }
        alone.id = "T-6".into();
        alone.note = "the one that stands alone".into();
        record.stops.push(alone);

        let text = flow_map(&record, &blank());
        let (_, tail) = text.split_once("## Stops").unwrap();
        let (section, _) = tail.split_once("\n## ").unwrap();
        assert!(
            section.contains("6 stops in all. 5 of them are shown together"),
            "{section}"
        );
        let rows: Vec<&str> = section.lines().filter(|l| l.starts_with("| T-")).collect();
        assert_eq!(rows.len(), 2, "{section}");
        assert!(rows[0].starts_with("| T-6 |") && rows[0].contains("stands alone"));
        assert!(
            rows[1].starts_with("| T-1, T-2, T-3, T-4, T-5 |"),
            "{}",
            rows[1]
        );
        assert!(rows[1].contains("`migrations/V1__init.sql`"));
        assert!(rows[1].contains("5 stops for this reason in this file"));
        assert!(rows[1].contains("The first: column c1 is indexed and was not traced"));

        // Three in a file are still listed one by one, and nothing is said
        // about showing together.
        record.stops.truncate(3);
        let text = flow_map(&record, &blank());
        let (_, tail) = text.split_once("## Stops").unwrap();
        assert_eq!(tail.lines().filter(|l| l.starts_with("| T-")).count(), 3);
        assert!(!tail.contains("shown together"));
    }

    #[test]
    fn a_use_with_neither_site_nor_stop_fails_the_exit_criterion() {
        let mut record = example();
        record.sites.iter_mut().for_each(|s| s.use_id = None);
        record.stops.iter_mut().for_each(|s| s.use_id = None);
        let text = flow_map(&record, &blank());
        assert!(
            text.contains("- Every use has a flow map or a stop: no:"),
            "{text}"
        );
    }
}

mod priorities {
    use super::*;
    use qs_report::priorities;

    #[test]
    fn with_nothing_decided_every_use_is_listed_as_undecided() {
        let record = example();
        let text = priorities(&record, &blank());
        assert!(text.contains(&format!(
            "{} of {} uses have no class or no disposition",
            record.uses.len(),
            record.uses.len()
        )));
        assert!(text.contains("Sign-off stage 4 (system owner): not yet signed"));
    }

    #[test]
    fn decisions_are_shown_and_gaps_in_them_named() {
        let text = priorities(&example(), &filled());
        assert!(
            text.contains("| high | Events are stored indefinitely | high |"),
            "{text}"
        );
        assert!(text.contains("| await | ML-DSA-44 (candidate) |"));
        assert!(text.contains("watcher **not decided**"));
        assert!(text.contains("- U-1: await needs watcher, review date, approval"));
    }

    #[test]
    fn each_use_has_one_row_in_each_register() {
        let record = example();
        let text = priorities(&record, &filled());
        for u in &record.uses {
            let rows = text
                .lines()
                .filter(|l| l.starts_with(&format!("| {} |", u.id)))
                .count();
            assert_eq!(rows, 2, "{}", u.id);
        }
    }
}
