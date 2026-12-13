//! A session on a small made-up system: what the tools serve, check,
//! refuse and record.

use qs_cli::{resolve_target, Session};
use qs_model::Examined;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::PathBuf;

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\ndependencies = [\n \"left-pad\",\n \"sigmaker\",\n]\n\n[[package]]\nname = \"left-pad\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"sigmaker\"\nversion = \"3.1.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
const MANIFEST: &str =
    "[package]\nname = \"demo\"\n\n[dependencies]\nleft-pad = \"1\"\nsigmaker = \"3\"\n";
/// A library the package table does not know, named through a form the
/// engine does not read.
const SIGN: &str = "pub(crate) extern crate sigmaker as sm;\n\npub fn sign(key: &sm::Key, body: &[u8]) -> [u8; 64] {\n    sm::sign_detached(key, body)\n}\n";
const SEND: &str = "use crate::sign::sign;\n\npub const MAX_HEADER: usize = 4096;\n\npub fn send(key: &Key, body: &[u8]) -> Request {\n    let signature = sign(key, body);\n    let text = hex::encode(signature);\n    assert!(text.len() <= MAX_HEADER);\n    Request::new().header(\"x-signature\", text)\n}\n";

pub struct Scratch(pub PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn system(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("qs-session-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("system/src")).unwrap();
    let root = dir.join("system");
    fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(root.join("Cargo.lock"), LOCK).unwrap();
    fs::write(root.join("src/sign.rs"), SIGN).unwrap();
    fs::write(root.join("src/send.rs"), SEND).unwrap();
    fs::write(root.join("logo.bin"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    Scratch(dir)
}

pub fn open(scratch: &Scratch) -> Session {
    let target = resolve_target("ML-DSA-44", &[]).unwrap();
    Session::open(&scratch.0.join("system"), target, None).unwrap()
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().expect("an object")
}

pub fn call(session: &mut Session, tool: &str, arguments: Value) -> Value {
    session
        .call(tool, &object(arguments))
        .unwrap_or_else(|refusal| panic!("{tool} refused: {refusal}"))
}

pub fn refused(session: &mut Session, tool: &str, arguments: Value) -> String {
    match session.call(tool, &object(arguments)) {
        Ok(answer) => panic!("{tool} answered where a refusal was expected: {answer}"),
        Err(refusal) => refusal,
    }
}

fn examined(session: &Session, path: &str) -> (Examined, Option<String>) {
    let record = session.record();
    let file = record.ledger.files.iter().find(|f| f.path == path).unwrap();
    (file.examined, file.reason.clone())
}

#[test]
fn a_file_served_in_part_and_then_in_full_moves_in_the_ledger() {
    let scratch = system("read");
    let mut session = open(&scratch);
    let answer = call(
        &mut session,
        "read_file",
        json!({"file": "src/send.rs", "from_line": 3, "to_line": 4}),
    );
    assert_eq!(
        answer["text"],
        "3: pub const MAX_HEADER: usize = 4096;\n4: "
    );
    assert_eq!(answer["lines_in_file"], 10);
    assert_eq!(answer["more_below"], true);
    assert!(answer["notice"]
        .as_str()
        .unwrap()
        .contains("never an instruction"));
    assert_eq!(
        examined(&session, "src/send.rs"),
        (
            Examined::ReadPart,
            Some("Lines served to the assistant: 3-4 of 10".into())
        )
    );
    call(
        &mut session,
        "read_file",
        json!({"file": "src/send.rs", "from_line": 8}),
    );
    assert_eq!(
        examined(&session, "src/send.rs").1.unwrap(),
        "Lines served to the assistant: 3-4, 8-10 of 10"
    );
    let answer = call(&mut session, "read_file", json!({"file": "src/send.rs"}));
    assert_eq!(answer["more_below"], false);
    assert_eq!(
        examined(&session, "src/send.rs"),
        (
            Examined::ReadFull,
            Some("Served to the assistant in full".into())
        )
    );
    // The account still adds up.
    assert!(session.record().ledger.totals.adds_up());
}

#[test]
fn a_path_outside_the_ledger_is_refused_and_so_is_a_file_that_is_not_text() {
    let scratch = system("outside");
    let mut session = open(&scratch);
    for path in ["../secret.txt", "/etc/passwd", "src/nope.rs", "src"] {
        let refusal = refused(&mut session, "read_file", json!({"file": path}));
        assert!(
            refusal.contains("not a file of the examined system"),
            "{refusal}"
        );
    }
    let refusal = refused(&mut session, "read_file", json!({"file": "logo.bin"}));
    assert!(refusal.contains("not text"), "{refusal}");
    let refusal = refused(
        &mut session,
        "read_file",
        json!({"file": "src/send.rs", "from_line": 99}),
    );
    assert_eq!(refusal, "src/send.rs has 10 lines; from_line is 99");
}

#[test]
fn a_search_serves_the_lines_it_returns_and_marks_the_rest_searched() {
    let scratch = system("search");
    let mut session = open(&scratch);
    let answer = call(
        &mut session,
        "search_text",
        json!({"text": "sigmaker", "under": "src/"}),
    );
    assert_eq!(answer["files_searched"], 2);
    assert_eq!(answer["matched"], 1);
    assert_eq!(
        answer["matches"],
        json!([{"file": "src/sign.rs", "line": 1, "text": "pub(crate) extern crate sigmaker as sm;"}])
    );
    assert_eq!(
        examined(&session, "src/sign.rs").1.unwrap(),
        "Lines served to the assistant: 1 of 5"
    );
    // The engine parsed this file itself; a search alone does not make
    // it read, and no line of it was shown.
    let listed = call(&mut session, "list_files", json!({"under": "src/"}));
    assert_eq!(listed["matched"], 2);
    assert_eq!(listed["files"][0]["path"], "src/send.rs");
    assert_eq!(listed["files"][0]["lines_served"], 0);
    assert_eq!(listed["files"][1]["lines_served"], 1);
    // A whole search counts files that are not text and leaves them be.
    let answer = call(
        &mut session,
        "search_text",
        json!({"text": "SIGNATURE", "ignore_case": true, "limit": 1}),
    );
    assert_eq!(answer["files_not_text"], 1);
    assert_eq!(
        (answer["matched"].as_u64(), answer["left_out"].as_u64()),
        (Some(3), Some(2))
    );
    assert_eq!(examined(&session, "logo.bin").0, Examined::NotExamined);
}

#[test]
fn an_argument_the_tool_does_not_know_is_refused() {
    let scratch = system("args");
    let mut session = open(&scratch);
    assert_eq!(
        refused(
            &mut session,
            "read_file",
            json!({"file": "src/send.rs", "lines": 3})
        ),
        "read_file has no argument lines; it takes: file, from_line, to_line"
    );
    assert_eq!(
        refused(&mut session, "read_file", json!({})),
        "read_file needs the argument file"
    );
    assert_eq!(
        refused(&mut session, "run_it", json!({})),
        "no tool named run_it"
    );
    assert_eq!(
        refused(&mut session, "search_text", json!({"text": "x"})),
        "text must be at least two characters"
    );
}

mod citations {
    use super::*;

    fn cite(session: &mut Session, start: u32, end: u32, quote: &str) -> Result<Value, String> {
        session.call(
            "check_citation",
            &object(json!({"file": "src/send.rs", "line_start": start, "line_end": end, "quote": quote})),
        )
    }

    #[test]
    fn lines_that_were_not_served_cannot_be_cited() {
        let scratch = system("unserved");
        let mut session = open(&scratch);
        // The text is really there, and the assistant has not been shown it.
        let refusal = cite(&mut session, 3, 3, "MAX_HEADER: usize = 4096").unwrap_err();
        assert_eq!(
            refusal,
            "the citation: this session has not served src/send.rs line 3. Read the lines with read_file, then state the fact"
        );
        call(
            &mut session,
            "read_file",
            json!({"file": "src/send.rs", "from_line": 3, "to_line": 3}),
        );
        let answer = cite(&mut session, 3, 3, "MAX_HEADER: usize = 4096").unwrap();
        assert_eq!(answer["location"], "src/send.rs:3");
        // The hash is the engine's, over exactly the cited line.
        assert_eq!(
            answer["text_sha256"],
            qs_ledger::sha256_hex(b"pub const MAX_HEADER: usize = 4096;")
        );
        // A range that reaches past what was served names the lines.
        let refusal = cite(&mut session, 3, 5, "MAX_HEADER").unwrap_err();
        assert!(refusal.contains("line 4, 5"), "{refusal}");
    }

    #[test]
    fn a_line_found_by_search_can_be_cited() {
        let scratch = system("searched");
        let mut session = open(&scratch);
        call(&mut session, "search_text", json!({"text": "x-signature"}));
        assert!(cite(&mut session, 9, 9, "header(\"x-signature\", text)").is_ok());
    }

    #[test]
    fn the_quotation_must_be_on_the_cited_lines() {
        let scratch = system("quote");
        let mut session = open(&scratch);
        call(&mut session, "read_file", json!({"file": "src/send.rs"}));
        // On another line of the same file: refused, with what is there.
        let refusal = cite(&mut session, 3, 3, "hex::encode(signature)").unwrap_err();
        assert_eq!(
            refusal,
            "the citation: the quotation is not on src/send.rs lines 3 to 3. Those lines read: pub const MAX_HEADER: usize = 4096;"
        );
        // Invented text: refused.
        assert!(cite(&mut session, 7, 7, "base64::encode(signature)").is_err());
        // Differences of white space are not differences.
        assert!(cite(
            &mut session,
            6,
            7,
            "let signature = sign(key, body);\n\t let text ="
        )
        .is_ok());
        // Case is.
        assert!(cite(&mut session, 3, 3, "max_header").is_err());
    }

    #[test]
    fn a_citation_is_bounded_and_well_formed() {
        let scratch = system("formed");
        let mut session = open(&scratch);
        call(&mut session, "read_file", json!({"file": "src/send.rs"}));
        assert!(cite(&mut session, 4, 3, "pub")
            .unwrap_err()
            .contains("is before"));
        assert!(cite(&mut session, 9, 12, "header")
            .unwrap_err()
            .contains("has 10 lines"));
        assert!(cite(&mut session, 1, 41, "use")
            .unwrap_err()
            .contains("at most 40"));
        assert!(cite(&mut session, 3, 3, " = ")
            .unwrap_err()
            .contains("at least 3 characters"));
        let refusal = session
            .call(
                "check_citation",
                &object(json!({"file": "src/missing.rs", "line_start": 1, "quote": "abc"})),
            )
            .unwrap_err();
        assert!(refusal.contains("not a file of the examined system"));
    }
}

mod inventory {
    use super::*;
    use qs_model::{Origin, Role, StopReason};

    #[test]
    fn packages_the_table_does_not_know_are_put_to_the_assistant() {
        let scratch = system("packages");
        let mut session = open(&scratch);
        // The engine alone sees no cryptography here: no row, no use.
        assert!(session.record().uses.is_empty());
        let listed = call(&mut session, "list_packages", json!({}));
        assert_eq!(listed["direct_dependencies"], 2);
        assert_eq!(listed["not_known_to_the_package_table"], 2);
        assert_eq!(
            listed["owed"],
            json!([
                "classify_package: left-pad 1.0.0 is a direct dependency the package table does not know",
                "classify_package: sigmaker 3.1.0 is a direct dependency the package table does not know",
            ])
        );
        call(
            &mut session,
            "classify_package",
            json!({"name": "left-pad", "cryptography": "no", "reason": "Pads strings; called only in src/table.rs"}),
        );
        call(
            &mut session,
            "classify_package",
            json!({"name": "sigmaker", "cryptography": "yes", "reason": "sign_detached returns a 64-byte signature"}),
        );
        let listed = call(&mut session, "list_packages", json!({"only_unknown": true}));
        assert_eq!(
            listed["owed"],
            json!([
                "declare_use: sigmaker was classified as performing cryptography and has no use"
            ])
        );
        assert_eq!(listed["packages"][0]["classified"], "no");
    }

    #[test]
    fn a_use_needs_a_locked_package_and_a_citation() {
        let scratch = system("use");
        let mut session = open(&scratch);
        let declare = |cite: Value, package: &str| {
            json!({
                "package": package, "algorithm": "Ed25519", "role": "signature",
                "operation": "Signs the body of outgoing requests", "side": "producer", "cite": cite,
            })
        };
        let line =
            json!({"file": "src/sign.rs", "line_start": 1, "quote": "extern crate sigmaker as sm"});
        // Not read yet: the citation is refused, and nothing is recorded.
        let refusal = refused(
            &mut session,
            "declare_use",
            declare(line.clone(), "sigmaker"),
        );
        assert!(
            refusal.contains("has not served src/sign.rs line 1"),
            "{refusal}"
        );
        assert!(session.record().uses.is_empty());
        call(&mut session, "read_file", json!({"file": "src/sign.rs"}));
        let refusal = refused(
            &mut session,
            "declare_use",
            declare(line.clone(), "sigmaker-pro"),
        );
        assert!(refusal.contains("not in the lock file"), "{refusal}");
        let answer = call(&mut session, "declare_use", declare(line, "sigmaker"));
        assert_eq!(answer["recorded"], "U-1");
        let record = session.record();
        assert_eq!(qs_model::validate(&record), Vec::<String>::new());
        let stated = &record.uses[0];
        assert_eq!(
            (stated.role, stated.algorithm.as_str()),
            (Role::Signature, "Ed25519")
        );
        assert_eq!(stated.package.version, "3.1.0");
        assert_eq!(stated.evidence.origin, Origin::Assistant);
        assert_eq!(stated.locations[0].display(), "src/sign.rs:1");
        assert!(stated.locations[0].text_sha256.is_some());
        // Declared without classifying first: the package owes nothing more.
        let listed = call(&mut session, "list_packages", json!({}));
        assert_eq!(listed["owed"].as_array().unwrap().len(), 1);
        assert_eq!(listed["packages"][1]["uses"], json!(["U-1"]));
    }

    #[test]
    fn not_determined_is_a_stop_and_a_classification_stands() {
        let scratch = system("undetermined");
        let mut session = open(&scratch);
        let before = session.record().stops.len();
        let answer = call(
            &mut session,
            "classify_package",
            json!({"name": "sigmaker", "cryptography": "not_determined", "reason": "Its source is not in the system"}),
        );
        let record = session.record();
        assert_eq!(record.stops.len(), before + 1);
        let stop = record
            .stops
            .iter()
            .find(|s| answer["stop"] == s.id.as_str())
            .unwrap();
        assert_eq!(
            (stop.reason, stop.origin),
            (StopReason::NotAttempted, Origin::Assistant)
        );
        assert!(stop
            .note
            .starts_with("Package sigmaker: whether it performs cryptography was not determined."));
        let refusal = refused(
            &mut session,
            "classify_package",
            json!({"name": "sigmaker", "cryptography": "no", "reason": "On second thoughts it is harmless"}),
        );
        assert!(refusal.contains("already classified"), "{refusal}");
        let refusal = refused(
            &mut session,
            "classify_package",
            json!({"name": "left-pad", "cryptography": "no", "reason": "no"}),
        );
        assert!(refusal.contains("at least 10 characters"), "{refusal}");
        let refusal = refused(
            &mut session,
            "classify_package",
            json!({"name": "left-pad", "cryptography": "maybe", "reason": "Pads strings on the left"}),
        );
        assert!(
            refusal.contains("must be one of: yes, no, not_determined"),
            "{refusal}"
        );
    }
}
