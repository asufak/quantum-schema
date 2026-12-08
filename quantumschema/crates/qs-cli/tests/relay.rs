//! Acceptance tests against the pilot system, nostr-rs-relay.
//!
//! The relay's source is third-party code and is not in this repository.
//! These tests read it if a checkout at the expected revision is present
//! under `pilots/nostr-rs-relay/target`, and are skipped otherwise. They
//! only read files; the relay is never built or run.
//!
//! Expected values come from `tests/relay/expected.toml`, tests A1 to A16.
//! They were derived by two assessors reading the code, not by running it.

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

/// Assesses the relay afresh.
fn assess_fresh(path: &Path) -> Record {
    let target = resolve_target("ML-DSA-44", &["ML-DSA-65".into(), "ML-DSA-87".into()]).unwrap();
    let record = assess(path, target).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    record
}

/// The relay's record, assessed once for all the tests that only read it.
fn record(path: &Path) -> Record {
    static RECORD: std::sync::OnceLock<Record> = std::sync::OnceLock::new();
    RECORD.get_or_init(|| assess_fresh(path)).clone()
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
        write_record(&assess_fresh(&path), &path, &out.join(run)).unwrap();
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

// ---------------------------------------------------------------- sprint 2
// Sites and constraints only. Sizes, margins and statuses are sprint 3.

fn site_at<'a>(record: &'a Record, file: &str, line: u32) -> &'a qs_model::Site {
    record
        .sites
        .iter()
        .find(|s| {
            s.location.file == file && s.location.line_start <= line && line <= s.location.line_end
        })
        .unwrap_or_else(|| panic!("no site at {file}:{line}"))
}

fn bounds(record: &Record, site: &str) -> Vec<(u64, qs_model::ConstraintSource)> {
    record
        .constraints
        .iter()
        .filter(|c| c.site == site)
        .map(|c| (c.value, c.source))
        .collect()
}

#[test]
fn a1_the_signature_and_key_parses_are_fixed_size_sites() {
    use qs_model::{ConstraintSource, Object};
    let Some(path) = relay() else { return };
    let record = record(&path);
    for (line, object, characters) in [(360, Object::Signature, 128), (362, Object::PublicKey, 64)]
    {
        let site = site_at(&record, "src/event.rs", line);
        assert_eq!(site.object, object);
        assert_eq!(
            bounds(&record, &site.id),
            [(characters, ConstraintSource::KnownTypesTable)]
        );
        let c = record
            .constraints
            .iter()
            .find(|c| c.site == site.id)
            .unwrap();
        // The relay locks secp256k1 0.21.3, the version the row was read at.
        assert_eq!(c.table_row_verified, Some(true));
    }
}

#[test]
fn a2_the_unwrap_on_a_signature_parse_is_incidental_and_a_site() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    site_at(&record, "src/delegation.rs", 116);
    let hits: Vec<_> = record
        .incidental
        .iter()
        .filter(|x| x.location.file == "src/delegation.rs" && x.location.line_start == 116)
        .collect();
    assert_eq!(hits.len(), 1);
}

#[test]
fn a3_code_and_sample_configuration_disagree_on_the_event_size_limit() {
    use qs_model::ConstraintSource;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let site = site_at(&record, "src/config.rs", 328);
    assert_eq!(
        bounds(&record, &site.id),
        [
            (262_144, ConstraintSource::Code),
            (131_072, ConstraintSource::Documentation)
        ]
    );
    let documented = record
        .constraints
        .iter()
        .find(|c| c.site == site.id && c.source == ConstraintSource::Documentation)
        .unwrap();
    let location = documented.location.as_ref().unwrap();
    assert_eq!(
        (location.file.as_str(), location.line_start),
        ("config.toml", 135)
    );
}

#[test]
fn a6_the_postgresql_account_key_meets_the_default_index_limit() {
    use qs_model::{Action, ConstraintSource, Object};
    let Some(path) = relay() else { return };
    let record = record(&path);
    let site = site_at(&record, "src/repo/postgres_migration.rs", 298);
    assert_eq!(
        (site.object, site.action),
        (Object::PublicKey, Action::Index)
    );
    assert_eq!(
        site.enclosing.as_deref(),
        Some("primary key of table account")
    );
    assert!(site.location.line_start >= 293);
    assert_eq!(
        bounds(&record, &site.id),
        [(2704, ConstraintSource::DefaultLimitsTable)]
    );
}

#[test]
fn a8_the_public_key_in_a_url_is_a_site() {
    use qs_model::{Action, Object};
    let Some(path) = relay() else { return };
    let record = record(&path);
    let site = site_at(&record, "src/server.rs", 517);
    assert_eq!(
        (site.object, site.action),
        (Object::PublicKey, Action::Embed)
    );
    assert_eq!(
        site.enclosing.as_deref(),
        Some("URL query string: /account?pubkey={}")
    );
}

#[test]
fn a9_the_nip05_response_cap_is_found() {
    use qs_model::ConstraintSource;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let site = site_at(&record, "src/nip05.rs", 227);
    assert_eq!(
        bounds(&record, &site.id),
        [(1_048_576, ConstraintSource::Code)]
    );
}

#[test]
fn a10_the_length_check_is_a_lead_and_not_a_site() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let at = |l: &qs_model::Location| l.file == "src/repo/sqlite.rs" && l.line_start == 208;
    assert!(record
        .leads
        .iter()
        .any(|l| at(&l.location) && l.value == 64));
    assert!(!record.sites.iter().any(|s| at(&s.location)));
    assert!(!record
        .findings
        .iter()
        .flat_map(|f| f.lines_to_read.iter())
        .any(at));
}

#[test]
fn test_values_in_the_relay_are_not_taken_for_limits() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    // src/info.rs sets limits only inside a unit test.
    assert!(!record
        .sites
        .iter()
        .any(|s| s.location.file == "src/info.rs"));
}

// ---------------------------------------------------------------- sprint 3
// Sizes, margins, statuses, stops and the documents.

/// The findings at the site that covers a line, in record order.
fn findings_at<'a>(record: &'a Record, file: &str, line: u32) -> Vec<&'a qs_model::Finding> {
    let site = &site_at(record, file, line).id;
    record.findings.iter().filter(|f| &f.site == site).collect()
}

/// (target, before, after, margin) of each size row of a finding.
fn sizes(finding: &qs_model::Finding) -> Vec<(&str, i64, i64, i64)> {
    finding
        .sizes
        .iter()
        .map(|r| (r.target.as_str(), r.before.unwrap(), r.after, r.margin))
        .collect()
}

fn stop_at(record: &Record, file: &str, line: u32) -> bool {
    record.stops.iter().any(|s| {
        s.location
            .as_ref()
            .is_some_and(|l| l.file == file && l.line_start <= line && line <= l.line_end)
    })
}

#[test]
fn a1_margins_of_the_event_signature_and_key() {
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let sig = findings_at(&record, "src/event.rs", 360);
    assert_eq!(sig.len(), 1);
    assert_eq!(sizes(sig[0])[0], ("ML-DSA-44", 128, 4840, -4712));
    assert_eq!(sig[0].status, Status::Provisional);
    assert!(sig[0].assumptions.is_empty(), "{:#?}", sig[0].assumptions);
    assert_eq!(sig[0].lines_to_read[0].display(), "src/event.rs:360");
    // The library row is verified for the locked version: it is no longer
    // among the assumptions.
    assert!(!sig[0]
        .assumptions
        .iter()
        .any(|a| a.contains("secp256k1/schnorr::Signature/from_str")));
    let key = findings_at(&record, "src/event.rs", 362);
    assert_eq!(sizes(key[0])[0], ("ML-DSA-44", 64, 2624, -2560));
    assert_eq!(key[0].status, Status::Provisional);
}

#[test]
fn a2_the_unwrapped_parse_is_also_a_finding() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(findings_at(&record, "src/delegation.rs", 116).len(), 1);
}

#[test]
fn a3_the_two_values_of_the_event_size_limit_are_contradictory() {
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    for line in [328, 329, 330] {
        let found = findings_at(&record, "src/config.rs", line);
        assert_eq!(found.len(), 1, "line {line}");
        assert_eq!(found[0].status, Status::Contradictory);
        assert!(found[0].arithmetic.contains("262,144 bytes"));
        assert!(found[0].arithmetic.contains("131,072 bytes"));
        let files: Vec<&str> = found[0]
            .lines_to_read
            .iter()
            .map(|l| l.file.as_str())
            .collect();
        assert!(files.contains(&"src/config.rs") && files.contains(&"config.toml"));
    }
    assert_eq!(record.coverage.findings_by_status.contradictory, 3);
}

#[test]
fn a4_p_tags_per_event_are_a_finding() {
    // That a tag holds a key comes from the protocol table (NIP-01); Event
    // is recognised by its fields. The limit is followed from
    // config.rs:328 through the call at server.rs:1267 to the check at
    // server.rs:1033, and from NostrMessage::EventMsg down to Event.
    // Both pilot assessors: 96 at the code's limit, 46 at the documented.
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let tags = site_at(&record, "src/event.rs", 55);
    assert_eq!(tags.multiplicity.overhead_per_entry, Some(9));
    assert_eq!(tags.multiplicity.bounded_by, qs_model::BoundedBy::Bytes);
    assert!(tags
        .basis
        .as_deref()
        .unwrap()
        .contains("row nostr/event/tag-p"));

    // Two limits bound an EVENT message: the event limit the relay checks
    // itself, and the WebSocket message limit. Each has a documented
    // value too. The acceptance figures are for the event limit.
    let found = findings_at(&record, "src/event.rs", 55);
    assert_eq!(found.len(), 4);
    let fits = |limit: &str| {
        let finding = found
            .iter()
            .find(|f| {
                let tied = record
                    .constraints
                    .iter()
                    .find(|c| c.id == f.constraints[0])
                    .unwrap();
                tied.basis
                    .as_deref()
                    .unwrap()
                    .starts_with("Limit max_event_bytes")
                    && f.arithmetic.contains(&format!("Limit: {limit} bytes"))
            })
            .unwrap_or_else(|| panic!("no finding for {limit}"));
        assert_eq!(finding.status, Status::Conditional);
        assert_eq!(finding.impact_class, "I4");
        (
            finding.sizes[0].before.unwrap(),
            finding.sizes[0].after,
            finding.sizes[0].margin,
        )
    };
    assert_eq!(fits("262,144"), (73, 2_633, 96));
    assert_eq!(fits("131,072"), (73, 2_633, 46));

    let chain = record
        .constraints
        .iter()
        .find(|c| {
            c.site == tags.id
                && c.value == 262_144
                && c.basis
                    .as_deref()
                    .is_some_and(|b| b.starts_with("Limit max_event_bytes"))
        })
        .and_then(|c| c.basis.clone())
        .unwrap();
    assert!(chain.contains("defined at src/config.rs:328"), "{chain}");
    assert!(chain.contains("passed on at src/server.rs:1267"), "{chain}");
    assert!(
        chain.contains("compared with it at src/server.rs:1033"),
        "{chain}"
    );
    assert!(chain
        .contains("NostrMessage holds Event through NostrMessage::EventMsg, then EventCmd.event"));
    // The two limits that were tied are no longer stops. The frame limit
    // bounds a frame, not a message, and still is one.
    assert!(!stop_at(&record, "src/config.rs", 328) && !stop_at(&record, "src/config.rs", 329));
    assert!(stop_at(&record, "src/config.rs", 330));
}

#[test]
fn a5_authors_per_request_are_a_finding() {
    // The list is traced to the event key by the comparison in
    // prefix_match. A request is not an EVENT, so the event limit does not
    // bound it; the WebSocket message limit does. The relay hands that to
    // tungstenite (server.rs:103), and the library row, read for the
    // locked version, says what it bounds. Both pilot assessors: 99.
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let authors = site_at(&record, "src/subscription.rs", 53);
    assert_eq!(authors.multiplicity.bounded_by, qs_model::BoundedBy::Bytes);
    let found = findings_at(&record, "src/subscription.rs", 53);
    assert_eq!(found.len(), 2);
    let code = found
        .iter()
        .find(|f| {
            f.arithmetic
                .contains("Limit: 262,144 bytes at src/config.rs:329")
        })
        .expect("a finding for the code's limit");
    assert_eq!(code.status, Status::Conditional);
    assert_eq!(
        (
            code.sizes[0].before.unwrap(),
            code.sizes[0].after,
            code.sizes[0].margin
        ),
        (67, 2_627, 99)
    );
    assert!(code
        .arithmetic
        .contains("today: 262,144 / 67 = 3,912. ML-DSA-44: 262,144 / 2,627 = 99."));

    let tied = record
        .constraints
        .iter()
        .find(|c| c.id == code.constraints[0])
        .unwrap();
    assert_eq!(
        tied.table_row.as_deref(),
        Some("tungstenite/WebSocketConfig/max_message_size")
    );
    assert_eq!(tied.table_row_verified, Some(true));
    let chain = tied.basis.as_deref().unwrap();
    assert!(
        chain.contains("given to WebSocketConfig.max_message_size at src/server.rs:103"),
        "{chain}"
    );
    assert!(chain.contains("In tungstenite 0.17.3"), "{chain}");
    assert!(
        chain.contains("read in the source of this version"),
        "{chain}"
    );
    assert!(
        chain.contains("A text taken from Message::Text (src/server.rs:1267)"),
        "{chain}"
    );
    assert!(chain.contains(
        "NostrMessage holds ReqFilter through NostrMessage::SubMsg, then Subscription.filters"
    ));
    // The event limit is checked for EVENT messages only.
    assert!(!record.constraints.iter().any(|c| c.site == authors.id
        && c.basis
            .as_deref()
            .is_some_and(|b| b.contains("max_event_bytes"))));
    // No stop is left at the list.
    assert!(!stop_at(&record, "src/subscription.rs", 53));
}

#[test]
fn a6_index_entry_sizes_and_margins() {
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let found = findings_at(&record, "src/repo/postgres_migration.rs", 298);
    assert_eq!(found.len(), 1);
    assert_eq!(
        sizes(found[0]),
        [
            ("ML-DSA-44", 80, 2640, 64),
            ("ML-DSA-65", 80, 3920, -1216),
            ("ML-DSA-87", 80, 5200, -2496)
        ]
    );
    assert_eq!(found[0].status, Status::Conditional);
    let violated: Vec<_> = found[0].sizes.iter().map(|r| r.violated).collect();
    assert_eq!(violated, [Some(false), Some(true), Some(true)]);
}

#[test]
fn a7_the_tag_value_index_is_a_finding() {
    // The relay stores the value of every single-letter tag. A value that
    // is not plain hex goes to column value as its bytes
    // (src/repo/postgres.rs:196), and that column is indexed
    // (postgres_migration.rs:124). The protocol table says the value of
    // an a tag is "<kind>:<key>:<d>". At its shortest, "0:<key>:", the
    // entry is 2,640 bytes with ML-DSA-44: 64 to spare. The second pilot
    // assessor counted "30023:<key>:" and got 2,648, 56 to spare. Either
    // way a real d value of a few dozen characters does not fit, and
    // ML-DSA-65 never does.
    use qs_model::{Action, Encoding, Status, StopReason};
    let Some(path) = relay() else { return };
    let record = record(&path);
    let at = |l: &qs_model::Location, line: u32| {
        l.file == "src/repo/postgres_migration.rs" && l.line_start == line
    };
    let sites: Vec<&qs_model::Site> = record
        .sites
        .iter()
        .filter(|s| at(&s.location, 124))
        .collect();
    assert_eq!(sites.len(), 2);
    let composite = sites
        .iter()
        .find(|s| s.multiplicity.overhead_per_entry == Some(3))
        .expect("the a tag's value");
    assert_eq!(
        (composite.action, composite.encoding),
        (Action::Index, Encoding::Hex)
    );
    let basis = composite.basis.as_deref().unwrap();
    assert!(
        basis.starts_with("Column value of table tag: its name does not say what it holds."),
        "{basis}"
    );
    assert!(
        basis.contains("written to this column at src/repo/postgres.rs:196"),
        "{basis}"
    );

    let finding = record
        .findings
        .iter()
        .find(|f| f.site == composite.id)
        .unwrap();
    assert_eq!(finding.status, Status::Conditional);
    assert_eq!(
        sizes(finding),
        [
            ("ML-DSA-44", 80, 2_640, 64),
            ("ML-DSA-65", 80, 3_920, -1_216),
            ("ML-DSA-87", 80, 5_200, -2_496)
        ]
    );
    assert!(finding
        .assumptions
        .iter()
        .any(|a| a.contains("counted in its shortest form: 3 characters besides the public key")));
    // The stop that said the column was passed over is gone.
    assert!(!record
        .stops
        .iter()
        .any(|s| s.reason == StopReason::NotAttempted
            && s.location.as_ref().is_some_and(|l| at(l, 124))));

    // The unique constraint added at line 255 holds the same column with
    // three others. The engine counts the one column and says the others
    // add to the entry; the second pilot assessor counted them and found
    // 16 bytes to spare.
    let unique: Vec<&qs_model::Site> = record
        .sites
        .iter()
        .filter(|s| at(&s.location, 255))
        .collect();
    assert_eq!(unique.len(), 3);
    assert!(unique.iter().all(|s| s.enclosing.as_deref()
        == Some("unique constraint of table tag, added by ALTER TABLE (event_id, name, value, value_hex)")));

    // A p tag's value is plain hex: decoded, it goes to value_hex, whose
    // index (line 169) has room at every level.
    let hex = record
        .sites
        .iter()
        .find(|s| at(&s.location, 169))
        .expect("value_hex");
    assert_eq!(hex.encoding, Encoding::Raw);
    let finding = record.findings.iter().find(|f| f.site == hex.id).unwrap();
    assert!(finding.sizes.iter().all(|row| row.violated == Some(false)));
}

#[test]
fn a8_path_and_query_length_with_the_key() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let found = findings_at(&record, "src/server.rs", 517);
    assert_eq!(found.len(), 2, "one per URL limit");
    for f in &found {
        assert_eq!(f.sizes[0].after, 2640);
        assert_eq!(f.status, qs_model::Status::Conditional);
        assert_eq!(f.impact_class, "I4");
    }
}

#[test]
fn a9_names_under_the_nip05_cap_are_a_finding() {
    // The names document is read as untyped JSON. The protocol table
    // recognises it by the URL built at nip05.rs:59 and says an entry is a
    // name and a key. The cap is defined inside the function that requests
    // that URL. Pilot: about 396 names with a 14-character name; counted
    // with a one-character name the engine gets 398.
    use qs_model::Status;
    let Some(path) = relay() else { return };
    let record = record(&path);
    let found = findings_at(&record, "src/nip05.rs", 59);
    assert_eq!(found.len(), 1);
    let finding = found[0];
    assert_eq!(finding.status, Status::Conditional);
    assert_eq!(finding.impact_class, "I4");
    assert_eq!(
        (
            finding.sizes[0].before.unwrap(),
            finding.sizes[0].after,
            finding.sizes[0].margin
        ),
        (71, 2_631, 398)
    );
    assert!(finding
        .arithmetic
        .contains("Limit: 1,048,576 bytes at src/nip05.rs:227"));
    let tied = record
        .constraints
        .iter()
        .find(|c| c.id == finding.constraints[0])
        .unwrap();
    let basis = tied.basis.as_deref().unwrap();
    assert!(
        basis.contains("is defined inside get_web_verification_res (src/nip05.rs:192)"),
        "{basis}"
    );
    assert!(
        basis.contains("calls to_url at src/nip05.rs:207, matched by name"),
        "{basis}"
    );
    assert!(basis.contains("the comparison was not traced"), "{basis}");
    // The cap itself is no longer a stop.
    assert!(!stop_at(&record, "src/nip05.rs", 227));
}

#[test]
fn a14_classes_the_engine_does_not_check_are_deferred() {
    use qs_model::ClassState;
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(record.impact_classes.len(), 14);
    for class in ["I5", "I6", "I7", "I8", "I9", "I10", "I11", "I12", "I14"] {
        let entry = record
            .impact_classes
            .iter()
            .find(|c| c.class == class)
            .unwrap();
        assert_eq!(entry.state, ClassState::Deferred, "{class}");
        assert!(!entry.reason.is_empty());
    }
    // Nothing is ever marked not applicable by the engine: that is a
    // person's judgement.
    assert!(record
        .impact_classes
        .iter()
        .all(|c| c.state != ClassState::NotApplicable));
}

#[test]
fn the_documents_render_from_the_relay_record() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let out = std::env::temp_dir().join(format!("qs-relay-docs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    write_record(&record, &path, &out).unwrap();
    let rendered = qs_cli::render_dir(&out).unwrap();
    assert_eq!(rendered.documents.len(), 5);
    let report = fs::read_to_string(out.join("06-impact-report.md")).unwrap();
    assert!(report.contains("| 80 | 2,640 | +64 | conditional |"));
    assert!(report.contains("| Findings | 0 established · 4 provisional · 17 conditional · 0 unresolved · 3 contradictory · 0 no impact found |"));
    assert!(report.contains(
        "57 in scope = 2 read in full + 0 in part + 38 searched + 0 skipped + 17 not examined"
    ));
    fs::remove_dir_all(&out).unwrap();
}

#[test]
fn the_self_test_on_the_relay_counts_its_misses() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    let test = qs_cli::selftest(&path, &record, target).unwrap();
    let rate = test.miss_rate();
    assert_eq!((rate.planted, rate.missed, rate.self_graded), (26, 2, true));
    // The checkout is only read: nothing planted is left in it.
    assert!(!path.join(qs_cli::PLANT_DIR).exists());
}

#[test]
fn the_event_parses_say_which_fields_they_read() {
    // First step of tracing: the key and the signature the relay verifies
    // are the event's own `pubkey` and `sig` fields.
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(
        site_at(&record, "src/event.rs", 360).subject.as_deref(),
        Some("self.sig")
    );
    assert_eq!(
        site_at(&record, "src/event.rs", 362).subject.as_deref(),
        Some("self.pubkey")
    );
}

#[test]
fn the_authors_of_a_filter_are_traced_to_the_event_key() {
    // Needed for A5. Nothing tells the engine that `authors` holds keys:
    // it follows the comparison in prefix_match back to Event.pubkey.
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(
        site_at(&record, "src/event.rs", 48).object,
        qs_model::Object::PublicKey
    );
    assert_eq!(
        site_at(&record, "src/event.rs", 57).object,
        qs_model::Object::Signature
    );
    let authors = site_at(&record, "src/subscription.rs", 53);
    assert_eq!(authors.object, qs_model::Object::PublicKey);
    assert_eq!(authors.multiplicity.collection.as_deref(), Some("authors"));
    assert_eq!(authors.multiplicity.overhead_per_entry, Some(3));
    let basis = authors.basis.as_deref().unwrap();
    assert!(basis
        .contains("starts_with at src/subscription.rs:293, called from src/subscription.rs:311"));
}

#[test]
fn the_event_key_is_followed_to_the_postgres_queries_and_a_log_line() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    // `pubkey_blob`, decoded from hex on line 100, is bound on line 110.
    let bound = site_at(&record, "src/repo/postgres.rs", 110);
    assert_eq!(bound.subject.as_deref(), Some("Event.pubkey"));
    assert_eq!(bound.encoding, qs_model::Encoding::Raw);
    let logged = site_at(&record, "src/conn.rs", 221);
    assert_eq!(logged.action, qs_model::Action::Log);
    // The log line takes part of the key; the site says what it went through.
    assert!(logged
        .basis
        .as_deref()
        .unwrap()
        .contains("after chars, then take"));
    let traced = record
        .sites
        .iter()
        .filter(|s| {
            s.subject.as_deref() == Some("Event.pubkey") && s.action != qs_model::Action::Index
        })
        .count();
    // Ten in the PostgreSQL code and the log line; eight in the SQLite
    // code and the bulk loader, where values are passed in params! lists.
    assert_eq!(traced, 18);
    let written = site_at(&record, "src/repo/sqlite.rs", 142);
    assert!(written
        .basis
        .as_deref()
        .unwrap()
        .contains("It is parameter 5 of the query at src/repo/sqlite.rs:141, which writes it to column author of table event"));
}

#[test]
fn the_record_names_the_version_of_the_protocol_table() {
    let Some(path) = relay() else { return };
    let record = record(&path);
    assert_eq!(
        record.tool.data_tables.protocols.as_deref(),
        Some(qs_data::protocols().version.as_str())
    );
    assert_eq!(
        record.tool.data_tables.library_limits.as_deref(),
        Some(qs_data::library_limits().version.as_str())
    );
}
