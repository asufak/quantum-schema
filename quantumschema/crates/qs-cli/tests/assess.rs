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

mod naming {
    use qs_cli::{assess, assess_named, resolve_target};
    use std::path::PathBuf;

    /// A system in a directory with a name that says nothing.
    fn system(tag: &str, manifest: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("qs-naming-{tag}-{}", std::process::id()))
            .join("target");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
        std::fs::write(dir.join("Cargo.lock"), "version = 3\n").unwrap();
        std::fs::write(dir.join("src/lib.rs"), "pub fn nothing() {}\n").unwrap();
        dir
    }

    fn target() -> qs_model::Target {
        resolve_target("ML-DSA-44", &[]).unwrap()
    }

    #[test]
    fn the_system_is_named_after_its_root_package() {
        let dir = system(
            "package",
            "[package]\nname = \"ledger-service\"\nversion = \"0.1.0\"\n",
        );
        assert_eq!(
            assess(&dir, target()).unwrap().system.name,
            "ledger-service"
        );
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_workspace_without_a_root_package_falls_back_to_its_directory() {
        let dir = system("workspace", "[workspace]\nmembers = []\n");
        assert_eq!(assess(&dir, target()).unwrap().system.name, "target");
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_name_given_comes_first_and_a_blank_one_is_no_name() {
        let dir = system(
            "given",
            "[package]\nname = \"ledger-service\"\nversion = \"0.1.0\"\n",
        );
        let named = assess_named(&dir, target(), Some(" billing ")).unwrap();
        assert_eq!(named.system.name, "billing");
        let blank = assess_named(&dir, target(), Some("  ")).unwrap();
        assert_eq!(blank.system.name, "ledger-service");
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }
}

/// A system that is one directory of a repository.
#[test]
fn a_system_inside_a_repository_is_pinned_to_the_commit_and_names_its_directory() {
    const ID: &str = "09b0499f2156e1026d8f5ecd065e54e479526523";
    let repo = std::env::temp_dir().join(format!("qs-inside-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    let system = repo.join("server");
    fs::create_dir_all(system.join("src")).unwrap();
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::write(repo.join(".git/HEAD"), format!("{ID}\n")).unwrap();
    fs::write(system.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    fs::write(system.join("Cargo.lock"), "version = 3\n").unwrap();
    fs::write(system.join("src/lib.rs"), "pub fn nothing() {}\n").unwrap();

    let record = assess(&system, target()).unwrap();
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(validate(&record), Vec::<String>::new());
    assert_eq!(record.system.revision_kind, RevisionKind::Git);
    assert_eq!(record.system.revision, ID);
    assert_eq!(record.system.directory.as_deref(), Some("server"));
    // Files of the repository outside the system are not in scope.
    assert!(record.ledger.files.iter().all(|f| !f.path.contains(".git")));
    let text = qs_report::impact_report(&record, &qs_report::Decisions::default());
    assert!(
        text.contains(&format!("Revision `{ID}`, directory `server`")),
        "{text}"
    );
}

mod gathered_once_concluded_often {
    use qs_cli::{assess, conclude, gather, resolve_target, Added};
    use qs_model::{
        validate, Action, Encoding, Evidence, Multiplicity, Object, Site, Stop, StopReason,
        ToolEntry,
    };
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/limits")
    }

    #[test]
    fn concluding_with_nothing_added_is_the_assessment() {
        let target = resolve_target("ML-DSA-44", &[]).unwrap();
        let gathered = gather(&root(), None).unwrap();
        let once = conclude(&gathered, target.clone(), &Added::default());
        // What was gathered is not used up: a second time gives the same.
        assert_eq!(once, conclude(&gathered, target.clone(), &Added::default()));
        assert_eq!(once, assess(&root(), target).unwrap());
    }

    #[test]
    fn added_facts_are_computed_with_the_engines_own() {
        let target = resolve_target("ML-DSA-44", &[]).unwrap();
        let gathered = gather(&root(), None).unwrap();
        let plain = conclude(&gathered, target.clone(), &Added::default());
        let location = plain.sites[0].location.clone();
        let site = Site {
            id: format!("S-{}", gathered.inventory.sites.len() + 1),
            use_id: None,
            basis: Some("A signature is written to the log here".into()),
            object: Object::Signature,
            subject: None,
            location: location.clone(),
            action: Action::Log,
            encoding: Encoding::Hex,
            multiplicity: Multiplicity::single(),
            enclosing: None,
            today: Some(qs_model::Today {
                bytes: 64,
                algorithm: "Ed25519".into(),
            }),
            // Followed from a site the engine found.
            route: Some(qs_model::Route {
                from: plain.sites[0].id.clone(),
                lines: Vec::new(),
            }),
            evidence: Evidence::stated(),
        };
        let stop = Stop {
            id: format!("T-{}", gathered.inventory.stops.len() + 1),
            use_id: None,
            location: Some(location),
            reason: StopReason::Boundary,
            note: "Leaves for the log collector".into(),
            origin: qs_model::Origin::Assistant,
        };
        let added = Added {
            sites: vec![site.clone()],
            stops: vec![stop.clone()],
            tool: Some(ToolEntry {
                name: "assistant".into(),
                version: "1".into(),
                blind_spots: vec!["States what lines mean".into()],
                miss_rate: None,
            }),
            notes: vec![(
                "Documentation and deployment guides".into(),
                "One file served".into(),
            )],
            ..Added::default()
        };
        let record = conclude(&gathered, target, &added);
        assert_eq!(validate(&record), Vec::<String>::new());
        // The added site is measured like any other: growth, no limit.
        let finding = record
            .findings
            .iter()
            .find(|f| f.site == site.id)
            .expect("a finding at the added site");
        assert_eq!(finding.impact_class, "I7");
        assert_eq!(record.findings.len(), plain.findings.len() + 1);
        // The added stop keeps its number; the arithmetic's stops follow
        // it, and none is recorded twice.
        assert!(record.stops.contains(&stop));
        assert_eq!(record.stops.len(), plain.stops.len() + 1);
        assert!(record.assisted && !plain.assisted);
        assert_eq!(record.coverage.tools.len(), 2);
        assert_eq!(record.coverage.tools[1].name, "assistant");
        let documentation = record
            .coverage
            .asset_sources
            .iter()
            .find(|s| s.source.starts_with("Documentation"))
            .unwrap();
        assert_eq!(documentation.state, qs_model::SourceState::PartlyExamined);
        assert_eq!(documentation.note, "One file served");
    }
}
