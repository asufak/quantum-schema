//! The example passes; each deliberately broken copy fails with a message
//! that names the problem.

use qs_model::{validate, Examined, Record, Status};

fn example() -> Record {
    serde_json::from_str(include_str!("../../../spec/example/record.json")).unwrap()
}

fn fails_with(record: &Record, needle: &str) {
    let problems = validate(record);
    assert!(
        problems.iter().any(|p| p.contains(needle)),
        "expected a problem containing {needle:?}, got {problems:#?}"
    );
}

#[test]
fn example_is_valid() {
    assert_eq!(validate(&example()), Vec::<String>::new());
}

#[test]
fn removing_a_file_from_the_ledger_is_caught() {
    let mut r = example();
    r.ledger.files.pop();
    fails_with(&r, "ledger: totals say");
}

#[test]
fn unexamined_file_without_a_reason_is_caught() {
    let mut r = example();
    let f = r
        .ledger
        .files
        .iter_mut()
        .find(|f| f.examined == Examined::NotExamined)
        .unwrap();
    f.reason = None;
    fails_with(&r, "with no reason");
}

#[test]
fn duplicate_path_is_caught() {
    let mut r = example();
    let copy = r.ledger.files[0].clone();
    r.ledger.files.push(copy);
    fails_with(&r, "is listed twice");
}

#[test]
fn dangling_site_reference_is_caught() {
    let mut r = example();
    r.findings[0].site = "S-99".into();
    fails_with(&r, "unknown site S-99");
}

#[test]
fn dangling_use_reference_is_caught() {
    let mut r = example();
    r.sites[0].use_id = Some("U-99".into());
    fails_with(&r, "unknown use U-99");
}

#[test]
fn a_site_tied_to_no_use_must_say_why_it_was_recorded() {
    let mut r = example();
    r.sites[0].use_id = None;
    fails_with(&r, "gives no basis");
    r.sites[0].basis = Some("Column is named pubkey".into());
    assert!(!validate(&r).iter().any(|p| p.contains("gives no basis")));
}

#[test]
fn table_constraint_without_a_row_is_caught() {
    let mut r = example();
    r.constraints[0].table_row = None;
    fails_with(&r, "names no row");
}

#[test]
fn conditional_without_assumptions_is_caught() {
    let mut r = example();
    r.findings[0].assumptions.clear();
    fails_with(&r, "conditional but lists no assumption");
}

#[test]
fn provisional_with_assumptions_is_caught() {
    let mut r = example();
    r.findings[0].status = Status::Provisional;
    fails_with(&r, "provisional but lists assumptions");
}

#[test]
fn contradiction_with_one_side_is_caught() {
    let mut r = example();
    let f = r
        .findings
        .iter_mut()
        .find(|f| f.status == Status::Contradictory)
        .unwrap();
    f.constraints.truncate(1);
    fails_with(&r, "only one side");
}

#[test]
fn wrong_status_count_is_caught() {
    let mut r = example();
    r.coverage.findings_by_status.conditional += 1;
    fails_with(&r, "findings by status say");
}

#[test]
fn established_count_is_refused() {
    let mut r = example();
    r.coverage.findings_by_status.established = 1;
    fails_with(&r, "cannot contain established findings");
}

#[test]
fn established_status_does_not_even_parse() {
    let text = include_str!("../../../spec/example/record.json").replacen(
        "\"status\": \"conditional\"",
        "\"status\": \"established\"",
        1,
    );
    assert!(serde_json::from_str::<Record>(&text).is_err());
}

#[test]
fn missing_impact_class_is_caught() {
    let mut r = example();
    r.impact_classes.pop();
    fails_with(&r, "all fourteen classes");
}

#[test]
fn wrong_schema_version_is_caught() {
    let mut r = example();
    r.schema_version = "9.9".into();
    fails_with(&r, "schema_version");
}

#[test]
fn a_site_stated_by_an_assistant_needs_hashed_lines_and_a_sentence() {
    let mut r = example();
    r.sites[0].evidence = qs_model::Evidence::stated();
    r.sites[0].basis = Some("The key is read from the request here".into());
    fails_with(&r, "does not say it is assisted");
    r.assisted = true;
    assert_eq!(validate(&r), Vec::<String>::new());
    r.sites[0].basis = None;
    fails_with(&r, "does not say what the cited lines show");
    r.sites[0].location.text_sha256 = None;
    fails_with(&r, "its lines carry no hash");
}

#[test]
fn a_limit_stated_by_an_assistant_needs_hashed_lines() {
    let mut r = example();
    let i = r
        .constraints
        .iter()
        .position(|c| !c.source.is_table() && c.location.is_some())
        .unwrap();
    r.constraints[i].evidence = qs_model::Evidence::stated();
    r.assisted = true;
    assert_eq!(validate(&r), Vec::<String>::new());
    r.constraints[i].location.as_mut().unwrap().text_sha256 = None;
    fails_with(&r, "stated by an assistant but its lines carry no hash");
}

#[test]
fn a_route_must_start_at_another_site_of_the_record() {
    let mut r = example();
    let first = r.sites[0].id.clone();
    r.sites[1].route = Some(qs_model::Route {
        from: first,
        lines: Vec::new(),
    });
    assert_eq!(validate(&r), Vec::<String>::new());
    r.sites[1].route.as_mut().unwrap().from = "S-999".into();
    fails_with(&r, "which is not a site");
    r.sites[1].route.as_mut().unwrap().from = r.sites[1].id.clone();
    fails_with(&r, "starts at itself");
}
