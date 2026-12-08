//! The self-test run on the fixture.

use qs_cli::{assess, resolve_target, selftest, selftest_in, PLANT_DIR};
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/limits")
}

fn run() -> qs_cli::SelfTest {
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let record = assess(&fixture(), target.clone()).unwrap();
    selftest(&fixture(), &record, target).unwrap()
}

fn found(test: &qs_cli::SelfTest, name: &str) -> bool {
    test.results
        .iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .found
}

#[test]
fn all_twenty_cases_are_planted_in_a_system_that_uses_a_known_library() {
    let test = run();
    assert_eq!(test.results.len(), 20);
    assert!(test.not_planted.is_empty());
}

#[test]
fn the_forms_the_detectors_were_built_for_are_found() {
    let test = run();
    for name in [
        "parse-full-path",
        "limit-constant",
        "limit-toml",
        "key-column-by-name",
        "key-index-sql-file",
        "url-placeholder",
        "length-literal",
        "list-compared-through-a-getter",
        "list-compared-after-destructuring",
        "field-parsed",
        "list-compared-through-a-call",
        "url-concatenation",
        "limit-yaml",
        "length-constant",
        "parse-type-alias",
    ] {
        assert!(found(&test, name), "{name} was missed");
    }
}

#[test]
fn the_form_known_to_be_missed_is_reported_as_missed() {
    // A key in a column whose name does not say so needs a query
    // parameter tied to its column. If this starts to be found, the
    // engine got better: move it to the test above.
    let test = run();
    assert!(!found(&test, "key-column-other-name"), "now found");
}

#[test]
fn a_planted_protocol_list_is_found_and_tied_to_its_limit_in_two_forms_of_three() {
    let test = run();
    assert!(found(&test, "protocol-list"));
    assert!(found(&test, "protocol-list-limited"));
    assert!(found(&test, "protocol-list-limited-turbofish"));
    // The type given only by the function's return, and the check inside
    // assert!, is not read yet.
    assert!(!found(&test, "protocol-list-limited-returned"), "now found");
}

#[test]
fn the_miss_rate_counts_the_misses_and_is_self_graded() {
    let test = run();
    let rate = test.miss_rate();
    assert_eq!(rate.planted, 20);
    assert_eq!(rate.missed as usize, test.missed().len());
    assert_eq!(rate.missed, 2);
    assert!(rate.self_graded);
}

#[test]
fn the_system_is_left_untouched_and_the_copy_is_removed() {
    let scratch = std::env::temp_dir().join(format!("qs-selftest-scratch-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).unwrap();
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let record = assess(&fixture(), target.clone()).unwrap();
    selftest_in(&fixture(), &record, target, &scratch).unwrap();
    assert!(!fixture().join(PLANT_DIR).exists());
    assert_eq!(
        std::fs::read_dir(&scratch).unwrap().count(),
        0,
        "the copy was left behind"
    );
    std::fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn a_scratch_directory_inside_the_system_is_refused() {
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let record = assess(&fixture(), target.clone()).unwrap();
    let error = selftest_in(&fixture(), &record, target, &fixture().join("src")).unwrap_err();
    assert!(error.contains("inside the system"), "{error}");
    assert!(!fixture().join(PLANT_DIR).exists());
}

#[test]
fn two_runs_give_the_same_result() {
    assert_eq!(run(), run());
}

#[test]
fn the_result_goes_into_the_coverage_statement_and_the_record_stays_valid() {
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let mut record = assess(&fixture(), target.clone()).unwrap();
    assert_eq!(record.coverage.tools[0].miss_rate, None);
    let test = selftest(&fixture(), &record, target).unwrap();
    qs_cli::record_selftest(&mut record, &test);
    let tool = &record.coverage.tools[0];
    assert_eq!(tool.miss_rate, Some(test.miss_rate()));
    let last = tool.blind_spots.last().unwrap();
    assert!(last.starts_with("Missed in the self-test on this system (2 of 20 planted cases):"));
    assert!(last.contains("in a column named author"));
    assert_eq!(qs_model::validate(&record), Vec::<String>::new());
    // Nothing planted reaches the record of the system itself.
    let text = serde_json::to_string(&record).unwrap();
    assert!(!text.contains("qs-planted") && !text.contains("qs_planted"));
}
