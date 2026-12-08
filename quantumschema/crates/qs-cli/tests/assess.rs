//! `assess` on a small made-up system.

use qs_cli::{assess, check_dir, resolve_target, write_record};
use qs_model::{validate, RevisionKind};
use std::fs;
use std::path::PathBuf;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("qs-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("system/src")).unwrap();
        fs::write(
            dir.join("system/Cargo.toml"),
            "[package]\nname = \"demo\"\n",
        )
        .unwrap();
        fs::write(dir.join("system/src/main.rs"), "fn main() {}\n").unwrap();
        Scratch(dir)
    }
    fn system(&self) -> PathBuf {
        self.0.join("system")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn target() -> qs_model::Target {
    resolve_target("ML-DSA-44", &[]).unwrap()
}

#[test]
fn record_is_valid_and_the_ledger_adds_up() {
    let s = Scratch::new("valid");
    let record = assess(&s.system(), target()).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    assert_eq!(record.ledger.totals.in_scope, 2);
    assert!(record.ledger.totals.adds_up());
    assert!(record.static_only);
    assert_eq!(record.coverage.findings_by_status.established, 0);
}

#[test]
fn without_git_the_revision_is_a_hash_of_the_inputs() {
    let s = Scratch::new("nogit");
    let before = assess(&s.system(), target()).unwrap();
    assert_eq!(before.system.revision_kind, RevisionKind::None);
    assert!(before.system.revision.starts_with("ledger-sha256:"));
    fs::write(s.system().join("src/main.rs"), "fn main() { }\n").unwrap();
    let after = assess(&s.system(), target()).unwrap();
    assert_ne!(before.system.revision, after.system.revision);
}

#[test]
fn two_runs_write_identical_bytes() {
    let s = Scratch::new("same");
    for out in ["out-a", "out-b"] {
        let record = assess(&s.system(), target()).unwrap();
        write_record(&record, &s.system(), &s.0.join(out)).unwrap();
    }
    let a = fs::read(s.0.join("out-a/record.json")).unwrap();
    let b = fs::read(s.0.join("out-b/record.json")).unwrap();
    assert_eq!(a, b);
}

#[test]
fn written_record_passes_check() {
    let s = Scratch::new("check");
    let record = assess(&s.system(), target()).unwrap();
    write_record(&record, &s.system(), &s.0.join("out")).unwrap();
    assert_eq!(check_dir(&s.0.join("out")).unwrap(), Vec::<String>::new());
}

#[test]
fn check_reports_a_record_that_does_not_add_up() {
    let s = Scratch::new("broken");
    let mut record = assess(&s.system(), target()).unwrap();
    record.ledger.totals.read_full += 1;
    fs::create_dir_all(s.0.join("out")).unwrap();
    fs::write(
        s.0.join("out/record.json"),
        serde_json::to_string(&record).unwrap(),
    )
    .unwrap();
    assert!(!check_dir(&s.0.join("out")).unwrap().is_empty());
}

#[test]
fn check_fails_when_there_is_no_record() {
    let s = Scratch::new("missing");
    assert!(check_dir(&s.0).is_err());
}

#[test]
fn output_inside_the_system_is_refused() {
    let s = Scratch::new("inside");
    let record = assess(&s.system(), target()).unwrap();
    let error = write_record(&record, &s.system(), &s.system().join("out")).unwrap_err();
    assert!(error.contains("inside the system"));
    assert!(
        !s.system().join("out").exists(),
        "a refused run must not write into the system"
    );
}
