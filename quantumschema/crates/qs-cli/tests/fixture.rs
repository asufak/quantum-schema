//! Every detector against the made-up system in `tests/fixtures/limits`:
//! each planted case must be found and no near-miss reported.

use qs_cli::{assess, resolve_target};
use qs_model::{validate, Record};
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/limits")
}

fn record() -> Record {
    let record = assess(&root(), resolve_target("ML-DSA-44", &[]).unwrap()).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    record
}

/// The line carrying a marker such as `PLANT:sig-parse`, counted from 1.
fn line_of(file: &str, marker: &str) -> u32 {
    let text = fs::read_to_string(root().join(file)).unwrap();
    let hits: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| {
            l.split_whitespace()
                .any(|w| w.trim_end_matches("-->") == marker)
        })
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "marker {marker} must appear exactly once in {file}"
    );
    hits[0] as u32
}

/// The line just above the comment that carries a marker. Used where the
/// marked line cannot hold a comment of its own.
fn line_above(file: &str, marker: &str) -> u32 {
    line_of(file, marker) - 1
}

/// The constraints on the site at a marked line.
fn constraints_at<'a>(
    record: &'a Record,
    file: &str,
    marker: &str,
) -> Vec<&'a qs_model::Constraint> {
    let line = line_of(file, marker);
    let sites: Vec<&str> = record
        .sites
        .iter()
        .filter(|s| {
            s.location.file == file && s.location.line_start <= line && line <= s.location.line_end
        })
        .map(|s| s.id.as_str())
        .collect();
    assert!(!sites.is_empty(), "no site at {file}:{line} ({marker})");
    record
        .constraints
        .iter()
        .filter(|c| sites.contains(&c.site.as_str()))
        .collect()
}

fn no_site_at(record: &Record, file: &str, marker: &str) {
    let line = line_of(file, marker);
    assert!(
        !record
            .sites
            .iter()
            .any(|s| s.location.file == file && s.location.line_start == line),
        "{marker}: a near-miss at {file}:{line} was reported as a site"
    );
}

mod fixed_size_parses {
    use super::*;
    use qs_model::{ConstraintKind, ConstraintSource, Object, Operator, Unit};

    const FILE: &str = "src/verify.rs";

    #[test]
    fn the_signature_parse_is_a_site_with_a_fixed_size() {
        let record = record();
        let found = constraints_at(&record, FILE, "PLANT:sig-parse");
        assert_eq!(found.len(), 1);
        let c = found[0];
        assert_eq!(
            (c.operator, c.value, c.unit),
            (Operator::Exactly, 128, Unit::Characters)
        );
        assert_eq!(c.kind, ConstraintKind::Fixed);
        assert_eq!(c.source, ConstraintSource::KnownTypesTable);
        assert_eq!(
            c.table_row.as_deref(),
            Some("secp256k1/schnorr::Signature/from_str")
        );
        // The fixture locks secp256k1 0.21.3, the version the row was read at.
        assert_eq!(c.table_row_verified, Some(true));
    }

    #[test]
    fn the_key_parse_is_tied_to_the_use_of_the_library() {
        let record = record();
        assert_eq!(
            constraints_at(&record, FILE, "PLANT:key-parse")[0].value,
            64
        );
        let line = line_of(FILE, "PLANT:key-parse");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.line_start == line)
            .unwrap();
        assert_eq!(site.object, Object::PublicKey);
        let use_id = site.use_id.as_deref().expect("tied to a use");
        let owner = record.uses.iter().find(|u| u.id == use_id).unwrap();
        assert_eq!(owner.package.name, "secp256k1");
    }

    #[test]
    fn unwrap_directly_on_a_parse_is_incidental_and_still_a_site() {
        let record = record();
        let line = line_of(FILE, "PLANT:sig-unwrap");
        assert_eq!(constraints_at(&record, FILE, "PLANT:sig-unwrap").len(), 1);
        let hits: Vec<_> = record
            .incidental
            .iter()
            .filter(|x| x.location.line_start == line)
            .collect();
        assert_eq!(hits.len(), 1);
        assert!(hits[0].description.starts_with("unwrap() directly on"));
        assert_eq!(
            record.coverage.incidental_count,
            record.incidental.len() as u64
        );
    }

    #[test]
    fn an_unwrap_further_along_is_not_incidental() {
        let record = record();
        let line = line_of(FILE, "PLANT:sig-parse-handled");
        assert_eq!(
            constraints_at(&record, FILE, "PLANT:sig-parse-handled").len(),
            1
        );
        assert!(!record
            .incidental
            .iter()
            .any(|x| x.location.line_start == line));
    }

    #[test]
    fn other_from_str_calls_are_not_sites() {
        let record = record();
        no_site_at(&record, FILE, "NEAR:other-from-str");
        no_site_at(&record, FILE, "NEAR:local-type");
    }
}

mod length_leads {
    use super::*;

    const FILE: &str = "src/verify.rs";

    #[test]
    fn a_check_against_a_classical_size_is_a_lead_and_not_a_site() {
        let record = record();
        let line = line_of(FILE, "PLANT:len-64");
        let leads: Vec<_> = record
            .leads
            .iter()
            .filter(|l| l.location.line_start == line)
            .collect();
        assert_eq!(leads.len(), 1);
        assert_eq!(leads[0].value, 64);
        assert!(leads[0].note.contains("hex of 32 bytes"));
        assert!(leads[0].note.contains("raw 64 bytes"));
        assert!(leads[0].note.contains("Not tied to a key or signature"));
        no_site_at(&record, FILE, "PLANT:len-64");
    }

    #[test]
    fn other_numbers_and_comparisons_without_a_number_are_not_leads() {
        let record = record();
        for marker in ["NEAR:len-3", "NEAR:len-no-number"] {
            let line = line_of(FILE, marker);
            assert!(
                !record.leads.iter().any(|l| l.location.line_start == line),
                "{marker}"
            );
        }
    }

    #[test]
    fn a_lead_never_becomes_a_finding_on_its_own() {
        let record = record();
        let line = line_of(FILE, "PLANT:len-64");
        let lines_with_findings: Vec<u32> = record
            .findings
            .iter()
            .flat_map(|f| f.lines_to_read.iter())
            .filter(|l| l.file == FILE)
            .map(|l| l.line_start)
            .collect();
        assert!(!lines_with_findings.contains(&line));
    }
}

mod size_limits {
    use super::*;
    use qs_model::{ConstraintSource, Object, Operator, Unit};

    const FILE: &str = "src/config.rs";

    #[test]
    fn a_default_written_as_a_shift_is_evaluated() {
        let record = record();
        let found = constraints_at(&record, FILE, "PLANT:code-limit");
        let code: Vec<_> = found
            .iter()
            .filter(|c| c.source == ConstraintSource::Code)
            .collect();
        assert_eq!(code.len(), 1);
        assert_eq!(
            (code[0].operator, code[0].value, code[0].unit),
            (Operator::AtMost, 262_144, Unit::Bytes)
        );
        assert!(code[0].location.is_some());
    }

    #[test]
    fn a_limit_is_a_container_tied_to_no_use_and_says_why() {
        let record = record();
        let line = line_of(FILE, "PLANT:code-limit");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == FILE && s.location.line_start == line)
            .unwrap();
        assert_eq!(site.object, Object::Container);
        assert_eq!(site.use_id, None);
        assert!(site.basis.as_deref().unwrap().contains("max_event_bytes"));
    }

    #[test]
    fn a_constant_inside_a_function_is_found() {
        let record = record();
        assert_eq!(
            constraints_at(&record, FILE, "PLANT:const-limit")[0].value,
            1_048_576
        );
    }

    #[test]
    fn numbers_that_are_not_size_limits_are_left_alone() {
        let record = record();
        for marker in [
            "NEAR:not-a-size",
            "NEAR:no-bound-word",
            "NEAR:zero-means-unlimited",
            "NEAR:const-not-a-limit",
        ] {
            no_site_at(&record, FILE, marker);
        }
    }
}

mod configuration {
    use super::*;
    use qs_model::ConstraintSource;

    #[test]
    fn a_commented_default_joins_the_site_the_code_gave_the_setting() {
        let record = record();
        let on_code_site = constraints_at(&record, "src/config.rs", "PLANT:code-limit");
        let values: Vec<(u64, ConstraintSource)> =
            on_code_site.iter().map(|c| (c.value, c.source)).collect();
        assert_eq!(
            values,
            [
                (262_144, ConstraintSource::Code),
                (131_072, ConstraintSource::Documentation)
            ]
        );
        let documented = on_code_site[1].location.as_ref().unwrap();
        assert_eq!(documented.file, "config.toml");
        assert_eq!(
            documented.line_start,
            line_above("config.toml", "PLANT:config-limit")
        );
    }

    #[test]
    fn a_setting_with_no_counterpart_in_code_gets_its_own_site() {
        let record = record();
        let line = line_above("config.toml", "PLANT:config-only");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == "config.toml" && s.location.line_start == line)
            .expect("a site in config.toml");
        let c = record
            .constraints
            .iter()
            .find(|c| c.site == site.id)
            .unwrap();
        assert_eq!((c.value, c.source), (4096, ConstraintSource::Config));
    }

    #[test]
    fn a_limit_named_in_megabytes_is_counted_in_bytes_and_says_how() {
        let record = record();
        let line = line_above("config.toml", "PLANT:config-megabytes");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == "config.toml" && s.location.line_start == line)
            .expect("a site in config.toml");
        let c = record
            .constraints
            .iter()
            .find(|c| c.site == site.id)
            .unwrap();
        assert_eq!((c.value, c.unit), (2_000_000, qs_model::Unit::Bytes));
        let basis = site.basis.as_deref().unwrap();
        assert!(
            basis.ends_with("Its name gives the unit as megabytes: 2 is counted as 2000000 bytes, the smaller of two readings; by the other it is 2097152 bytes"),
            "{basis}"
        );
    }

    #[test]
    fn settings_that_are_not_size_limits_are_left_alone() {
        let record = record();
        let line = line_above("config.toml", "NEAR:config-not-a-size");
        assert!(!record.constraints.iter().any(|c| {
            c.location
                .as_ref()
                .is_some_and(|l| l.file == "config.toml" && l.line_start == line)
        }));
    }

    #[test]
    fn the_build_manifest_is_not_read_as_configuration() {
        assert!(!qs_cli::is_configuration("Cargo.toml"));
        assert!(!qs_cli::is_configuration("sub/rustfmt.toml"));
        assert!(qs_cli::is_configuration("config.toml"));
        assert!(qs_cli::is_configuration("deploy/.env"));
    }
}

mod sql {
    use super::*;
    use qs_model::{Action, ConstraintSource, Encoding, Object, StopReason, Unit};

    const PG: &str = "src/store_postgres.rs";
    const LITE: &str = "src/store_sqlite.rs";
    const FILE: &str = "migrations/postgres/001_delegation.sql";

    fn site_at<'a>(record: &'a Record, file: &str, marker: &str) -> &'a qs_model::Site {
        let line = line_of(file, marker);
        record
            .sites
            .iter()
            .find(|s| {
                s.location.file == file
                    && s.location.line_start <= line
                    && line <= s.location.line_end
            })
            .unwrap_or_else(|| panic!("no site at {file}:{line} ({marker})"))
    }

    #[test]
    fn a_text_primary_key_on_postgresql_meets_the_index_entry_limit() {
        let record = record();
        let site = site_at(&record, PG, "PLANT:pg-primary-key");
        assert_eq!(
            (site.object, site.action),
            (Object::PublicKey, Action::Index)
        );
        assert_eq!(
            site.enclosing.as_deref(),
            Some("primary key of table account")
        );
        assert_eq!(site.encoding, Encoding::Unknown);
        assert_eq!(site.use_id, None);
        assert!(site.basis.as_deref().unwrap().contains("by its name"));
        // From the column to the constraint that makes it a key.
        assert_eq!(site.location.line_end - site.location.line_start, 2);
        let found = constraints_at(&record, PG, "PLANT:pg-primary-key");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].value, found[0].unit), (2704, Unit::Bytes));
        assert_eq!(found[0].source, ConstraintSource::DefaultLimitsTable);
        assert_eq!(
            found[0].table_row.as_deref(),
            Some("postgresql/btree_index_entry")
        );
        assert_eq!(found[0].table_row_verified, Some(true));
    }

    #[test]
    fn an_index_on_a_binary_key_column_is_raw() {
        let record = record();
        let site = site_at(&record, PG, "PLANT:pg-index");
        assert_eq!(site.encoding, Encoding::Raw);
        assert_eq!(constraints_at(&record, PG, "PLANT:pg-index").len(), 1);
    }

    #[test]
    fn a_hash_index_is_a_site_without_the_btree_limit() {
        let record = record();
        assert_eq!(
            site_at(&record, PG, "PLANT:pg-hash-index").object,
            Object::Signature
        );
        assert!(constraints_at(&record, PG, "PLANT:pg-hash-index").is_empty());
    }

    #[test]
    fn sqlite_keys_are_sites_with_no_index_limit() {
        let record = record();
        for marker in ["PLANT:sqlite-primary-key", "PLANT:sqlite-index"] {
            site_at(&record, LITE, marker);
            assert!(constraints_at(&record, LITE, marker).is_empty(), "{marker}");
        }
    }

    #[test]
    fn a_declared_length_in_a_sql_file_is_a_constraint() {
        let record = record();
        let key: Vec<_> = constraints_at(&record, FILE, "PLANT:sql-file-length")
            .into_iter()
            .filter(|c| c.source == ConstraintSource::Schema)
            .collect();
        assert_eq!((key[0].value, key[0].unit), (64, Unit::Characters));
        let sig = constraints_at(&record, FILE, "PLANT:sql-file-sig-length");
        assert_eq!(sig[0].value, 128);
        no_site_at(&record, FILE, "NEAR:sql-file-length-not-a-key");
    }

    #[test]
    fn a_unique_index_in_a_sql_file_gets_the_limit() {
        let record = record();
        let site = site_at(&record, FILE, "PLANT:sql-file-unique");
        assert!(site
            .enclosing
            .as_deref()
            .unwrap()
            .starts_with("unique index delegation_key_idx"));
        assert_eq!(
            constraints_at(&record, FILE, "PLANT:sql-file-unique")[0].value,
            2704
        );
    }

    #[test]
    fn columns_not_named_for_a_key_and_plain_queries_are_left_alone() {
        let record = record();
        no_site_at(&record, PG, "NEAR:pg-index-not-a-key");
        no_site_at(&record, PG, "NEAR:query-not-a-definition");
    }

    #[test]
    fn a_definition_that_cannot_be_read_is_a_stop() {
        let record = record();
        let line = line_of(LITE, "PLANT:sql-unread");
        let stop = record
            .stops
            .iter()
            .find(|s| {
                s.location
                    .as_ref()
                    .is_some_and(|l| l.file == LITE && l.line_start == line)
            })
            .expect("a stop at the unreadable definition");
        assert_eq!(stop.reason, StopReason::UnsupportedForm);
    }
}

mod test_code {
    use super::*;

    const FILE: &str = "src/config.rs";

    #[test]
    fn values_and_parses_in_test_code_are_not_the_systems() {
        let record = record();
        no_site_at(&record, FILE, "NEAR:test-value");
        no_site_at(&record, FILE, "NEAR:test-parse");
        // The real default keeps exactly its two bounds.
        assert_eq!(constraints_at(&record, FILE, "PLANT:code-limit").len(), 2);
    }

    #[test]
    fn whole_directories_of_tests_are_recognised() {
        assert!(qs_cli::is_test_path("tests/conn.rs"));
        assert!(qs_cli::is_test_path("crates/a/tests/it.rs"));
        assert!(!qs_cli::is_test_path("src/attestation.rs"));
    }
}

mod urls {
    use super::*;
    use qs_model::{Action, Object};

    const FILE: &str = "src/pages.rs";

    #[test]
    fn a_key_in_a_query_string_is_a_site_inside_a_long_literal() {
        let record = record();
        let line = line_of(FILE, "PLANT:url-key");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == FILE && s.location.line_start == line)
            .expect("a site on the line of the link, not on the line the literal starts");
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
    fn a_key_joined_to_text_that_ends_with_the_parameter_is_a_site() {
        let record = record();
        let line = line_of(FILE, "PLANT:url-joined");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == FILE && s.location.line_start == line)
            .expect("a site at the joined URL");
        assert_eq!(site.action, qs_model::Action::Embed);
        assert_eq!(
            site.enclosing.as_deref(),
            Some("URL query string: /balance?pubkey=")
        );
        assert_eq!(site.multiplicity.overhead_per_entry, Some(16));
        assert!(site.basis.as_deref().unwrap().contains("joined to it"));
        no_site_at(&record, FILE, "NEAR:url-fixed-value");
    }

    #[test]
    fn it_carries_the_strictest_and_the_most_permissive_common_limit() {
        let record = record();
        let found = constraints_at(&record, FILE, "PLANT:url-key");
        let rows: Vec<(&str, u64)> = found
            .iter()
            .map(|c| (c.table_row.as_deref().unwrap(), c.value))
            .collect();
        assert_eq!(rows, [("http/url-low", 2000), ("http/url-high", 8000)]);
        // The strict figure is folklore; the permissive one is RFC 9110's.
        let verified: Vec<_> = found.iter().map(|c| c.table_row_verified).collect();
        assert_eq!(verified, [Some(false), Some(true)]);
    }

    #[test]
    fn other_parameters_and_text_that_is_not_a_url_are_left_alone() {
        let record = record();
        no_site_at(&record, FILE, "NEAR:url-not-a-key");
        no_site_at(&record, FILE, "NEAR:not-a-url");
    }
}

mod findings {
    use super::*;
    use qs_model::{ClassState, Status, StopReason};

    fn finding_at<'a>(record: &'a Record, file: &str, marker: &str) -> Vec<&'a qs_model::Finding> {
        let line = line_of(file, marker);
        let sites: Vec<&str> = record
            .sites
            .iter()
            .filter(|s| {
                s.location.file == file
                    && s.location.line_start <= line
                    && line <= s.location.line_end
            })
            .map(|s| s.id.as_str())
            .collect();
        record
            .findings
            .iter()
            .filter(|f| sites.contains(&f.site.as_str()))
            .collect()
    }

    #[test]
    fn a_fixed_size_parse_is_a_provisional_finding_with_its_arithmetic() {
        let record = record();
        let found = finding_at(&record, "src/verify.rs", "PLANT:sig-parse");
        assert_eq!(found.len(), 1);
        let f = found[0];
        // The library row is verified for the locked version and the
        // ML-DSA sizes against FIPS 204: nothing is left to assume. It
        // stays provisional until a person reads the line.
        assert_eq!(f.status, Status::Provisional);
        assert_eq!(
            (
                f.sizes[0].before.unwrap(),
                f.sizes[0].after,
                f.sizes[0].margin
            ),
            (128, 4840, -4712)
        );
        assert!(f.arithmetic.contains("Margin 128 - 4,840 = -4,712."));
        assert!(f.assumptions.is_empty(), "{:#?}", f.assumptions);
        assert!(!f.lines_to_read.is_empty());
        assert!(f.use_id.is_some());
    }

    #[test]
    fn the_postgresql_key_borrows_size_and_encoding_from_the_parse_sites() {
        let record = record();
        let found = finding_at(&record, "src/store_postgres.rs", "PLANT:pg-primary-key");
        assert_eq!(found.len(), 1);
        let f = found[0];
        assert_eq!(
            (
                f.sizes[0].before.unwrap(),
                f.sizes[0].after,
                f.sizes[0].margin
            ),
            (80, 2640, 64)
        );
        assert_eq!(f.sizes[0].violated, Some(false));
        assert!(f
            .assumptions
            .iter()
            .any(|a| a.contains("Found by name and not traced")));
        assert!(f.assumptions.iter().any(|a| a.contains("parsed at")));
        assert_eq!(f.use_id, None);
    }

    #[test]
    fn the_url_gets_one_finding_per_limit() {
        let record = record();
        let found = finding_at(&record, "src/pages.rs", "PLANT:url-key");
        let margins: Vec<i64> = found.iter().map(|f| f.sizes[0].margin).collect();
        assert_eq!(margins, [-640, 5360]);
        assert!(found.iter().all(|f| f.impact_class == "I4"));
    }

    #[test]
    fn code_and_configuration_disagreeing_is_contradictory() {
        let record = record();
        let found = finding_at(&record, "src/config.rs", "PLANT:code-limit");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].status, Status::Contradictory);
        assert_eq!(found[0].constraints.len(), 2);
        assert_eq!(record.coverage.findings_by_status.contradictory, 1);
    }

    #[test]
    fn a_limit_with_one_value_is_a_stop_for_tracing_and_not_a_finding() {
        let record = record();
        assert!(finding_at(&record, "src/config.rs", "PLANT:const-limit").is_empty());
        let line = line_of("src/config.rs", "PLANT:const-limit");
        assert!(record.stops.iter().any(|s| {
            s.reason == StopReason::GenericContainer
                && s.location
                    .as_ref()
                    .is_some_and(|l| l.file == "src/config.rs" && l.line_start == line)
        }));
    }

    #[test]
    fn sites_without_a_limit_have_no_finding() {
        let record = record();
        assert!(finding_at(&record, "src/store_sqlite.rs", "PLANT:sqlite-index").is_empty());
        assert!(finding_at(&record, "src/store_postgres.rs", "PLANT:pg-hash-index").is_empty());
    }

    #[test]
    fn nothing_is_established_and_the_counts_match() {
        let record = record();
        let counts = record.coverage.findings_by_status;
        assert_eq!(counts.established, 0);
        assert_eq!(
            counts.provisional
                + counts.conditional
                + counts.unresolved
                + counts.contradictory
                + counts.no_impact_found,
            record.findings.len() as u64
        );
    }

    #[test]
    fn classes_the_engine_does_not_check_are_deferred_with_a_reason() {
        let record = record();
        let state = |class: &str| {
            record
                .impact_classes
                .iter()
                .find(|c| c.class == class)
                .unwrap()
                .state
        };
        for class in ["I1", "I3", "I4"] {
            assert_eq!(state(class), ClassState::Checked, "{class}");
        }
        for class in [
            "I2", "I5", "I6", "I7", "I8", "I9", "I10", "I11", "I12", "I13", "I14",
        ] {
            assert_eq!(state(class), ClassState::Deferred, "{class}");
        }
        assert!(record.impact_classes.iter().all(|c| !c.reason.is_empty()));
    }
}

mod subjects {
    use super::*;

    #[test]
    fn a_parse_site_says_what_it_parses() {
        let record = record();
        let line = line_of("src/verify.rs", "PLANT:sig-parse");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == "src/verify.rs" && s.location.line_start == line)
            .unwrap();
        let subject = site.subject.as_deref().expect("a parse has a subject");
        let text = fs::read_to_string(root().join("src/verify.rs")).unwrap();
        let source_line: String = text
            .lines()
            .nth(line as usize - 1)
            .unwrap()
            .split_whitespace()
            .collect();
        assert!(
            source_line.contains(subject),
            "{subject} is not on line {line}"
        );
    }

    #[test]
    fn a_limit_site_is_named_for_its_setting_and_other_named_sites_have_no_subject() {
        let record = record();
        for site in record.sites.iter().filter(|s| s.use_id.is_none()) {
            if site.object == qs_model::Object::Container {
                let name = site.subject.as_deref().expect("a limit has a name");
                assert!(site.basis.as_deref().unwrap().contains(name), "{name}");
            } else if !site
                .basis
                .as_deref()
                .unwrap_or("")
                .contains("rotocol table")
            {
                assert!(site.subject.is_none(), "{}", site.id);
            }
        }
    }
}

mod fields {
    use super::*;
    use qs_model::{Action, BoundedBy, Encoding, Object};

    fn field_site<'a>(
        record: &'a qs_model::Record,
        file: &str,
        marker: &str,
    ) -> &'a qs_model::Site {
        let line = line_of(file, marker);
        record
            .sites
            .iter()
            .find(|s| s.location.file == file && s.location.line_start == line)
            .unwrap_or_else(|| panic!("no site at {marker}"))
    }

    #[test]
    fn the_fields_a_parse_reads_are_sites_tied_to_the_parse() {
        let record = record();
        let key = field_site(&record, "src/verify.rs", "PLANT:field-parsed-key");
        assert_eq!(
            (key.object, key.action, key.encoding),
            (Object::PublicKey, Action::Transport, Encoding::Hex)
        );
        let parse = field_site(&record, "src/verify.rs", "PLANT:key-parse");
        assert_eq!(key.use_id, parse.use_id);
        assert!(key
            .basis
            .as_deref()
            .unwrap()
            .contains(&format!("is what {} parses", parse.id)));
        let sig = field_site(&record, "src/verify.rs", "PLANT:field-parsed-sig");
        assert_eq!(sig.object, Object::Signature);
        no_site_at(&record, "src/verify.rs", "NEAR:field-nothing-parses");
    }

    #[test]
    fn a_list_compared_with_a_key_field_through_a_call_holds_keys() {
        let record = record();
        let site = field_site(&record, "src/filter.rs", "PLANT:list-compared");
        assert_eq!(
            (site.object, site.encoding),
            (Object::PublicKey, Encoding::Hex)
        );
        assert_eq!(site.multiplicity.collection.as_deref(), Some("authors"));
        assert_eq!(site.multiplicity.bounded_by, BoundedBy::Unknown);
        assert_eq!(site.multiplicity.overhead_per_entry, Some(3));
        // The basis cites the comparison and the call it was reached by.
        let basis = site.basis.as_deref().unwrap();
        let comparison = line_of("src/filter.rs", "PLANT:comparison");
        let call = line_of("src/filter.rs", "PLANT:call");
        assert!(
            basis.contains(&format!("starts_with at src/filter.rs:{comparison}")),
            "{basis}"
        );
        assert!(
            basis.contains(&format!("called from src/filter.rs:{call}")),
            "{basis}"
        );
        assert!(basis.contains("or parts of them"));
    }

    #[test]
    fn a_single_field_compared_directly() {
        let record = record();
        let site = field_site(&record, "src/filter.rs", "PLANT:field-compared");
        assert_eq!(site.multiplicity, qs_model::Multiplicity::single());
        assert!(site
            .basis
            .as_deref()
            .unwrap()
            .contains("== at src/filter.rs:"));
    }

    #[test]
    fn fields_tied_to_nothing_are_not_sites() {
        let record = record();
        no_site_at(&record, "src/filter.rs", "NEAR:list-not-compared");
        no_site_at(
            &record,
            "src/filter.rs",
            "NEAR:compared-with-a-field-nothing-parses",
        );
    }

    #[test]
    fn a_traced_field_is_followed_to_a_query_parameter_and_a_log_line() {
        let record = record();
        let bound = field_site(&record, "src/filter.rs", "PLANT:used-in-query");
        assert_eq!(
            (bound.object, bound.action),
            (Object::PublicKey, Action::Transport)
        );
        // Hex was decoded on the way: the parameter is the raw key.
        assert_eq!(bound.encoding, Encoding::Raw);
        assert_eq!(bound.subject.as_deref(), Some("Event.pubkey"));
        assert_eq!(
            bound.enclosing.as_deref(),
            Some("parameter of a database query")
        );
        let basis = bound.basis.as_deref().unwrap();
        assert!(basis.contains("after hex::decode, then ok"), "{basis}");
        assert!(
            basis.contains("which writes it to column pub_key of table event"),
            "{basis}"
        );

        let sig = field_site(&record, "src/filter.rs", "PLANT:used-sig");
        assert_eq!(
            (sig.object, sig.encoding),
            (Object::Signature, Encoding::Hex)
        );
        let logged = field_site(&record, "src/filter.rs", "PLANT:used-logged");
        assert_eq!(
            (logged.action, logged.encoding),
            (Action::Log, Encoding::Hex)
        );
        no_site_at(&record, "src/filter.rs", "NEAR:used-field-nothing-parses");
    }

    #[test]
    fn field_sites_make_no_findings_unless_a_limit_is_tied_to_them() {
        let record = record();
        let fields: Vec<&qs_model::Site> = record
            .sites
            .iter()
            .filter(|s| matches!(s.action, Action::Transport | Action::Log))
            .collect();
        // Four fields, six uses of them, the protocol table's list,
        // three uses of a tag's value, and the names document.
        assert_eq!(fields.len(), 15);
        for site in fields {
            let limited = record.constraints.iter().any(|c| c.site == site.id);
            let found = record.findings.iter().any(|f| f.site == site.id);
            assert_eq!(limited, found, "{}", site.id);
        }
    }
}

mod protocol {
    use super::*;
    use qs_model::{Action, Encoding, Object};

    const FILE: &str = "src/nostr.rs";

    #[test]
    fn a_struct_with_the_fields_of_a_nostr_event_gets_a_list_of_p_tags() {
        let record = record();
        let line = line_of(FILE, "PLANT:protocol-p-tags");
        let site = record
            .sites
            .iter()
            .find(|s| s.location.file == FILE && s.location.line_start == line)
            .expect("a site at the tags field");
        assert_eq!(
            (site.object, site.action, site.encoding),
            (Object::PublicKey, Action::Transport, Encoding::Hex)
        );
        assert_eq!(
            site.multiplicity.collection.as_deref(),
            Some("tags (p tags)")
        );
        assert_eq!(site.multiplicity.overhead_per_entry, Some(9));
        assert_eq!(site.enclosing.as_deref(), Some("field of Note"));
        // It says where the rule comes from, and that the code does not say it.
        let basis = site.basis.as_deref().unwrap();
        assert!(
            basis.starts_with("Protocol table: Note has the fields of a Nostr event"),
            "{basis}"
        );
        assert!(basis.contains("row nostr/event/tag-p, read in its source"));
        assert!(basis.contains("The code itself does not say so"));
    }

    #[test]
    fn a_struct_without_every_field_or_whose_tags_are_not_a_list_is_left_alone() {
        let record = record();
        no_site_at(&record, FILE, "NEAR:protocol-fields-missing");
        no_site_at(&record, FILE, "NEAR:protocol-field-not-a-list");
        // The Event of src/verify.rs has three of the seven fields.
        assert_eq!(
            record
                .sites
                .iter()
                .filter(|s| s.multiplicity.collection.is_some()
                    && s.basis.as_deref().is_some_and(
                        |b| b.starts_with("Protocol table") && b.contains("has the fields of")
                    ))
                .count(),
            1
        );
    }

    #[test]
    fn a_list_tied_to_no_limit_gets_a_capacity_stop_not_a_finding() {
        // Nothing parses a text into a type that holds the Filter of
        // src/filter.rs, so its authors list is tied to no limit.
        let record = record();
        let line = line_of("src/filter.rs", "PLANT:list-compared");
        let stop = record
            .stops
            .iter()
            .find(|s| {
                s.location
                    .as_ref()
                    .is_some_and(|l| l.file == "src/filter.rs" && l.line_start == line)
            })
            .expect("a stop at the list");
        assert!(stop
            .note
            .contains("An entry is 64 + 3 = 67 today, 2,624 + 3 = 2,627 with ML-DSA-44"));
        assert!(stop.note.contains("so this is not a finding"));
    }
}

mod column_links {
    use super::*;
    use qs_model::{Action, Encoding, Object, Status, StopReason};

    fn at<'a>(record: &'a qs_model::Record, marker: &str) -> Option<&'a qs_model::Site> {
        let line = line_of("src/store_postgres.rs", marker);
        record
            .sites
            .iter()
            .find(|s| s.location.file == "src/store_postgres.rs" && s.location.line_start == line)
    }

    #[test]
    fn a_traced_key_written_to_an_indexed_column_makes_the_column_a_site() {
        let record = record();
        let site = at(&record, "PLANT:pg-index-traced").expect("a site at the index");
        assert_eq!(
            (site.object, site.action),
            (Object::PublicKey, Action::Index)
        );
        // hex::decode on the way: the column holds the raw key.
        assert_eq!(site.encoding, Encoding::Raw);
        assert!(site.use_id.is_some());
        let basis = site.basis.as_deref().unwrap();
        let bound = line_of("src/filter.rs", "PLANT:written-to-unnamed-column");
        assert!(
            basis.starts_with(
                "Column target of table mention: its name does not say what it holds."
            ),
            "{basis}"
        );
        assert!(
            basis.contains(&format!(
                "written to this column at src/filter.rs:{bound} ("
            )),
            "{basis}"
        );
        // filter.rs does not say which database it talks to.
        assert!(
            basis.contains("the table is matched by its name alone"),
            "{basis}"
        );

        // The index's limit applies, and the finding says how the site was found.
        let finding = record
            .findings
            .iter()
            .find(|f| f.site == site.id)
            .expect("a finding");
        assert_eq!(finding.status, Status::Conditional);
        assert!(finding
            .assumptions
            .iter()
            .any(|a| a.starts_with("How the site was found. Column target")));
        // The stop that said the column was passed over is gone.
        assert!(!record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::NotAttempted
                && s.location.as_ref() == Some(&site.location)));
    }

    #[test]
    fn an_indexed_column_nothing_traced_is_written_to_stays_a_stop() {
        let record = record();
        assert!(at(&record, "NEAR:pg-index-nothing-traced-to").is_none());
        let line = line_of("src/store_postgres.rs", "NEAR:pg-index-nothing-traced-to");
        assert!(record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::NotAttempted
                && s.location.as_ref().is_some_and(|l| l.line_start == line)));
        // The value bound there sits inside lower(…), which is not read.
        let bound_line = line_of("src/filter.rs", "NEAR:placeholder-inside-an-expression");
        let bound = record
            .sites
            .iter()
            .find(|s| s.location.file == "src/filter.rs" && s.location.line_start == bound_line)
            .expect("a site where the signature is bound");
        assert!(bound
            .basis
            .as_deref()
            .unwrap()
            .contains("which column that is was not worked out from the query's text"));
    }

    #[test]
    fn a_column_found_by_name_says_when_a_traced_value_reaches_it_too() {
        let record = record();
        let site = at(&record, "PLANT:pg-index").unwrap();
        let basis = site.basis.as_deref().unwrap();
        assert!(basis.starts_with("Column pub_key of table event: taken to hold a public key by its name. Also traced:"), "{basis}");
    }

    #[test]
    fn a_value_in_a_params_list_is_followed_to_its_column() {
        let record = record();
        let line = line_of("src/store_sqlite.rs", "PLANT:params-list");
        let bound = record
            .sites
            .iter()
            .find(|s| s.location.file == "src/store_sqlite.rs" && s.location.line_start == line)
            .expect("a site at the params! list");
        assert_eq!(bound.encoding, Encoding::Raw);
        assert!(bound
            .basis
            .as_deref()
            .unwrap()
            .contains("which writes it to column author of table seen"));
        // SQLite has no limit on an index entry: a site and no finding.
        let index = line_of("src/store_sqlite.rs", "PLANT:sqlite-index-traced");
        let column = record
            .sites
            .iter()
            .find(|s| s.location.file == "src/store_sqlite.rs" && s.location.line_start == index)
            .expect("a site at the index");
        assert_eq!(
            (column.object, column.action),
            (Object::PublicKey, Action::Index)
        );
        assert!(!record.constraints.iter().any(|c| c.site == column.id));
        assert!(!record.findings.iter().any(|f| f.site == column.id));
    }

    #[test]
    fn stop_ids_still_run_in_order() {
        let record = record();
        for (index, stop) in record.stops.iter().enumerate() {
            assert_eq!(stop.id, format!("T-{}", index + 1));
        }
    }
}

mod tag_values {
    use super::*;
    use qs_model::{Action, Encoding, Object};

    fn sites_at<'a>(
        record: &'a qs_model::Record,
        file: &str,
        marker: &str,
    ) -> Vec<&'a qs_model::Site> {
        let line = line_of(file, marker);
        record
            .sites
            .iter()
            .filter(|s| s.location.file == file && s.location.line_start == line)
            .collect()
    }

    #[test]
    fn the_value_of_a_tag_is_followed_to_where_it_is_bound() {
        let record = record();
        // As text, the value may be a p tag's key or an a tag's longer text.
        let text = sites_at(&record, "src/nostr.rs", "PLANT:tag-value-as-text");
        let forms: Vec<(Encoding, Option<u64>)> = text
            .iter()
            .map(|s| (s.encoding, s.multiplicity.overhead_per_entry))
            .collect();
        assert_eq!(forms, [(Encoding::Hex, None), (Encoding::Hex, Some(3))]);
        for site in &text {
            assert_eq!(
                (site.object, site.action),
                (Object::PublicKey, Action::Transport)
            );
            let basis = site.basis.as_deref().unwrap();
            assert!(
                basis.starts_with("Protocol table: Note has the fields of a Nostr event"),
                "{basis}"
            );
            assert!(
                basis.contains("which writes it to column value of table label"),
                "{basis}"
            );
            assert!(
                basis.contains("conditions around this line were not evaluated"),
                "{basis}"
            );
        }
        assert!(text[1]
            .basis
            .as_deref()
            .unwrap()
            .contains("value of an a tag: the object inside a longer text, at its shortest 0:…:"));
        // Decoded from hex, only a value that is a key alone can arrive.
        let decoded = sites_at(&record, "src/nostr.rs", "PLANT:tag-value-decoded");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].encoding, Encoding::Raw);
        assert!(decoded[0]
            .basis
            .as_deref()
            .unwrap()
            .contains("value of a p tag"));
        // Position 0 is the tag's name: the table has no row for it.
        assert!(sites_at(&record, "src/nostr.rs", "NEAR:tag-position-with-no-row").is_empty());
    }

    #[test]
    fn the_columns_it_is_written_to_get_one_site_for_each_form() {
        let record = record();
        let value = sites_at(&record, "src/store_postgres.rs", "PLANT:pg-index-tag-value");
        assert_eq!(value.len(), 2);
        let margin = |site: &qs_model::Site| {
            let finding = record
                .findings
                .iter()
                .find(|f| f.site == site.id)
                .expect("a finding");
            (
                finding.sizes[0].before.unwrap(),
                finding.sizes[0].after,
                finding.sizes[0].margin,
            )
        };
        // A key in hex alone, and "0:<key>:": both round up to 2,640.
        assert_eq!(margin(value[0]), (80, 2_640, 64));
        assert_eq!(margin(value[1]), (80, 2_640, 64));
        let composite = record
            .findings
            .iter()
            .find(|f| f.site == value[1].id)
            .unwrap();
        assert!(
            composite
                .arithmetic
                .contains("data 2,624 + 3 = 2,627: 8 + 4 + 2,627 = 2,639 -> 2,640"),
            "{}",
            composite.arithmetic
        );
        assert!(composite.assumptions.iter().any(
            |a| a.contains("counted in its shortest form: 3 characters besides the public key")
        ));

        let hex = sites_at(
            &record,
            "src/store_postgres.rs",
            "PLANT:pg-index-tag-value-hex",
        );
        assert_eq!(hex.len(), 1);
        assert_eq!(hex[0].encoding, Encoding::Raw);
        assert_eq!(margin(hex[0]), (48, 1_328, 1_376));
    }
}

mod altered_tables {
    use super::*;
    use qs_model::StopReason;

    const FILE: &str = "src/store_postgres.rs";

    #[test]
    fn a_unique_constraint_added_later_is_an_index_like_any_other() {
        let record = record();
        let line = line_of(FILE, "PLANT:pg-unique-added");
        let sites: Vec<&qs_model::Site> = record
            .sites
            .iter()
            .filter(|s| s.location.file == FILE && s.location.line_start == line)
            .collect();
        // The tag value written to column value, in its two forms.
        assert_eq!(sites.len(), 2);
        for site in &sites {
            assert_eq!(
                site.enclosing.as_deref(),
                Some("unique constraint of table label, added by ALTER TABLE (note_id, value)")
            );
            let finding = record
                .findings
                .iter()
                .find(|f| f.site == site.id)
                .expect("a finding");
            assert!(finding
                .assumptions
                .iter()
                .any(|a| a.contains("other columns of the same key or index add to the entry")));
        }
        // The other column of the constraint is not named for a key.
        assert!(record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::NotAttempted
                && s.location.as_ref().is_some_and(|l| l.line_start == line)
                && s.note.contains("column note_id (type bytea)")));
    }

    #[test]
    fn the_type_of_a_column_added_later_is_known() {
        let record = record();
        let line = line_of(FILE, "NEAR:pg-added-column-nothing-traced-to");
        let stop = record
            .stops
            .iter()
            .find(|s| {
                s.location
                    .as_ref()
                    .is_some_and(|l| l.file == FILE && l.line_start == line)
            })
            .expect("a stop at the index");
        assert!(
            stop.note.contains("column extra (type text)"),
            "{}",
            stop.note
        );
    }
}

mod documents {
    use super::*;
    use qs_model::{BoundedBy, Object, Status, StopReason};

    const FILE: &str = "src/names.rs";

    fn names(record: &qs_model::Record) -> &qs_model::Site {
        let line = line_of(FILE, "PLANT:document-url");
        record
            .sites
            .iter()
            .find(|s| s.location.file == FILE && s.location.line_start == line)
            .expect("a site at the URL")
    }

    #[test]
    fn a_document_is_recognised_by_the_path_of_its_url() {
        let record = record();
        let site = names(&record);
        assert_eq!(site.object, Object::PublicKey);
        assert_eq!(site.multiplicity.overhead_per_entry, Some(7));
        assert_eq!(
            site.multiplicity.collection.as_deref(),
            Some("names (NIP-05 names document)")
        );
        let basis = site.basis.as_deref().unwrap();
        assert!(basis.starts_with("Protocol table: the text /.well-known/nostr.json is the URL of a NIP-05 names document (row nostr/nip05/names, read in its source)"), "{basis}");
        assert!(basis.contains("The code names no type for the document"));
    }

    #[test]
    fn the_limit_defined_where_it_is_requested_bounds_its_entries() {
        let record = record();
        let site = names(&record);
        assert_eq!(site.multiplicity.bounded_by, BoundedBy::Bytes);
        let tied: Vec<&qs_model::Constraint> = record
            .constraints
            .iter()
            .filter(|c| c.site == site.id)
            .collect();
        assert_eq!(tied.len(), 1);
        assert_eq!(tied[0].value, 512 * 1024);
        let basis = tied[0].basis.as_deref().unwrap();
        let requested = line_of(FILE, "PLANT:document-requested");
        assert!(
            basis.starts_with("Limit MAX_NAMES_RESPONSE_BYTES ("),
            "{basis}"
        );
        assert!(basis.contains("is defined inside verify ("), "{basis}");
        assert!(
            basis.contains(&format!(
                "calls to_url at {FILE}:{requested}, matched by name to the one function so named"
            )),
            "{basis}"
        );
        assert!(basis.contains("the comparison was not traced"), "{basis}");

        let finding = record
            .findings
            .iter()
            .find(|f| f.site == site.id)
            .expect("a finding");
        assert_eq!(finding.status, Status::Conditional);
        // 524,288 / (2,624 + 7) = 199.
        assert_eq!(
            (
                finding.sizes[0].before.unwrap(),
                finding.sizes[0].after,
                finding.sizes[0].margin
            ),
            (71, 2_631, 199)
        );
        // The limit is no longer reported as bounding nothing known.
        let limit = line_of(FILE, "PLANT:document-limit");
        assert!(!record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::GenericContainer
                && s.location
                    .as_ref()
                    .is_some_and(|l| l.file == FILE && l.line_start == limit)));
    }

    #[test]
    fn a_limit_in_a_function_that_requests_nothing_is_not_tied() {
        let record = record();
        let line = line_of(FILE, "NEAR:limit-where-nothing-is-requested");
        assert!(!record.constraints.iter().any(|c| c
            .basis
            .as_deref()
            .is_some_and(|b| b.contains("MAX_AVATAR_BYTES"))));
        assert!(record
            .stops
            .iter()
            .any(|s| s.reason == StopReason::GenericContainer
                && s.location
                    .as_ref()
                    .is_some_and(|l| l.file == FILE && l.line_start == line)));
    }
}

mod limit_links {
    use super::*;
    use qs_model::{BoundedBy, ConstraintSource, Status};

    fn tags(record: &qs_model::Record) -> &qs_model::Site {
        let line = line_of("src/nostr.rs", "PLANT:protocol-p-tags");
        record
            .sites
            .iter()
            .find(|s| s.location.file == "src/nostr.rs" && s.location.line_start == line)
            .unwrap()
    }

    #[test]
    fn the_limit_checked_on_the_message_is_tied_to_the_list_inside_it() {
        let record = record();
        let tags = tags(&record);
        assert_eq!(tags.multiplicity.bounded_by, BoundedBy::Bytes);
        let tied: Vec<&qs_model::Constraint> = record
            .constraints
            .iter()
            .filter(|c| c.site == tags.id)
            .collect();
        let code = tied
            .iter()
            .find(|c| c.source == ConstraintSource::Code)
            .expect("the code's limit");
        assert_eq!(code.value, 262_144);
        assert_eq!(
            code.location.as_ref().unwrap().line_start,
            line_of("src/config.rs", "PLANT:code-limit")
        );
        // The chain names every step it took.
        let basis = code.basis.as_deref().unwrap();
        let at = |marker: &str| format!("src/inbox.rs:{}", line_of("src/inbox.rs", marker));
        assert!(basis.starts_with("Limit max_event_bytes ("), "{basis}");
        assert!(
            basis.contains(&format!("passed on at {}", at("PLANT:limit-passed"))),
            "{basis}"
        );
        assert!(
            basis.contains(&format!(
                "compared with it at {} (length > limit)",
                at("PLANT:length-check")
            )),
            "{basis}"
        );
        assert!(
            basis.contains("inside a match on Incoming::Post"),
            "{basis}"
        );
        assert!(
            basis.contains(&format!(
                "parsed into Incoming at {}",
                at("PLANT:parsed-into")
            )),
            "{basis}"
        );
        assert!(
            basis.contains("Incoming holds Note through Incoming::Post, then PostCmd.note"),
            "{basis}"
        );
        assert!(basis.contains("Taken on trust"));
    }

    #[test]
    fn the_tied_list_is_a_conditional_capacity_finding() {
        let record = record();
        let tags = tags(&record);
        let findings: Vec<&qs_model::Finding> = record
            .findings
            .iter()
            .filter(|f| f.site == tags.id)
            .collect();
        assert!(!findings.is_empty());
        for finding in &findings {
            assert_eq!(finding.status, Status::Conditional);
            assert_eq!(finding.impact_class, "I4");
        }
        // Nothing parses the Note's own key, so only the entries count:
        // 262,144 / 2,633 = 99.
        let code = findings
            .iter()
            .find(|f| f.arithmetic.contains("Limit: 262,144 bytes"))
            .unwrap();
        assert_eq!(
            (
                code.sizes[0].before.unwrap(),
                code.sizes[0].after,
                code.sizes[0].margin
            ),
            (73, 2_633, 99)
        );
        // The stops that said nothing was computed are gone.
        let line = line_of("src/nostr.rs", "PLANT:protocol-p-tags");
        assert!(!record.stops.iter().any(|s| s
            .location
            .as_ref()
            .is_some_and(|l| l.file == "src/nostr.rs" && l.line_start == line)));
    }

    #[test]
    fn a_limit_handed_to_a_library_is_tied_through_the_library_row() {
        let record = record();
        let tags = tags(&record);
        let tied = record
            .constraints
            .iter()
            .find(|c| c.site == tags.id && c.value == 1 << 20)
            .expect("the WebSocket message limit on the list");
        assert_eq!(
            tied.table_row.as_deref(),
            Some("tungstenite/WebSocketConfig/max_message_size")
        );
        // The fixture locks a version whose source was not read.
        assert_eq!(tied.table_row_verified, Some(false));
        let basis = tied.basis.as_deref().unwrap();
        let at = |marker: &str| format!("src/inbox.rs:{}", line_of("src/inbox.rs", marker));
        assert!(basis.starts_with("Limit max_ws_message_bytes ("), "{basis}");
        assert!(
            basis.contains(&format!(
                "given to WebSocketConfig.max_message_size at {}",
                at("PLANT:library-setting")
            )),
            "{basis}"
        );
        assert!(basis.contains("In tungstenite 0.20.1"), "{basis}");
        assert!(basis.contains("not read for this version"), "{basis}");
        assert!(
            basis.contains(&format!(
                "A text taken from Message::Text ({})",
                at("PLANT:text-from-message")
            )),
            "{basis}"
        );
        // The whole message, not one variant of it.
        assert!(
            basis.contains("Incoming holds Note through Incoming::Post, then PostCmd.note"),
            "{basis}"
        );

        let finding = record
            .findings
            .iter()
            .find(|f| f.constraints == [tied.id.clone()])
            .expect("a capacity finding");
        assert!(finding
            .assumptions
            .iter()
            .any(|a| a.contains("was not read for the version this system locks")));
    }

    #[test]
    fn a_setting_the_table_has_no_row_for_ties_nothing() {
        let record = record();
        let line = line_of("src/inbox.rs", "NEAR:setting-with-no-row");
        assert!(!record.constraints.iter().any(|c| c
            .basis
            .as_deref()
            .is_some_and(|b| b.contains(&format!("at src/inbox.rs:{line}.")))));
    }

    #[test]
    fn a_draft_is_not_inside_the_variant_the_check_is_made_on() {
        // Incoming::Save carries a Draft, but the length is checked only
        // for Incoming::Post. Draft has no list site anyway; the point is
        // that no constraint is tied to a site outside Note.
        let record = record();
        let tied: Vec<&str> = record
            .constraints
            .iter()
            .filter(|c| {
                c.basis
                    .as_deref()
                    .is_some_and(|b| b.contains("compared with it") || b.contains("is given to"))
            })
            .map(|c| c.site.as_str())
            .collect();
        let tags = tags(&record);
        assert!(!tied.is_empty());
        assert!(tied.iter().all(|site| *site == tags.id));
    }

    #[test]
    fn a_length_check_on_a_text_nothing_parses_ties_nothing() {
        let record = record();
        let line = line_of("src/inbox.rs", "NEAR:length-check-on-a-text-nothing-parses");
        assert!(!record.constraints.iter().any(|c| c
            .basis
            .as_deref()
            .is_some_and(|b| b.contains(&format!("src/inbox.rs:{line} ")))));
    }
}

mod unexplained_indexes {
    use super::*;
    use qs_model::StopReason;

    const PG: &str = "migrations/postgres/002_tags.sql";

    fn stops_at<'a>(record: &'a Record, file: &str, marker: &str) -> Vec<&'a qs_model::Stop> {
        let line = line_of(file, marker);
        record
            .stops
            .iter()
            .filter(|s| {
                s.location
                    .as_ref()
                    .is_some_and(|l| l.file == file && l.line_start == line)
            })
            .collect()
    }

    #[test]
    fn an_indexed_column_that_could_hold_a_key_is_a_stop_and_not_silence() {
        let record = record();
        let stops = stops_at(&record, PG, "PLANT:unexplained-index");
        assert_eq!(stops.len(), 1);
        assert_eq!(stops[0].reason, StopReason::NotAttempted);
        assert!(stops[0]
            .note
            .contains("index tag_value_idx on table tag (value)"));
        assert!(stops[0].note.contains("type bytea"));
        assert!(stops[0]
            .note
            .contains("2704 bytes (row postgresql/btree_index_entry)"));
        no_site_at(&record, PG, "PLANT:unexplained-index");
    }

    #[test]
    fn a_column_whose_type_is_not_in_the_file_is_still_a_stop_and_says_so() {
        let record = record();
        let stops = stops_at(&record, PG, "PLANT:unexplained-index-type-unknown");
        assert_eq!(stops.len(), 1);
        assert!(stops[0].note.contains("type not found in this file"));
    }

    #[test]
    fn numbers_hash_indexes_and_databases_without_a_limit_are_not_stops() {
        let record = record();
        assert!(stops_at(&record, PG, "NEAR:index-on-a-number").is_empty());
        assert!(stops_at(&record, PG, "NEAR:hash-index-has-no-entry-limit").is_empty());
        let sqlite = "migrations/sqlite/001_tags.sql";
        assert!(stops_at(&record, sqlite, "NEAR:sqlite-has-no-entry-limit").is_empty());
    }

    #[test]
    fn a_stop_never_becomes_a_finding() {
        let record = record();
        let line = line_of(PG, "PLANT:unexplained-index");
        assert!(!record
            .findings
            .iter()
            .flat_map(|f| f.lines_to_read.iter())
            .any(|l| l.file == PG && l.line_start == line));
    }
}
