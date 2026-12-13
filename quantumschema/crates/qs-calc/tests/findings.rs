//! Findings built from hand-made sites and constraints, checked against the
//! figures both pilot assessors agreed on.

use qs_calc::build_findings;
use qs_model::{
    Action, BoundedBy, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Location,
    Multiplicity, Object, Operator, Site, Status, StopReason, Target, Unit,
};

fn at(file: &str, line: u32) -> Location {
    Location {
        file: file.into(),
        line_start: line,
        line_end: line,
        text_sha256: None,
    }
}

fn site(id: &str, object: Object, action: Action, encoding: Encoding) -> Site {
    Site {
        id: id.into(),
        use_id: Some("U-1".into()),
        basis: None,
        object,
        subject: None,
        location: at("src/a.rs", 10),
        action,
        encoding,
        multiplicity: Multiplicity::single(),
        enclosing: None,
        today: None,
        route: None,
        evidence: Evidence::located(),
    }
}

/// A site found by name: no use, no encoding of its own.
fn named(id: &str, object: Object, action: Action) -> Site {
    Site {
        use_id: None,
        basis: Some(
            "Column pubkey of table account: taken to hold a public key by its name".into(),
        ),
        ..site(id, object, action, Encoding::Unknown)
    }
}

fn table(
    id: &str,
    site: &str,
    row: &str,
    operator: Operator,
    value: u64,
    unit: Unit,
) -> Constraint {
    let source = if row.contains("::") || row.starts_with("secp256k1") {
        ConstraintSource::KnownTypesTable
    } else {
        ConstraintSource::DefaultLimitsTable
    };
    Constraint {
        id: id.into(),
        site: site.into(),
        basis: None,
        operator,
        value,
        unit,
        kind: if operator == Operator::Exactly {
            ConstraintKind::Fixed
        } else {
            ConstraintKind::UpperBound
        },
        source,
        location: None,
        table_row: Some(row.into()),
        table_row_verified: Some(false),
        evidence: Evidence::from_table(),
    }
}

fn stated(
    id: &str,
    site: &str,
    value: u64,
    source: ConstraintSource,
    file: &str,
    line: u32,
) -> Constraint {
    Constraint {
        id: id.into(),
        site: site.into(),
        basis: None,
        operator: Operator::AtMost,
        value,
        unit: Unit::Bytes,
        kind: ConstraintKind::UpperBound,
        source,
        location: Some(at(file, line)),
        table_row: None,
        table_row_verified: None,
        evidence: Evidence::located(),
    }
}

fn target() -> Target {
    Target {
        algorithm: "ML-DSA-44".into(),
        also: vec!["ML-DSA-65".into(), "ML-DSA-87".into()],
    }
}

/// The two parse sites of the relay's event check.
fn parses() -> (Vec<Site>, Vec<Constraint>) {
    (
        vec![
            site("S-1", Object::Signature, Action::Parse, Encoding::Hex),
            site("S-2", Object::PublicKey, Action::Parse, Encoding::Hex),
        ],
        vec![
            table(
                "C-1",
                "S-1",
                "secp256k1/schnorr::Signature/from_str",
                Operator::Exactly,
                128,
                Unit::Characters,
            ),
            table(
                "C-2",
                "S-2",
                "secp256k1/XOnlyPublicKey/from_str",
                Operator::Exactly,
                64,
                Unit::Characters,
            ),
        ],
    )
}

fn rows(finding: &qs_model::Finding) -> Vec<(i64, i64, i64, Option<bool>)> {
    finding
        .sizes
        .iter()
        .map(|r| (r.before.unwrap(), r.after, r.margin, r.violated))
        .collect()
}

#[test]
fn a1_fixed_size_parses() {
    let (sites, constraints) = parses();
    let out = build_findings(&sites, &constraints, &target());
    assert_eq!(out.findings.len(), 2);
    let sig = &out.findings[0];
    assert_eq!(
        rows(sig),
        [
            (128, 4840, -4712, Some(true)),
            (128, 6618, -6490, Some(true)),
            (128, 9254, -9126, Some(true))
        ]
    );
    assert_eq!(sig.impact_class, "I1");
    assert_eq!(sig.use_id.as_deref(), Some("U-1"));
    assert!(
        sig.arithmetic
            .contains("2,420 bytes in hex = 4,840 characters"),
        "{}",
        sig.arithmetic
    );
    assert!(sig.arithmetic.contains("Margin 128 - 4,840 = -4,712."));
    assert!(sig.arithmetic.contains("ML-DSA-65: 6,618, margin -6,490."));
    let key = &out.findings[1];
    assert_eq!(rows(key)[0], (64, 2624, -2560, Some(true)));
}

#[test]
fn a1_is_conditional_while_its_library_row_is_unverified() {
    let (sites, constraints) = parses();
    let out = build_findings(&sites, &constraints, &target());
    let sig = &out.findings[0];
    assert_eq!(sig.status, Status::Conditional);
    assert_eq!(sig.assumptions.len(), 1, "{:#?}", sig.assumptions);
    assert!(sig.assumptions[0].contains("secp256k1/schnorr::Signature/from_str"));
    assert!(sig.assumptions[0].contains("not verified"));
    assert!(!sig.lines_to_read.is_empty());
}

#[test]
fn with_every_row_verified_the_finding_is_provisional_and_says_what_to_read() {
    let (sites, mut constraints) = parses();
    constraints[0].table_row_verified = Some(true);
    let out = build_findings(&sites, &constraints, &target());
    let sig = &out.findings[0];
    assert!(sig.assumptions.is_empty(), "{:#?}", sig.assumptions);
    assert_eq!(sig.status, Status::Provisional);
    assert!(!sig.lines_to_read.is_empty());
    // The other parse still rests on its own unverified row.
    assert_eq!(out.findings[1].status, Status::Conditional);
}

#[test]
fn a_target_whose_sizes_are_unverified_keeps_the_finding_conditional() {
    let (sites, mut constraints) = parses();
    constraints[0].table_row_verified = Some(true);
    let slh = Target {
        algorithm: "SLH-DSA-128s".into(),
        also: vec!["ML-DSA-44".into()],
    };
    let out = build_findings(&sites, &constraints, &slh);
    let sig = &out.findings[0];
    assert_eq!(sig.status, Status::Conditional);
    assert_eq!(sig.assumptions.len(), 1, "{:#?}", sig.assumptions);
    assert!(sig.assumptions[0].contains("SLH-DSA-128s"));
    assert!(
        !sig.assumptions[0].contains("ML-DSA-44"),
        "that row is verified"
    );
}

#[test]
fn a6_postgresql_index_entry() {
    let (mut sites, mut constraints) = parses();
    sites.push(named("S-3", Object::PublicKey, Action::Index));
    constraints.push(table(
        "C-3",
        "S-3",
        "postgresql/btree_index_entry",
        Operator::AtMost,
        2704,
        Unit::Bytes,
    ));
    let out = build_findings(&sites, &constraints, &target());
    let f = out.findings.iter().find(|f| f.site == "S-3").unwrap();
    assert_eq!(
        rows(f),
        [
            (80, 2640, 64, Some(false)),
            (80, 3920, -1216, Some(true)),
            (80, 5200, -2496, Some(true))
        ]
    );
    assert_eq!(f.status, Status::Conditional);
    assert_eq!(f.use_id, None);
    assert!(
        f.arithmetic.contains("8 + 4 + 2,624 = 2,636 -> 2,640"),
        "{}",
        f.arithmetic
    );
    assert!(f.arithmetic.contains("Margin 2,704 - 2,640 = +64."));
    let all = f.assumptions.join(" | ");
    assert!(all.contains("Found by name and not traced"), "{all}");
    assert!(all.contains("parsed at S-2"), "{all}");
    assert!(all.contains("its text encoding (hex)"), "{all}");
    assert!(all.contains("postgresql/btree_index_entry"), "{all}");
    assert!(all.contains("counted uncompressed"), "{all}");
    assert!(all.contains("PostgreSQL 17.0"), "{all}");
}

#[test]
fn a8_key_in_a_url() {
    let (mut sites, mut constraints) = parses();
    let mut url = named("S-3", Object::PublicKey, Action::Embed);
    url.multiplicity = Multiplicity {
        overhead_per_entry: Some(16),
        ..Multiplicity::single()
    };
    sites.push(url);
    constraints.push(table(
        "C-3",
        "S-3",
        "http/url-low",
        Operator::AtMost,
        2000,
        Unit::Bytes,
    ));
    constraints.push(table(
        "C-4",
        "S-3",
        "http/url-high",
        Operator::AtMost,
        8000,
        Unit::Bytes,
    ));
    let out = build_findings(&sites, &constraints, &target());
    let found: Vec<_> = out.findings.iter().filter(|f| f.site == "S-3").collect();
    assert_eq!(found.len(), 2, "one finding per constraint");
    assert_eq!(rows(found[0])[0], (80, 2640, -640, Some(true)));
    assert_eq!(rows(found[1])[0], (80, 2640, 5360, Some(false)));
    assert_eq!(found[0].impact_class, "I4");
    assert!(
        found[0].arithmetic.contains("16 + 2,624 = 2,640"),
        "{}",
        found[0].arithmetic
    );
}

#[test]
fn a_site_found_by_name_is_unresolved_when_nothing_is_parsed() {
    let sites = vec![named("S-1", Object::PublicKey, Action::Index)];
    let constraints = vec![table(
        "C-1",
        "S-1",
        "postgresql/btree_index_entry",
        Operator::AtMost,
        2704,
        Unit::Bytes,
    )];
    let out = build_findings(&sites, &constraints, &target());
    let f = &out.findings[0];
    assert_eq!(f.status, Status::Unresolved);
    assert!(f.sizes.is_empty());
    assert!(f.arithmetic.starts_with("Not computed:"));
}

#[test]
fn a_binary_column_needs_no_encoding_but_still_needs_a_size() {
    let (mut sites, mut constraints) = parses();
    let mut raw = named("S-3", Object::PublicKey, Action::Index);
    raw.encoding = Encoding::Raw;
    sites.push(raw);
    constraints.push(table(
        "C-3",
        "S-3",
        "postgresql/btree_index_entry",
        Operator::AtMost,
        2704,
        Unit::Bytes,
    ));
    let out = build_findings(&sites, &constraints, &target());
    let f = out.findings.iter().find(|f| f.site == "S-3").unwrap();
    // 8 + 1 + 32 = 41 -> 48 today; 8 + 4 + 1,312 = 1,324 -> 1,328 after.
    assert_eq!(rows(f)[0], (48, 1328, 1376, Some(false)));
    assert!(!f.assumptions.iter().any(|a| a.contains("text encoding")));
}

#[test]
fn a3_two_values_for_one_limit() {
    let mut container = named("S-1", Object::Container, Action::Validate);
    container.multiplicity.bounded_by = BoundedBy::Bytes;
    container.location = at("src/config.rs", 328);
    let constraints = vec![
        stated(
            "C-1",
            "S-1",
            262_144,
            ConstraintSource::Code,
            "src/config.rs",
            328,
        ),
        stated(
            "C-2",
            "S-1",
            131_072,
            ConstraintSource::Documentation,
            "config.toml",
            135,
        ),
    ];
    let out = build_findings(&[container], &constraints, &target());
    assert_eq!(out.findings.len(), 1);
    let f = &out.findings[0];
    assert_eq!(f.status, Status::Contradictory);
    assert_eq!(f.constraints, ["C-1", "C-2"]);
    assert!(f.sizes.is_empty());
    assert_eq!(
        f.arithmetic,
        "262,144 bytes at src/config.rs:328 (code); 131,072 bytes at config.toml:135 (documentation, a commented-out line: it documents a value and sets nothing)."
    );
    assert_eq!(f.lines_to_read.len(), 2);
}

/// A list of keys whose bound is not known, as tracing records one.
fn key_list(id: &str) -> Site {
    Site {
        multiplicity: Multiplicity {
            per_item: 1,
            collection: Some("authors".into()),
            overhead_per_entry: Some(3),
            bounded_by: BoundedBy::Unknown,
        },
        ..site(id, Object::PublicKey, Action::Transport, Encoding::Hex)
    }
}

#[test]
fn a5_authors_under_a_limit_are_counted_in_a_stop_not_a_finding() {
    let (mut sites, mut constraints) = parses();
    sites.push(named("S-3", Object::Container, Action::Validate));
    sites.push(named("S-4", Object::Container, Action::Validate));
    sites.push(key_list("S-5"));
    constraints.push(stated(
        "C-3",
        "S-3",
        262_144,
        ConstraintSource::Code,
        "src/config.rs",
        329,
    ));
    constraints.push(stated(
        "C-4",
        "S-4",
        262_144,
        ConstraintSource::Code,
        "src/config.rs",
        330,
    ));
    let out = build_findings(&sites, &constraints, &target());
    assert!(!out.findings.iter().any(|f| f.site == "S-5"));
    let stop = out
        .stops
        .iter()
        .find(|s| s.reason == StopReason::NotAttempted)
        .expect("a stop for the list");
    let note = &stop.note;
    assert!(
        note.contains("List authors holds public keys (S-5)"),
        "{note}"
    );
    assert!(
        note.contains("An entry is 64 + 3 = 67 today, 2,624 + 3 = 2,627 with ML-DSA-44"),
        "{note}"
    );
    assert!(note.contains("so this is not a finding"));
    // Both pilot assessors: 99 authors fit at ML-DSA-44.
    assert!(
        note.contains("under 262,144 bytes (S-3, S-4): 3,912 today, 99 with ML-DSA-44, 67 with ML-DSA-65, 50 with ML-DSA-87"),
        "{note}"
    );
}

#[test]
fn a4_p_tags_are_counted_after_the_events_own_key_and_signature() {
    let (mut sites, mut constraints) = parses();
    sites.push(named("S-3", Object::Container, Action::Validate));
    constraints.push(stated(
        "C-3",
        "S-3",
        262_144,
        ConstraintSource::Code,
        "src/config.rs",
        328,
    ));
    constraints.push(stated(
        "C-4",
        "S-3",
        131_072,
        ConstraintSource::Config,
        "config.toml",
        150,
    ));
    // The event's own key and signature, and its list of p tags.
    for (id, object) in [("S-4", Object::PublicKey), ("S-5", Object::Signature)] {
        let mut field = site(id, object, Action::Transport, Encoding::Hex);
        field.enclosing = Some("field of Event".into());
        sites.push(field);
    }
    let mut tags = key_list("S-6");
    tags.enclosing = Some("field of Event".into());
    tags.multiplicity.collection = Some("tags (p tags)".into());
    tags.multiplicity.overhead_per_entry = Some(9);
    sites.push(tags);
    // A field of another type is not part of this message.
    let mut other = site("S-7", Object::Signature, Action::Transport, Encoding::Hex);
    other.enclosing = Some("field of Receipt".into());
    sites.push(other);

    let out = build_findings(&sites, &constraints, &target());
    let note = &out
        .stops
        .iter()
        .find(|s| s.note.contains("p tags"))
        .unwrap()
        .note;
    assert!(
        note.contains("An entry is 64 + 9 = 73 today, 2,624 + 9 = 2,633 with ML-DSA-44"),
        "{note}"
    );
    assert!(
        note.contains("The same Event holds S-4 and S-5, taken off the limit first: 192 today, 7,464 with ML-DSA-44"),
        "{note}"
    );
    // Both pilot assessors: 96 at the code's limit, 46 at the documented one.
    assert!(
        note.contains("under 131,072 bytes (S-3): 1,792 today, 46 with ML-DSA-44"),
        "{note}"
    );
    assert!(
        note.contains("under 262,144 bytes (S-3): 3,588 today, 96 with ML-DSA-44"),
        "{note}"
    );
}

/// The p-tag list of an event, with the limit tied to it by tracing.
fn tied_tags() -> (Vec<Site>, Vec<Constraint>) {
    let (mut sites, mut constraints) = parses();
    sites.push(named("S-3", Object::Container, Action::Validate));
    constraints.push(stated(
        "C-3",
        "S-3",
        262_144,
        ConstraintSource::Code,
        "src/config.rs",
        328,
    ));
    for (id, object) in [("S-4", Object::PublicKey), ("S-5", Object::Signature)] {
        let mut field = site(id, object, Action::Transport, Encoding::Hex);
        field.enclosing = Some("field of Event".into());
        sites.push(field);
    }
    let mut tags = key_list("S-6");
    tags.basis = Some("Protocol table: a p tag carries a public key.".into());
    tags.enclosing = Some("field of Event".into());
    tags.multiplicity.collection = Some("tags (p tags)".into());
    tags.multiplicity.overhead_per_entry = Some(9);
    tags.multiplicity.bounded_by = BoundedBy::Bytes;
    sites.push(tags);
    let mut tied = stated(
        "C-4",
        "S-6",
        262_144,
        ConstraintSource::Code,
        "src/config.rs",
        328,
    );
    tied.basis = Some("Checked at src/server.rs:1033.".into());
    constraints.push(tied);
    (sites, constraints)
}

#[test]
fn a4_a_list_tied_to_its_limit_is_a_capacity_finding() {
    let (sites, constraints) = tied_tags();
    let out = build_findings(&sites, &constraints, &target());
    let finding = out
        .findings
        .iter()
        .find(|f| f.site == "S-6")
        .expect("a finding for the list");
    assert_eq!(finding.impact_class, "I4");
    assert_eq!(finding.constraints, ["C-4"]);
    // Per entry before and after, and how many fit.
    let rows: Vec<(&str, i64, i64, i64, Option<bool>)> = finding
        .sizes
        .iter()
        .map(|r| {
            (
                r.target.as_str(),
                r.before.unwrap(),
                r.after,
                r.margin,
                r.violated,
            )
        })
        .collect();
    assert_eq!(rows[0], ("ML-DSA-44", 73, 2_633, 96, None));
    assert_eq!(rows.len(), 3);
    let text = &finding.arithmetic;
    assert!(
        text.contains("today: (262,144 - 192) / 73 = 3,588."),
        "{text}"
    );
    assert!(
        text.contains("ML-DSA-44: (262,144 - 7,464) / 2,633 = 96."),
        "{text}"
    );
    assert!(text.contains("so fewer fit than this"));
    // It rests on how the list and the limit were found: conditional.
    assert_eq!(finding.status, Status::Conditional);
    assert!(finding.assumptions[0].starts_with("How the list was found. Protocol table"));
    assert!(finding.assumptions[1].starts_with("How the limit was tied to the list. Checked at"));
    assert_eq!(finding.lines_to_read.len(), 2);
}

#[test]
fn a_limit_tied_to_a_list_leaves_no_stop_behind() {
    let (sites, constraints) = tied_tags();
    let out = build_findings(&sites, &constraints, &target());
    assert!(
        out.stops.is_empty(),
        "{:?}",
        out.stops.iter().map(|s| &s.note).collect::<Vec<_>>()
    );
}

#[test]
fn a_list_with_no_limit_in_sight_or_no_known_entry_cost_says_only_what_it_can() {
    let (mut sites, constraints) = parses();
    sites.push(key_list("S-5"));
    let out = build_findings(&sites, &constraints, &target());
    assert!(out.stops[0].note.contains("No byte limit was found"));

    // How entries are written out is not known: no arithmetic is offered.
    let mut unknown = key_list("S-6");
    unknown.multiplicity.overhead_per_entry = None;
    let (mut sites, constraints) = parses();
    sites.push(unknown);
    assert!(build_findings(&sites, &constraints, &target())
        .stops
        .is_empty());
}

#[test]
fn a_limit_whose_contents_are_not_traced_is_a_stop() {
    let container = named("S-1", Object::Container, Action::Validate);
    let constraints = vec![stated(
        "C-1",
        "S-1",
        1_048_576,
        ConstraintSource::Code,
        "src/nip05.rs",
        227,
    )];
    let out = build_findings(&[container], &constraints, &target());
    assert!(out.findings.is_empty(), "one bound is not a contradiction");
    assert_eq!(out.stops.len(), 1);
    assert_eq!(out.stops[0].reason, StopReason::GenericContainer);
    assert!(out.stops[0].note.contains("1,048,576 bytes"));
}

#[test]
fn a_key_encapsulation_target_says_nothing_about_signatures() {
    let (sites, constraints) = parses();
    let kem = Target {
        algorithm: "ML-KEM-768".into(),
        also: vec![],
    };
    let out = build_findings(&sites, &constraints, &kem);
    let objects: Vec<&str> = out.findings.iter().map(|f| f.site.as_str()).collect();
    // The public key has a size under ML-KEM; the signature does not.
    assert_eq!(objects, ["S-2"]);
    assert_eq!(out.findings[0].id, "F-1");
}

#[test]
fn nothing_is_ever_established_and_ids_run_in_order() {
    let (sites, constraints) = parses();
    let out = build_findings(&sites, &constraints, &target());
    let ids: Vec<&str> = out.findings.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["F-1", "F-2"]);
    assert!(out
        .findings
        .iter()
        .all(|f| matches!(f.status, Status::Conditional | Status::Provisional)));
}

#[test]
fn a_tied_list_whose_entry_size_is_not_known_is_a_stop_not_silence() {
    // Nothing is parsed, so the size of a key today is not known.
    let (sites, constraints) = tied_tags();
    let sites: Vec<Site> = sites
        .into_iter()
        .filter(|s| !["S-1", "S-2"].contains(&s.id.as_str()))
        .collect();
    let constraints: Vec<Constraint> = constraints
        .into_iter()
        .filter(|c| !["S-1", "S-2"].contains(&c.site.as_str()))
        .collect();
    let out = build_findings(&sites, &constraints, &target());
    assert!(out.findings.iter().all(|f| f.site != "S-6"));
    let stop = out
        .stops
        .iter()
        .find(|s| {
            s.location.as_ref() == Some(&sites.iter().find(|s| s.id == "S-6").unwrap().location)
        })
        .expect("a stop at the list");
    assert!(stop.note.contains(
        "is bounded by a limit of 262,144 bytes, but how many entries fit was not computed"
    ));
}

#[test]
fn a7_a_key_inside_a_longer_value_in_an_index_entry() {
    // An a tag, "30023:<key in hex>:", written as bytes to an indexed
    // column: seven characters besides the key.
    let (mut sites, mut constraints) = parses();
    let mut value = named("S-3", Object::PublicKey, Action::Index);
    value.multiplicity.overhead_per_entry = Some(7);
    sites.push(value);
    constraints.push(table(
        "C-3",
        "S-3",
        "postgresql/btree_index_entry",
        Operator::AtMost,
        2704,
        Unit::Bytes,
    ));
    let out = build_findings(&sites, &constraints, &target());
    let f = out.findings.iter().find(|f| f.site == "S-3").unwrap();
    // The second assessor of the pilot: 80 today, 2,648 and +56 with ML-DSA-44.
    assert_eq!(
        rows(f),
        [
            (80, 2648, 56, Some(false)),
            (80, 3928, -1224, Some(true)),
            (80, 5208, -2504, Some(true))
        ]
    );
    assert!(
        f.arithmetic
            .contains("data 2,624 + 7 = 2,631: 8 + 4 + 2,631 = 2,643 -> 2,648"),
        "{}",
        f.arithmetic
    );
    assert!(f
        .assumptions
        .iter()
        .any(|a| a.contains("counted in its shortest form: 7 characters besides the public key")));
}

/// The same list in a system with no library parse: the size today is
/// not known unless the protocol's own definition is given.
#[test]
fn a_tied_list_is_counted_from_the_protocols_definition_where_the_system_has_no_parse() {
    let (sites, constraints) = tied_tags();
    let sites: Vec<Site> = sites
        .into_iter()
        .filter(|s| s.action != Action::Parse)
        .collect();
    let constraints: Vec<Constraint> = constraints
        .into_iter()
        .filter(|c| sites.iter().any(|s| s.id == c.site))
        .collect();

    let without = build_findings(&sites, &constraints, &target());
    assert!(without.findings.iter().all(|f| f.site != "S-6"));
    assert!(without
        .stops
        .iter()
        .any(|s| s.note.contains("the size of an entry today is not known")));

    let defined = |object, bytes, algorithm: &str| qs_calc::Reference {
        object,
        bytes,
        text_encoding: Some(Encoding::Hex),
        algorithm: algorithm.into(),
        sites: vec!["S-6".into()],
        defined_by: Some("NIP-01, line 20".into()),
    };
    let given = [
        defined(Object::PublicKey, 32, "x-only key"),
        defined(Object::Signature, 64, "Schnorr signature"),
    ];
    let with = qs_calc::build_findings_given(&sites, &constraints, &target(), &given);
    let finding = with
        .findings
        .iter()
        .find(|f| f.site == "S-6")
        .expect("a finding for the list");
    // The same figures as with the system's own parse sites.
    let first = &finding.sizes[0];
    assert_eq!(
        (first.before.unwrap(), first.after, first.margin),
        (73, 2_633, 96)
    );
    assert!(finding.assumptions.iter().any(|a| a
        == "The size today (32 bytes, x-only key) is what the protocol defines, read in NIP-01, line 20. No library parse in the system shows what size it accepts"));
    assert_eq!(finding.status, Status::Conditional);
    assert!(!with
        .stops
        .iter()
        .any(|s| s.note.contains("the size of an entry today is not known")));
}

/// A signature that is one part of a value whose whole length is checked:
/// a signed token of three parts under a limit of 8,192 characters.
mod part_of_a_limited_value {
    use super::*;

    fn token(limit: u64) -> (Vec<Site>, Vec<Constraint>) {
        let mut part = site(
            "S-1",
            Object::Signature,
            Action::Validate,
            Encoding::Base64Url,
        );
        part.use_id = None;
        part.basis = Some("A length check and a split on '.' in one function".into());
        part.multiplicity.overhead_per_entry = Some(2);
        part.enclosing = Some("a token under token_len_limit".into());
        let mut bound = stated(
            "C-1",
            "S-1",
            limit,
            ConstraintSource::Code,
            "src/config.rs",
            7,
        );
        bound.unit = Unit::Characters;
        (vec![part], vec![bound])
    }

    #[test]
    fn the_signature_and_the_separators_are_counted_and_today_is_not_known() {
        let (sites, constraints) = token(8_192);
        let outcome = build_findings(&sites, &constraints, &target());
        let f = &outcome.findings[0];
        let rows: Vec<_> = f
            .sizes
            .iter()
            .map(|r| (r.target.as_str(), r.before, r.after, r.margin, r.violated))
            .collect();
        assert_eq!(
            rows,
            [
                ("ML-DSA-44", None, 3_229, 4_963, Some(false)),
                ("ML-DSA-65", None, 4_414, 3_778, Some(false)),
                ("ML-DSA-87", None, 6_172, 2_020, Some(false)),
            ]
        );
        assert_eq!(f.status, Status::Conditional);
        assert_eq!(f.impact_class, "I4");
        assert!(
            f.arithmetic.contains(
                "ML-DSA-44 signature 2,420 bytes in base64url without padding = 3,227 characters: 2 + 3,227 = 3,229."
            ),
            "{}",
            f.arithmetic
        );
        assert!(
            f.arithmetic.contains("Today: not known."),
            "{}",
            f.arithmetic
        );
        assert!(f
            .assumptions
            .iter()
            .any(|a| a.contains("room left for the other parts")));
        assert!(f
            .assumptions
            .iter()
            .any(|a| a.contains("chosen when the system runs")));
        // The value is checked in one place and its limit defined in another.
        assert_eq!(f.lines_to_read.len(), 2);
    }

    #[test]
    fn a_limit_the_signature_alone_exceeds_is_violated() {
        let (sites, constraints) = token(4_096);
        let outcome = build_findings(&sites, &constraints, &target());
        let violated: Vec<_> = outcome.findings[0]
            .sizes
            .iter()
            .map(|r| (r.margin, r.violated))
            .collect();
        assert_eq!(
            violated,
            [(867, Some(false)), (-318, Some(true)), (-2_076, Some(true))]
        );
    }

    /// A size parsed elsewhere in the system is not lent to the token.
    #[test]
    fn a_signature_parsed_elsewhere_does_not_give_the_size_today() {
        let (mut sites, mut constraints) = token(8_192);
        let (other_sites, other_constraints) = parses();
        // The relay's two parse sites, renumbered after the token's.
        for mut s in other_sites {
            let renamed = format!("S-{}", sites.len() + 1);
            for c in other_constraints.iter().filter(|c| c.site == s.id) {
                let mut c = c.clone();
                c.id = format!("C-{}", constraints.len() + 1);
                c.site = renamed.clone();
                constraints.push(c);
            }
            s.id = renamed;
            sites.push(s);
        }
        // Without the rule, the parsed signature would be the reference.
        assert!(qs_calc::references(&sites, &constraints)
            .iter()
            .any(|r| r.object == Object::Signature));
        let outcome = build_findings(&sites, &constraints, &target());
        let f = outcome.findings.iter().find(|f| f.site == "S-1").unwrap();
        assert!(f.sizes.iter().all(|r| r.before.is_none()));
        assert!(!f.assumptions.iter().any(|a| a.contains("taken to be")));
    }
}

/// A signature followed from the call that makes it to a header.
fn followed(id: &str, extra: Option<u64>) -> Site {
    Site {
        use_id: None,
        basis: Some("Followed from the signing call at src/keys.rs:17".into()),
        today: Some(qs_model::Today {
            bytes: 64,
            algorithm: "Ed25519".into(),
        }),
        multiplicity: Multiplicity {
            overhead_per_entry: extra,
            ..Multiplicity::single()
        },
        ..site(id, Object::Signature, Action::Transport, Encoding::Base64)
    }
}

#[test]
fn a_followed_signature_in_a_header_is_measured_from_the_call_that_makes_it() {
    // No parse anywhere in the system: the size today is the site's own.
    let sites = vec![followed("S-1", Some(4))];
    let constraints = vec![table(
        "C-1",
        "S-1",
        "http/header",
        Operator::AtMost,
        8192,
        Unit::Bytes,
    )];
    let out = build_findings(&sites, &constraints, &target());
    assert_eq!(out.findings.len(), 1, "{:#?}", out.stops);
    let finding = &out.findings[0];
    // 64 bytes are 88 characters of Base64, 2,420 are 3,228; `v1a,` adds 4.
    assert_eq!(
        rows(finding),
        [
            (92, 3232, 4960, Some(false)),
            (92, 4416, 3776, Some(false)),
            (92, 6176, 2016, Some(false)),
        ]
    );
    assert_eq!(finding.impact_class, "I4");
    assert_eq!(finding.status, Status::Conditional);
    assert!(finding
        .assumptions
        .iter()
        .any(|a| a.starts_with("The limit is not this system's")));
    assert!(finding
        .assumptions
        .iter()
        .any(|a| a.starts_with("Only the text written around the object")));
}

#[test]
fn a_followed_object_with_no_limit_is_a_finding_about_growth() {
    let mut logged = followed("S-1", None);
    logged.action = Action::Log;
    let out = build_findings(&[logged], &[], &target());
    assert_eq!(out.findings.len(), 1);
    let finding = &out.findings[0];
    assert_eq!(finding.impact_class, "I7");
    assert_eq!(finding.status, Status::Conditional);
    assert!(finding.sizes.is_empty() && finding.constraints.is_empty());
    assert_eq!(
        finding.arithmetic,
        "Today (Ed25519): 88 characters. ML-DSA-44: 3,228 characters, 36.7 times; ML-DSA-65: 4,412 characters, 50.1 times; ML-DSA-87: 6,172 characters, 70.1 times."
    );
    assert!(finding
        .assumptions
        .iter()
        .any(|a| a.starts_with("No limit was found at this place")));
}

#[test]
fn a_site_with_no_limit_and_no_size_of_its_own_still_says_nothing() {
    let out = build_findings(
        &[site("S-1", Object::Signature, Action::Log, Encoding::Hex)],
        &[],
        &target(),
    );
    assert!(out.findings.is_empty());
}

#[test]
fn the_lines_of_a_route_are_among_the_lines_to_read() {
    let line = |file: &str, n: u32| qs_model::Location {
        file: file.into(),
        line_start: n,
        line_end: n,
        text_sha256: None,
    };
    let mut made = followed("S-1", None);
    made.action = Action::Create;
    let mut sent = followed("S-2", Some(4));
    sent.route = Some(qs_model::Route {
        from: "S-1".into(),
        lines: vec![line("src/sign.rs", 40), line("src/send.rs", 12)],
    });
    let at = sent.location.clone();
    let constraints = vec![table(
        "C-1",
        "S-2",
        "http/header",
        Operator::AtMost,
        8192,
        Unit::Bytes,
    )];
    let out = build_findings(&[made, sent.clone()], &constraints, &target());
    assert_eq!(out.findings.len(), 1);
    assert_eq!(
        out.findings[0].lines_to_read,
        [at.clone(), line("src/sign.rs", 40), line("src/send.rs", 12)]
    );
    // The same where nothing bounds the object and only growth is reported.
    let out = build_findings(&[sent], &[], &target());
    assert_eq!(out.findings[0].impact_class, "I7");
    assert_eq!(out.findings[0].lines_to_read.len(), 3);
    assert_eq!(out.findings[0].lines_to_read[0], at);
}

mod stated_by_an_assistant {
    use super::*;
    use qs_model::{Evidence, Route};

    fn stated(id: &str, action: Action, from: Option<&str>, around: Option<u64>) -> Site {
        Site {
            action,
            encoding: Encoding::Raw,
            object: Object::PublicKey,
            basis: Some("Stated by an assistant: the key is copied into a buffer".into()),
            today: Some(qs_model::Today {
                bytes: 32,
                algorithm: "Ed25519".into(),
            }),
            route: from.map(|from| Route {
                from: from.into(),
                lines: Vec::new(),
            }),
            evidence: Evidence::stated(),
            ..followed(id, around)
        }
    }

    #[test]
    fn a_source_is_not_reported_as_growing() {
        // The parse the object starts at has no limit of its own, and
        // that is not a finding: the places it goes to are.
        let source = stated("S-1", Action::Parse, None, None);
        assert!(
            build_findings(std::slice::from_ref(&source), &[], &target())
                .findings
                .is_empty()
        );
        let logged = stated("S-2", Action::Log, Some("S-1"), None);
        let out = build_findings(&[source, logged], &[], &target());
        assert_eq!(out.findings.len(), 1);
        assert_eq!(
            (
                out.findings[0].site.as_str(),
                out.findings[0].impact_class.as_str()
            ),
            ("S-2", "I7")
        );
    }

    #[test]
    fn an_object_embedded_in_a_buffer_is_not_called_a_url() {
        let sites = vec![
            stated("S-1", Action::Parse, None, None),
            stated("S-2", Action::Embed, Some("S-1"), Some(2)),
        ];
        let mut limit = table("C-1", "S-2", "x", Operator::Exactly, 34, Unit::Bytes);
        limit.source = ConstraintSource::Code;
        limit.table_row = None;
        limit.table_row_verified = None;
        let out = build_findings(&sites, &[limit], &target());
        assert_eq!(out.findings.len(), 1);
        let finding = &out.findings[0];
        // 2 bytes of prefix and a 1,312-byte key where exactly 34 fit.
        assert_eq!(rows(finding)[0], (34, 1314, -1280, Some(true)));
        assert!(
            !finding.summary.as_deref().unwrap().contains("URL"),
            "{:?}",
            finding.summary
        );
        assert!(
            !finding.arithmetic.contains("Path and query"),
            "{}",
            finding.arithmetic
        );
        assert!(
            finding
                .arithmetic
                .starts_with("Text written around the public key: 2 characters."),
            "{}",
            finding.arithmetic
        );
    }
}
