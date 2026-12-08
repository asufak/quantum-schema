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
fn all_twenty_six_cases_are_planted_in_a_system_that_uses_a_known_library() {
    let test = run();
    assert_eq!(test.results.len(), 26);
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
fn a_key_written_to_a_column_under_another_name_is_found_where_code_writes_it() {
    let test = run();
    assert!(found(&test, "column-other-name-written"));
    assert!(found(&test, "column-other-name-query-in-a-variable"));
    // With no code that writes to the column there is nothing to follow.
    assert!(!found(&test, "key-column-other-name"));
}

#[test]
fn a_planted_names_document_is_tied_to_a_limit_defined_where_it_is_fetched() {
    let test = run();
    assert!(found(&test, "document-names"));
    assert!(found(&test, "column-other-name-params-list"));
    // A limit defined outside the function is not tied: the comparison
    // that would show it applies is not traced.
    assert!(!found(&test, "document-names-limit-outside"), "now found");
}

#[test]
fn a_planted_protocol_list_is_found_and_tied_to_its_limit_in_three_forms() {
    let test = run();
    assert!(found(&test, "protocol-list"));
    assert!(found(&test, "protocol-list-limited"));
    assert!(found(&test, "protocol-list-limited-turbofish"));
    assert!(found(&test, "protocol-list-limited-returned"));
}

#[test]
fn the_miss_rate_counts_the_misses_and_is_self_graded() {
    let test = run();
    let rate = test.miss_rate();
    assert_eq!(rate.planted, 26);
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
    assert!(last.starts_with("Missed in the self-test on this system (2 of 26 planted cases):"));
    assert!(last.contains("in a column named author"));
    assert_eq!(qs_model::validate(&record), Vec::<String>::new());
    // Nothing planted reaches the record of the system itself.
    let text = serde_json::to_string(&record).unwrap();
    assert!(!text.contains("qs-planted") && !text.contains("qs_planted"));
}

/// A system that uses no cryptographic library the engine knows: the
/// cases that plant a protocol's messages are still found, because the
/// protocol table says what a key is today.
#[test]
fn protocol_cases_are_found_in_a_system_with_no_known_library() {
    let dir = std::env::temp_dir().join(format!("qs-bare-system-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"bare\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("Cargo.lock"),
        "version = 3\n\n[[package]]\nname = \"bare\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.rs"), "pub fn nothing() {}\n").unwrap();

    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let record = assess(&dir, target.clone()).unwrap();
    let test = selftest(&dir, &record, target).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    // The cases that need a library parse cannot be planted here.
    assert!(!test.not_planted.is_empty());
    for name in [
        "protocol-list-limited",
        "protocol-list-limited-turbofish",
        "protocol-list-limited-returned",
        "document-names",
    ] {
        assert!(found(&test, name), "{name}");
    }
}

#[test]
fn a_planted_token_under_a_length_limit_is_found() {
    let test = run();
    assert!(found(&test, "token-length-limit"));
}
