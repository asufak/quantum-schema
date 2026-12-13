//! The impact report rendered from the example record.

use qs_model::{Record, Status};
use qs_report::{impact_report, Decisions};

fn example() -> Record {
    serde_json::from_str(include_str!("../../../spec/example/record.json")).unwrap()
}

fn decisions(extra: &str) -> Decisions {
    let record = example();
    Decisions::parse(&format!(
        "format_version = \"0.1\"\nrecord_revision = \"{}\"\n{extra}",
        record.system.revision
    ))
    .unwrap()
}

#[test]
fn every_size_row_of_every_finding_has_a_table_row() {
    let record = example();
    let text = impact_report(&record, &decisions(""));
    for f in &record.findings {
        let rows = text
            .lines()
            .filter(|l| l.starts_with(&format!("| {} |", f.id)))
            .count();
        assert_eq!(rows, f.sizes.len().max(1), "{}", f.id);
    }
}

#[test]
fn the_first_lines_state_revision_method_and_static_only() {
    let record = example();
    let text = impact_report(&record, &decisions(""));
    let mut lines = text.lines();
    assert_eq!(
        lines.next().unwrap(),
        format!("# Stage 6: Impact report: {}", record.system.name)
    );
    let header = lines.nth(1).unwrap();
    assert!(header.contains(&record.system.revision) && header.contains("PQ-Trace 0.4"));
    assert!(header.ends_with("**from static sources only**"));
}

#[test]
fn an_assisted_record_says_so_under_every_title() {
    let mut record = example();
    record.assisted = true;
    let text = impact_report(&record, &decisions(""));
    let header = text.lines().nth(2).unwrap();
    assert!(
        header.contains(
            "**from static sources only** · **assisted: some facts were stated by an AI assistant"
        ),
        "{header}"
    );
}

#[test]
fn margins_carry_a_sign_and_numbers_are_grouped() {
    let text = impact_report(&example(), &decisions(""));
    assert!(text.contains("| 128 | 4,840 | -4,712 |"), "{text}");
    assert!(text.contains("| +64 |"));
}

#[test]
fn nothing_is_shown_established_without_a_check() {
    let text = impact_report(&example(), &decisions(""));
    assert!(text.contains("| Findings | 0 established"));
    assert!(!text.contains("| established |"));
    assert!(text.contains("Sign-off (reviewer): not yet signed"));
}

#[test]
fn a_check_of_a_conditional_finding_is_shown_and_changes_nothing() {
    let record = example();
    let f = record
        .findings
        .iter()
        .find(|f| f.status == Status::Conditional)
        .unwrap();
    let d = decisions(&format!(
        "[[check]]\nfinding = \"{}\"\nreader = \"A. Reader\"\ndate = \"2026-12-08\"\nagrees = true\n",
        f.id
    ));
    let text = impact_report(&record, &d);
    assert!(text.contains(
        "Checked by A. Reader on 2026-12-08: agrees. The check does not change the status"
    ));
    assert!(text.contains("| Findings | 0 established"));
}

#[test]
fn confirmed_assumptions_and_a_check_establish_a_finding() {
    let record = example();
    let f = record
        .findings
        .iter()
        .find(|f| f.status == Status::Conditional)
        .unwrap();
    let mut extra = String::new();
    for a in &f.assumptions {
        extra.push_str(&format!(
            "[[assumption]]\nfinding = \"{}\"\ntext = {}\nconfirmed = true\nsource = \"primary source\"\nby = \"A. Reader\"\n",
            f.id,
            toml::Value::String(a.clone())
        ));
    }
    extra.push_str(&format!(
        "[[check]]\nfinding = \"{}\"\nreader = \"B. Second\"\ndate = \"2026-12-08\"\nagrees = true\n",
        f.id
    ));
    let text = impact_report(&record, &decisions(&extra));
    assert!(text.contains("| Findings | 1 established"), "{text}");
    assert!(text.contains("(confirmed by A. Reader against primary source)"));
    assert!(text
        .lines()
        .any(|l| l.starts_with(&format!("| {} |", f.id)) && l.contains("| established |")));
}

#[test]
fn a_reviewer_who_is_also_the_assessor_is_flagged() {
    let d = decisions(
        "[signoff]\nstage_2 = { name = \"A. One\", role = \"assessor\", date = \"2026-12-01\" }\nstage_6 = { name = \"A. One\", role = \"reviewer\", date = \"2026-12-08\" }\n",
    );
    let text = impact_report(&example(), &d);
    assert!(text.contains("**not valid**: the reviewer must differ from the assessor"));
}

#[test]
fn the_file_totals_are_written_as_a_sum() {
    let record = example();
    let t = record.ledger.totals;
    let text = impact_report(&record, &decisions(""));
    assert!(text.contains(&format!(
        "{} in scope = {} read in full",
        t.in_scope, t.read_full
    )));
}

#[test]
fn a_capacity_finding_shows_the_cost_of_an_entry_and_how_many_fit() {
    let mut record = example();
    // Turn the first finding that has sizes into one about a list.
    let finding = record
        .findings
        .iter()
        .find(|f| !f.sizes.is_empty())
        .unwrap()
        .clone();
    let site = record
        .sites
        .iter_mut()
        .find(|s| s.id == finding.site)
        .unwrap();
    site.multiplicity.collection = Some("authors".into());
    let text = impact_report(&record, &decisions(""));
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("| {} |", finding.id)))
        .unwrap();
    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
    // Before, after, and in place of the margin how many fit.
    assert!(cells[8].ends_with(" per entry"), "{line}");
    assert!(cells[9].ends_with(" per entry"), "{line}");
    assert!(
        cells[10].ends_with(" fit") && !cells[10].starts_with('+'),
        "{line}"
    );
}

#[test]
fn a_size_today_that_is_not_known_is_said_so_in_the_table() {
    let mut record = example();
    let finding = record
        .findings
        .iter_mut()
        .find(|f| !f.sizes.is_empty())
        .unwrap();
    let after = qs_calc::grouped(finding.sizes[0].after);
    finding.sizes[0].before = None;
    let text = qs_report::impact_report(&record, &decisions(""));
    let row = text
        .lines()
        .find(|line| line.contains("not known") && line.contains(&after))
        .expect("a row that says the size today is not known");
    assert!(!row.contains("| 0 |"), "{row}");
}
