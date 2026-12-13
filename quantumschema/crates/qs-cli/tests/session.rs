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
