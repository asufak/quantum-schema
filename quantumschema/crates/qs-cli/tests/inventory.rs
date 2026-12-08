//! `assess` on a made-up system that depends on cryptographic packages.

use qs_cli::{assess, resolve_target};
use qs_model::{validate, Built, Examined, StopReason};
use std::fs;
use std::path::PathBuf;

const LOCK: &str = r#"version = 4

[[package]]
name = "demo"
version = "0.1.0"
dependencies = [
 "secp256k1",
 "serde",
 "sqlx",
]

[[package]]
name = "rsa"
version = "0.9.10"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "secp256k1"
version = "0.21.3"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "serde"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "sqlx"
version = "0.8.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = [
 "sqlx-mysql",
]

[[package]]
name = "sqlx-mysql"
version = "0.8.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = [
 "rsa",
]
"#;

const MANIFEST: &str = "[package]\nname = \"demo\"\n\n[dependencies]\nsecp256k1 = \"0.21\"\nserde = \"1\"\nsqlx = { version = \"0.8\", features = [\"postgres\"] }\n";

const EVENT: &str = "use secp256k1::schnorr;\n\npub fn check(sig: &str) -> bool {\n    schnorr::Signature::from_str(sig).is_ok()\n}\n";

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("qs-inv-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("Cargo.toml"), MANIFEST).unwrap();
        fs::write(dir.join("Cargo.lock"), LOCK).unwrap();
        fs::write(dir.join("src/event.rs"), EVENT).unwrap();
        fs::write(dir.join("README.md"), "demo\n").unwrap();
        Scratch(dir)
    }
    fn assess(&self) -> qs_model::Record {
        let record = assess(&self.0, resolve_target("ML-DSA-44", &[]).unwrap()).unwrap();
        assert_eq!(validate(&record), Vec::<String>::new());
        record
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cryptographic_packages_become_uses_and_others_do_not() {
    let record = Scratch::new("uses").assess();
    let names: Vec<&str> = record
        .uses
        .iter()
        .map(|u| u.package.name.as_str())
        .collect();
    assert_eq!(names, ["rsa", "secp256k1", "sqlx-mysql"]);
    let ids: Vec<&str> = record.uses.iter().map(|u| u.id.as_str()).collect();
    assert_eq!(ids, ["U-1", "U-2", "U-3"]);
}

#[test]
fn a_use_cites_its_lock_entry_and_the_source_lines_that_name_it() {
    let record = Scratch::new("cite").assess();
    let secp = record
        .uses
        .iter()
        .find(|u| u.package.name == "secp256k1")
        .unwrap();
    let places: Vec<String> = secp.locations.iter().map(|l| l.display()).collect();
    assert_eq!(
        places,
        ["Cargo.lock:17-20", "src/event.rs:1", "src/event.rs:4"]
    );
    assert!(secp.locations.iter().all(|l| l.text_sha256.is_some()));
    assert!(secp.evidence.located);
}

#[test]
fn rsa_is_attributed_to_its_parent_and_not_built() {
    let record = Scratch::new("rsa").assess();
    let rsa = record
        .uses
        .iter()
        .find(|u| u.package.name == "rsa")
        .unwrap();
    assert_eq!(rsa.package.parents, ["sqlx-mysql", "sqlx"]);
    assert_eq!(rsa.package.built, Built::NotBuilt);
    assert!(rsa
        .package
        .built_reason
        .as_deref()
        .unwrap()
        .contains("sqlx-mysql"));
    // Nothing in the system's own source names it.
    assert_eq!(rsa.locations.len(), 1);
}

#[test]
fn the_ledger_says_what_was_read_searched_and_left() {
    let record = Scratch::new("ledger").assess();
    let state = |path: &str| {
        record
            .ledger
            .files
            .iter()
            .find(|f| f.path == path)
            .unwrap()
            .examined
    };
    assert_eq!(state("Cargo.lock"), Examined::ReadFull);
    assert_eq!(state("Cargo.toml"), Examined::ReadFull);
    assert_eq!(state("src/event.rs"), Examined::Searched);
    assert_eq!(state("README.md"), Examined::NotExamined);
    assert!(record.ledger.totals.adds_up());
}

#[test]
fn a_file_that_does_not_parse_is_a_stop_and_stays_not_examined() {
    let s = Scratch::new("broken");
    fs::write(s.0.join("src/bad.rs"), "fn broken( {\n").unwrap();
    let record = s.assess();
    let bad = record
        .ledger
        .files
        .iter()
        .find(|f| f.path == "src/bad.rs")
        .unwrap();
    assert_eq!(bad.examined, Examined::NotExamined);
    assert!(bad
        .reason
        .as_deref()
        .unwrap()
        .contains("could not be parsed"));
    assert_eq!(record.stops.len(), 1);
    assert_eq!(record.stops[0].reason, StopReason::UnsupportedForm);
}

#[test]
fn without_a_lock_file_the_inventory_stops_and_says_so() {
    let s = Scratch::new("nolock");
    fs::remove_file(s.0.join("Cargo.lock")).unwrap();
    let record = s.assess();
    assert!(record.uses.is_empty());
    assert_eq!(record.stops[0].reason, StopReason::NotAttempted);
    assert!(record.stops[0].note.contains("Cargo.lock"));
}

#[test]
fn nothing_is_established_and_macros_it_cannot_read_are_declared() {
    let s = Scratch::new("macro");
    fs::write(
        s.0.join("src/m.rs"),
        "fn f() {\n    custom! { a => b; c => d }\n}\n",
    )
    .unwrap();
    let record = s.assess();
    assert_eq!(record.coverage.findings_by_status.established, 0);
    let spots = &record.coverage.tools[0].blind_spots;
    assert!(
        spots
            .iter()
            .any(|s| s.starts_with("1 macro calls in 1 files")),
        "{spots:#?}"
    );
}

/// The same packages in a workspace: the root manifest declares nothing
/// to build, and the members say what is.
mod workspace {
    use super::*;

    const ROOT: &str = "[workspace]\nmembers = [\"crates/*\"]\nexclude = [\"crates/left-out\"]\n\n[workspace.dependencies]\nsecp256k1 = \"0.21\"\nsqlx = { version = \"0.8\", features = [\"postgres\"] }\n";
    const APP: &str = "[package]\nname = \"demo\"\n\n[dependencies]\nsecp256k1 = { workspace = true }\nserde = \"1\"\nsqlx = { workspace = true }\n";

    fn scratch(name: &str, root: &str) -> Scratch {
        let scratch = Scratch::new(name);
        fs::write(scratch.0.join("Cargo.toml"), root).unwrap();
        for (member, manifest) in [
            ("crates/app", APP),
            (
                "crates/left-out",
                "[package]\nname = \"left-out\"\n\n[dependencies]\nrsa = \"0.9\"\n",
            ),
        ] {
            fs::create_dir_all(scratch.0.join(member)).unwrap();
            fs::write(scratch.0.join(member).join("Cargo.toml"), manifest).unwrap();
        }
        scratch
    }

    #[test]
    fn a_members_dependencies_decide_what_is_built() {
        let record = scratch("ws", ROOT).assess();
        let built = |name: &str| {
            let package = &record
                .uses
                .iter()
                .find(|u| u.package.name == name)
                .unwrap()
                .package;
            (package.built, package.built_reason.clone().unwrap())
        };
        let (status, reason) = built("secp256k1");
        assert_eq!(status, Built::Built);
        assert_eq!(reason, "Listed in [dependencies] of crates/app/Cargo.toml");
        // The feature gate is decided from the workspace's features.
        let (status, reason) = built("rsa");
        assert_eq!(status, Built::NotBuilt, "{reason}");

        // The member's manifest was read; the excluded one was not.
        let examined = |path: &str| {
            record
                .ledger
                .files
                .iter()
                .find(|f| f.path == path)
                .unwrap()
                .examined
        };
        assert_eq!(examined("crates/app/Cargo.toml"), Examined::ReadFull);
        assert_ne!(examined("crates/left-out/Cargo.toml"), Examined::ReadFull);
        let note = &record.coverage.asset_sources[0].note;
        assert!(
            note.contains("with the manifest of 1 workspace member"),
            "{note}"
        );
    }

    #[test]
    fn members_named_by_a_pattern_that_is_not_read_are_a_stop() {
        let record = scratch("ws-glob", &ROOT.replace("crates/*", "crates/**")).assess();
        assert!(record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::UnsupportedForm
                && s.note.contains(
                    "names its members with a pattern this version does not read (crates/**)"
                )));
        // Nothing is concluded from manifests that were not read.
        let secp = record
            .uses
            .iter()
            .find(|u| u.package.name == "secp256k1")
            .unwrap();
        assert_eq!(secp.package.built, Built::Unknown);
    }
}
