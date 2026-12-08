//! Acceptance tests against the pilot system, nostr-rs-relay.
//!
//! The relay's source is third-party code and is not in this repository.
//! These tests read it if a checkout at the expected revision is present
//! under `pilots/nostr-rs-relay/target`, and are skipped otherwise. They
//! only read files; the relay is never built or run.
//!
//! Expected values come from `tests/relay/expected.toml`, tests A11, A12,
//! A13, A15 and A16. They were derived by two assessors reading the code,
//! not by running it.

use qs_cli::{assess, resolve_target, write_record};
use qs_model::{validate, Built, Record};
use std::fs;
use std::path::{Path, PathBuf};

const REVISION: &str = "dbf922f5c13b44e96b8509e111a96db37784b9e1";

fn relay() -> Option<PathBuf> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../pilots/nostr-rs-relay/target");
    if qs_ledger::git_revision(&path).as_deref() == Some(REVISION) {
        Some(path)
    } else {
        eprintln!("skipped: no relay checkout at {REVISION}");
        None
    }
}

fn record(path: &Path) -> Record {
    let target = resolve_target("ML-DSA-44", &["ML-DSA-65".into(), "ML-DSA-87".into()]).unwrap();
    let record = assess(path, target).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    record
}

fn package<'a>(record: &'a Record, name: &str, version: &str) -> &'a qs_model::Package {
    record
        .uses
        .iter()
        .map(|u| &u.package)
        .find(|p| p.name == name && p.version == version)
        .unwrap_or_else(|| panic!("{name} {version} is not in the inventory"))
}

#[test]
fn a11_rsa_is_attributed_to_the_mysql_driver_and_not_built() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let rsa = record
        .uses
        .iter()
        .map(|u| &u.package)
        .find(|p| p.name == "rsa")
        .unwrap();
    assert_eq!(rsa.parents.first().map(String::as_str), Some("sqlx-mysql"));
    assert_eq!(rsa.built, Built::NotBuilt);
}

#[test]
fn a12_two_tls_stacks_each_with_its_parent() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(
        package(&record, "rustls", "0.21.12").parents,
        ["hyper-rustls"]
    );
    assert_eq!(
        package(&record, "rustls", "0.23.46").parents,
        ["sqlx-core", "sqlx"]
    );
    // The provider behind TLS is in the inventory.
    package(&record, "ring", "0.17.14");
}

#[test]
fn a13_the_ledger_adds_up_to_57_files() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let t = record.ledger.totals;
    assert_eq!(t.in_scope, 57);
    assert_eq!(
        t.read_full + t.read_part + t.searched + t.skipped + t.not_examined,
        57
    );
    assert_eq!(record.system.revision, REVISION);
}

#[test]
fn a15_nothing_is_established() {
    let Some(path) = relay() else { return };
    assert_eq!(record(&path).coverage.findings_by_status.established, 0);
}

#[test]
fn a16_two_runs_write_identical_bytes() {
    let Some(path) = relay() else { return };
    let out = std::env::temp_dir().join(format!("qs-relay-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    for run in ["a", "b"] {
        write_record(&record(&path), &path, &out.join(run)).unwrap();
    }
    let a = fs::read(out.join("a/record.json")).unwrap();
    let b = fs::read(out.join("b/record.json")).unwrap();
    let _ = fs::remove_dir_all(&out);
    assert_eq!(a, b);
}

#[test]
fn the_signature_library_is_located_in_the_relay_source() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let secp = record
        .uses
        .iter()
        .find(|u| u.package.name == "secp256k1" && u.package.version == "0.21.3")
        .unwrap();
    assert_eq!(secp.package.built, Built::Built);
    // The two parse sites of acceptance tests A1a and A1b, and the unwrap of A2.
    for (file, line) in [
        ("src/event.rs", 360),
        ("src/event.rs", 362),
        ("src/delegation.rs", 116),
    ] {
        assert!(
            secp.locations
                .iter()
                .any(|l| l.file == file && l.line_start == line),
            "secp256k1 is not located at {file}:{line}"
        );
    }
}
