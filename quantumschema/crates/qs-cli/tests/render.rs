//! `assess` followed by `render` on the fixture.

use qs_cli::{assess, render_dir, resolve_target, write_record, DECISIONS_FILE, RECORD_FILE};
use std::fs;
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/limits")
}

/// A fresh output directory holding the fixture's record.
fn assessed(name: &str) -> PathBuf {
    let out = std::env::temp_dir().join(format!("qs-render-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    let target = resolve_target("ML-DSA-44", &["ML-DSA-65".to_string()]).unwrap();
    let record = assess(&fixture(), target).unwrap();
    write_record(&record, &fixture(), &out).unwrap();
    out
}

#[test]
fn the_first_render_writes_blank_decisions_and_five_documents() {
    let out = assessed("first");
    let rendered = render_dir(&out).unwrap();
    assert!(rendered.created_decisions);
    assert_eq!(rendered.documents.len(), 5);
    for path in &rendered.documents {
        assert!(fs::read_to_string(path).unwrap().starts_with("# Stage"));
    }
    let report = fs::read_to_string(out.join("06-impact-report.md")).unwrap();
    assert!(
        report.contains("| 128 | 4,840 | -4,712 | conditional |"),
        "{report}"
    );
    assert!(report.contains("| Findings | 0 established"));
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn decisions_a_person_wrote_are_never_overwritten() {
    let out = assessed("keep");
    render_dir(&out).unwrap();
    let path = out.join(DECISIONS_FILE);
    let edited = fs::read_to_string(&path).unwrap().replace(
        "boundary_notes = \"\"",
        "boundary_notes = \"Only this repository.\"",
    );
    fs::write(&path, &edited).unwrap();
    let rendered = render_dir(&out).unwrap();
    assert!(!rendered.created_decisions);
    assert_eq!(fs::read_to_string(&path).unwrap(), edited);
    assert!(fs::read_to_string(out.join("01-scope.md"))
        .unwrap()
        .contains("Only this repository."));
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn rendering_does_not_change_the_record() {
    let out = assessed("record");
    let before = fs::read(out.join(RECORD_FILE)).unwrap();
    render_dir(&out).unwrap();
    render_dir(&out).unwrap();
    assert_eq!(fs::read(out.join(RECORD_FILE)).unwrap(), before);
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn decisions_about_another_revision_stop_the_render() {
    let out = assessed("revision");
    render_dir(&out).unwrap();
    let path = out.join(DECISIONS_FILE);
    let text = fs::read_to_string(&path).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("record_revision"))
        .unwrap();
    fs::write(&path, text.replace(line, "record_revision = \"another\"")).unwrap();
    fs::remove_file(out.join("06-impact-report.md")).unwrap();
    let error = render_dir(&out).unwrap_err();
    assert!(error.contains("another"), "{error}");
    assert!(
        !out.join("06-impact-report.md").exists(),
        "nothing is written on refusal"
    );
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn a_directory_without_a_record_is_an_error() {
    let out = std::env::temp_dir().join(format!("qs-render-{}-empty", std::process::id()));
    fs::create_dir_all(&out).unwrap();
    assert!(render_dir(&out).unwrap_err().contains("cannot read"));
    assert!(!out.join(DECISIONS_FILE).exists());
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn two_renders_give_the_same_documents() {
    let out = assessed("twice");
    let first = render_dir(&out).unwrap();
    let texts: Vec<_> = first
        .documents
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect();
    let second = render_dir(&out).unwrap();
    let again: Vec<_> = second
        .documents
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect();
    assert_eq!(texts, again);
    fs::remove_dir_all(&out).unwrap();
}
