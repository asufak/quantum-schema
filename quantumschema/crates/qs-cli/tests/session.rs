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
            .find(|s| answer["stops"][0] == s.id.as_str())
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

mod facts {
    use super::*;
    use qs_model::{Action, Encoding, Object, Origin, Status, StopReason};

    fn line(file: &str, n: u32, quote: &str) -> Value {
        json!({"file": file, "line_start": n, "quote": quote})
    }

    /// Reads both files, declares the use and states the signing call.
    /// Returns the id of the source site.
    pub fn source(session: &mut Session) -> String {
        call(session, "read_file", json!({"file": "src/sign.rs"}));
        call(session, "read_file", json!({"file": "src/send.rs"}));
        call(
            session,
            "declare_use",
            json!({
                "package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
                "operation": "Signs the body of outgoing requests",
                "cite": line("src/sign.rs", 1, "extern crate sigmaker as sm"),
            }),
        );
        let answer = call(
            session,
            "add_site",
            json!({
                "object": "signature", "action": "create", "encoding": "raw", "use": "U-1",
                "today": {"bytes": 64, "algorithm": "Ed25519"},
                "cite": line("src/sign.rs", 4, "sm::sign_detached(key, body)"),
                "shows": "The signature over the body is made by the library here.",
            }),
        );
        answer["recorded"].as_str().unwrap().to_string()
    }

    /// States the header the signature is sent in. Returns the site's id.
    pub fn header(session: &mut Session, from: &str) -> String {
        let answer = call(
            session,
            "add_site",
            json!({
                "object": "signature", "action": "transport", "encoding": "hex", "from": from,
                "route": [
                    line("src/send.rs", 6, "let signature = sign(key, body);"),
                    line("src/send.rs", 7, "hex::encode(signature)"),
                ],
                "cite": line("src/send.rs", 9, "header(\"x-signature\", text)"),
                "shows": "The hex text of the signature is set as the x-signature header.",
                "enclosing": "header x-signature",
            }),
        );
        answer["recorded"].as_str().unwrap().to_string()
    }

    #[test]
    fn a_signature_is_followed_to_a_header_and_measured_by_the_engine() {
        let scratch = system("followed");
        let mut session = open(&scratch);
        let engine_alone = session.record();
        let made = source(&mut session);
        let sent = header(&mut session, &made);
        let answer = call(
            &mut session,
            "add_limit",
            json!({
                "site": sent, "value": 4096, "operator": "at_most", "unit": "characters",
                "written_in": "code", "why": "The header text is checked against MAX_HEADER before it is set.",
                "cite": {"file": "src/send.rs", "line_start": 3, "line_end": 8, "quote": "assert!(text.len() <= MAX_HEADER);"},
            }),
        );
        assert_eq!(answer["limit"], "atmost 4096 characters");
        let record = session.record();
        assert_eq!(qs_model::validate(&record), Vec::<String>::new());

        let site = record.sites.iter().find(|s| s.id == sent).unwrap();
        assert_eq!(
            (
                site.object,
                site.action,
                site.encoding,
                site.evidence.origin
            ),
            (
                Object::Signature,
                Action::Transport,
                Encoding::Hex,
                Origin::Assistant
            )
        );
        // The size of today travelled with the route, and so did the use.
        assert_eq!(site.today.as_ref().unwrap().bytes, 64);
        assert_eq!(site.use_id.as_deref(), Some("U-1"));
        assert_eq!(site.route.as_ref().unwrap().lines.len(), 2);

        // The engine's own pass found no such thing; the arithmetic is its own.
        let finding = record.findings.iter().find(|f| f.site == sent).unwrap();
        assert!(!engine_alone
            .findings
            .iter()
            .any(|f| f.impact_class == finding.impact_class && f.sizes == finding.sizes));
        let row = &finding.sizes[0];
        // ML-DSA-44 signature: 2,420 bytes, 4,840 hex characters.
        assert_eq!(
            (row.before, row.after, row.margin, row.violated),
            (Some(128), 4840, -744, Some(true))
        );
        // It rests on a size of today that was stated, so it is conditional.
        assert_eq!(finding.status, Status::Conditional);
        assert!(finding.assumptions[0]
            .starts_with("How the site was found. Stated by an assistant: The hex text"));
        assert!(finding.assumptions[0].contains("Followed from"));
        // The route is among the lines a person must read.
        let read: Vec<String> = finding.lines_to_read.iter().map(|l| l.display()).collect();
        assert_eq!(
            read,
            [
                "src/send.rs:9",
                "src/send.rs:6",
                "src/send.rs:7",
                "src/send.rs:3-8"
            ]
        );
    }

    #[test]
    fn another_partys_default_comes_from_the_table_and_never_from_the_assistant() {
        let scratch = system("default");
        let mut session = open(&scratch);
        let made = source(&mut session);
        let sent = header(&mut session, &made);
        let refusal = refused(
            &mut session,
            "add_limit",
            json!({"site": sent, "default_row": "http/header", "value": 16384, "why": "Proxies commonly limit a header line."}),
        );
        assert!(refusal.starts_with("give exactly one of"), "{refusal}");
        let refusal = refused(
            &mut session,
            "add_limit",
            json!({"site": sent, "default_row": "http/headers", "why": "Proxies commonly limit a header line."}),
        );
        assert!(
            refusal.contains("no row http/headers") && refusal.contains("http/header,"),
            "{refusal}"
        );
        call(
            &mut session,
            "add_limit",
            json!({"site": sent, "default_row": "http/header", "why": "Proxies commonly limit a header line."}),
        );
        let record = session.record();
        assert_eq!(qs_model::validate(&record), Vec::<String>::new());
        let limit = record.constraints.iter().find(|c| c.site == sent).unwrap();
        assert_eq!(
            (limit.value, limit.table_row.as_deref()),
            (8192, Some("http/header"))
        );
        assert_eq!(limit.evidence.origin, Origin::Assistant);
        assert!(!limit.evidence.located);
        let finding = record.findings.iter().find(|f| f.site == sent).unwrap();
        assert_eq!(finding.sizes[0].margin, 8192 - 4840);
        assert!(finding
            .assumptions
            .iter()
            .any(|a| a.starts_with("The limit is not this system's")));
    }

    #[test]
    fn where_no_limit_is_found_the_growth_is_reported() {
        let scratch = system("growth");
        let mut session = open(&scratch);
        let made = source(&mut session);
        let sent = header(&mut session, &made);
        call(
            &mut session,
            "add_limit",
            json!({"site": sent, "none_found": true, "why": "Searched src/ for len(), MAX and limit; none bears on the header."}),
        );
        let record = session.record();
        let finding = record.findings.iter().find(|f| f.site == sent).unwrap();
        assert_eq!(finding.impact_class, "I7");
        assert!(
            finding.arithmetic.starts_with(
                "Today (Ed25519): 128 characters. ML-DSA-44: 4,840 characters, 37.8 times"
            ),
            "{}",
            finding.arithmetic
        );
        assert!(finding.assumptions[0]
            .contains("The assistant found no limit here; it searched: Searched src/"));
        // A limit found later takes the statement's place.
        call(
            &mut session,
            "add_limit",
            json!({"site": sent, "default_row": "http/header", "why": "Proxies commonly limit a header line."}),
        );
        let refusal = refused(
            &mut session,
            "add_limit",
            json!({"site": sent, "none_found": true, "why": "Nothing was found after all."}),
        );
        assert_eq!(refusal, format!("{sent} already has a limit"));
        let record = session.record();
        assert!(!record
            .sites
            .iter()
            .find(|s| s.id == sent)
            .unwrap()
            .basis
            .as_deref()
            .unwrap()
            .contains("found no limit"));
    }

    #[test]
    fn a_site_must_say_where_its_object_comes_from() {
        let scratch = system("unrooted");
        let mut session = open(&scratch);
        let made = source(&mut session);
        let sent = json!({
            "object": "signature", "action": "transport", "encoding": "hex",
            "cite": line("src/send.rs", 9, "header(\"x-signature\", text)"),
            "shows": "The hex text of the signature is set as a header.",
        });
        let refusal = refused(&mut session, "add_site", sent.clone());
        assert!(
            refusal.contains("must say where the object comes from"),
            "{refusal}"
        );
        let mut unknown = sent.clone();
        unknown["from"] = json!("S-99");
        assert_eq!(
            refused(&mut session, "add_site", unknown),
            "from: no site S-99; list_sites gives the sites"
        );
        // A route line that was never shown, or does not say what is quoted.
        let mut invented = sent.clone();
        invented["from"] = json!(made);
        invented["route"] = json!([line("src/send.rs", 6, "let signature = forge(key);")]);
        let refusal = refused(&mut session, "add_site", invented);
        assert!(
            refusal.starts_with("route[0]: the quotation is not on src/send.rs lines 6 to 6"),
            "{refusal}"
        );
        // A source without a use, and without a size of today.
        let source = json!({
            "object": "public_key", "action": "parse", "encoding": "hex",
            "cite": line("src/sign.rs", 3, "key: &sm::Key"),
            "shows": "The key is taken as the library's key type.",
        });
        assert!(refused(&mut session, "add_site", source.clone()).contains("must name its use"));
        let mut with_use = source.clone();
        with_use["use"] = json!("U-1");
        assert!(refused(&mut session, "add_site", with_use.clone()).contains("give today"));
        with_use["use"] = json!("U-7");
        assert!(refused(&mut session, "add_site", with_use).contains("no use U-7"));
        // Another kind of object than the site it comes from needs its own size.
        let mut key = sent;
        key["from"] = json!(made);
        key["object"] = json!("public_key");
        let refusal = refused(&mut session, "add_site", key);
        assert!(
            refusal.contains("is a signature and this site is a public_key"),
            "{refusal}"
        );
        // Nothing of all that was recorded.
        assert_eq!(
            session
                .record()
                .sites
                .iter()
                .filter(|s| s.evidence.origin == Origin::Assistant)
                .count(),
            1
        );
    }

    #[test]
    fn a_value_that_is_not_on_the_cited_lines_is_said_to_be_worked_out() {
        let scratch = system("worked-out");
        let mut session = open(&scratch);
        let made = source(&mut session);
        let sent = header(&mut session, &made);
        call(
            &mut session,
            "add_limit",
            json!({
                "site": sent, "value": 4095, "operator": "at_most", "unit": "characters", "written_in": "code",
                "why": "One less than MAX_HEADER, as the comparison is read.",
                "cite": line("src/send.rs", 3, "MAX_HEADER: usize = 4096"),
            }),
        );
        let record = session.record();
        let limit = record.constraints.iter().find(|c| c.site == sent).unwrap();
        assert!(limit.basis.as_deref().unwrap().ends_with("The value 4095 is not written on the cited lines; the assistant worked it out from them"));
        // The engine's own sites keep their own limits.
        if let Some(own) = record
            .sites
            .iter()
            .find(|s| s.evidence.origin == Origin::Engine)
        {
            let refusal = refused(
                &mut session,
                "add_limit",
                json!({"site": own.id, "none_found": true, "why": "Nothing bounds it that was found."}),
            );
            assert!(refusal.contains("was found by the engine"), "{refusal}");
        }
    }

    #[test]
    fn a_stop_at_a_site_says_the_path_was_not_followed() {
        let scratch = system("stop");
        let mut session = open(&scratch);
        let made = source(&mut session);
        let answer = call(
            &mut session,
            "add_stop",
            json!({"reason": "external_party", "site": made, "note": "The request leaves for the receiver, whose limits are not in this system."}),
        );
        let record = session.record();
        let stop = record
            .stops
            .iter()
            .find(|s| answer["recorded"] == s.id.as_str())
            .unwrap();
        assert_eq!(
            (stop.reason, stop.origin),
            (StopReason::ExternalParty, Origin::Assistant)
        );
        assert_eq!(stop.location.as_ref().unwrap().display(), "src/sign.rs:4");
        assert!(stop
            .note
            .starts_with(&format!("From {made}: The request leaves")));
        assert_eq!(qs_model::validate(&record), Vec::<String>::new());
        let refusal = refused(
            &mut session,
            "add_stop",
            json!({"reason": "gave_up", "note": "It was too long to read."}),
        );
        assert!(
            refusal.contains("reason must be one of: boundary"),
            "{refusal}"
        );
    }
}

mod several_packages {
    use super::*;

    #[test]
    fn packages_that_share_a_reason_are_classified_together_or_not_at_all() {
        let scratch = system("several");
        let mut session = open(&scratch);
        // One of the two is not locked: neither is recorded.
        let refusal = refused(
            &mut session,
            "classify_package",
            json!({"names": ["left-pad", "right-pad"], "cryptography": "no", "reason": "String padding only, by their names"}),
        );
        assert!(
            refusal.contains("right-pad is not in the lock file"),
            "{refusal}"
        );
        assert_eq!(
            call(&mut session, "list_packages", json!({}))["owed"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let answer = call(
            &mut session,
            "classify_package",
            json!({"names": ["left-pad", "sigmaker"], "cryptography": "not_determined", "reason": "Neither was looked at in this session"}),
        );
        assert_eq!(answer["recorded"], json!(["left-pad", "sigmaker"]));
        // One stop for the call, naming both.
        assert_eq!(answer["stops"].as_array().unwrap().len(), 1);
        assert!(session.record().stops.iter().any(|s| s.note.starts_with(
            "Packages left-pad, sigmaker: whether it performs cryptography was not determined."
        )));
        assert!(call(&mut session, "list_packages", json!({}))["owed"]
            .as_array()
            .unwrap()
            .is_empty());
        let refusal = refused(
            &mut session,
            "classify_package",
            json!({"cryptography": "no", "reason": "No package is named here"}),
        );
        assert!(refusal.contains("needs name, or names"), "{refusal}");
    }
}

mod coverage {
    use super::*;

    #[test]
    fn the_coverage_statement_names_the_assistant_and_what_it_was_served() {
        let scratch = system("coverage");
        let mut session = open(&scratch);
        session.set_client("example-client", "2.1");
        let made = facts::source(&mut session);
        facts::header(&mut session, &made);
        call(
            &mut session,
            "classify_package",
            json!({"name": "left-pad", "cryptography": "no", "reason": "Pads strings on the left; no keys"}),
        );
        let record = session.record();
        assert!(record.assisted);
        assert_eq!(qs_model::validate(&record), Vec::<String>::new());
        let tool = &record.coverage.tools[1];
        assert_eq!(
            (tool.name.as_str(), tool.version.as_str()),
            ("assistant (example-client)", "2.1")
        );
        assert_eq!(tool.miss_rate, None);
        assert!(tool.blind_spots[0].starts_with(
            "An AI assistant stated 3 facts (1 uses, 2 sites, 0 limits) and 0 stops."
        ));
        let note = |name: &str| {
            record
                .coverage
                .asset_sources
                .iter()
                .find(|s| s.source == name)
                .unwrap()
                .note
                .clone()
        };
        assert!(note("Source code").ends_with("Files of any kind served to an assistant through the engine: 2 in full, 0 in part, 15 lines in all; 0 more were searched and no line of them was served"), "{}", note("Source code"));
        assert!(note("Dependencies").contains("2 direct dependencies have no row in the package table and were put to an assistant: a use was declared for 1; 1 were set aside as not performing cryptography on the assistant's reason alone (left-pad); for 0 it was not determined; 0 were not classified."), "{}", note("Dependencies"));
    }

    #[test]
    fn a_session_in_which_nothing_was_stated_is_still_marked() {
        let scratch = system("silent");
        let session = open(&scratch);
        let record = session.record();
        // The assistant was there, and the record says what it did not do.
        assert!(record.assisted);
        assert_eq!(record.coverage.tools[1].name, "assistant (not named)");
        let dependencies = &record.coverage.asset_sources[0];
        assert!(
            dependencies.note.contains("2 were not classified"),
            "{}",
            dependencies.note
        );
    }
}

mod steps {
    use super::*;

    fn current(session: &mut Session) -> (Value, Vec<u64>) {
        let status = call(session, "assessment_status", json!({}));
        let owes = status["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["owes"].as_u64().unwrap())
            .collect();
        (status["current_step"].clone(), owes)
    }

    fn classify(session: &mut Session, name: &str, performs: &str) {
        call(
            session,
            "classify_package",
            json!({"name": name, "cryptography": performs, "reason": "As its use in src/ shows, read in this session"}),
        );
    }

    #[test]
    fn the_assessment_moves_step_by_step_and_finishes_only_when_nothing_is_owed() {
        let scratch = system("whole");
        let out = scratch.0.join("out");
        let mut session = open(&scratch);
        session.write_to(&out).unwrap();

        // Step 1. The engine alone would have reported nothing here, and
        // said nothing of the library it does not know.
        assert_eq!(
            current(&mut session),
            (json!("inventory"), vec![2, 0, 0, 0])
        );
        let refusal = refused(&mut session, "finish", json!({}));
        assert!(
            refusal.starts_with("not finished: 2 thing(s) are still owed."),
            "{refusal}"
        );
        assert!(
            refusal.contains("[inventory] classify_package: sigmaker 3.1.0"),
            "{refusal}"
        );
        assert!(!out.exists());
        classify(&mut session, "left-pad", "no");
        classify(&mut session, "sigmaker", "yes");
        assert_eq!(
            current(&mut session),
            (json!("inventory"), vec![1, 0, 0, 0])
        );

        // Step 2: the use owes a source.
        call(&mut session, "read_file", json!({"file": "src/sign.rs"}));
        call(&mut session, "read_file", json!({"file": "src/send.rs"}));
        call(
            &mut session,
            "declare_use",
            json!({
                "package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
                "operation": "Signs the body of outgoing requests",
                "cite": {"file": "src/sign.rs", "line_start": 1, "quote": "extern crate sigmaker as sm"},
            }),
        );
        assert_eq!(current(&mut session), (json!("sources"), vec![0, 1, 0, 0]));
        let made = call(
            &mut session,
            "add_site",
            json!({
                "object": "signature", "action": "create", "encoding": "raw", "use": "U-1",
                "today": {"bytes": 64, "algorithm": "Ed25519"},
                "cite": {"file": "src/sign.rs", "line_start": 4, "quote": "sm::sign_detached(key, body)"},
                "shows": "The signature over the body is made by the library here.",
            }),
        )["recorded"]
            .as_str()
            .unwrap()
            .to_string();

        // Step 3: the source owes a place it goes to.
        assert_eq!(current(&mut session), (json!("trace"), vec![0, 0, 1, 0]));
        let sent = facts::header(&mut session, &made);

        // Step 4: that place owes a limit.
        assert_eq!(current(&mut session), (json!("limits"), vec![0, 0, 0, 1]));
        let refusal = refused(&mut session, "finish", json!({}));
        assert!(
            refusal.contains(&format!("[limits] add_limit: {sent} (src/send.rs:9)")),
            "{refusal}"
        );
        call(
            &mut session,
            "add_limit",
            json!({"site": sent, "default_row": "http/header", "why": "Proxies commonly limit a header line."}),
        );
        let status = call(&mut session, "assessment_status", json!({}));
        assert_eq!(
            (status["current_step"].clone(), status["can_finish"].clone()),
            (Value::Null, json!(true))
        );
        assert_eq!(
            status["stated_by_you"],
            json!({"uses": 1, "sites": 2, "limits": 1, "stops": 0, "no_limit_found_at": 0})
        );

        let answer = call(&mut session, "finish", json!({}));
        assert_eq!(answer["finished"], true);
        assert_eq!(answer["assisted"], true);
        // The record on disk is valid, and the documents say what it is.
        assert_eq!(qs_cli::check_dir(&out).unwrap(), Vec::<String>::new());
        let report = fs::read_to_string(out.join("06-impact-report.md")).unwrap();
        assert!(report.contains("**assisted: some facts were stated by an AI assistant"));
        assert!(
            report.contains("3,352"),
            "the margin under the header default"
        );
        // Nothing was written into the examined system.
        assert_eq!(fs::read_dir(scratch.0.join("system")).unwrap().count(), 4);
    }

    #[test]
    fn a_stop_meets_an_obligation_and_stays_in_the_record() {
        let scratch = system("stopped");
        let mut session = open(&scratch);
        classify(&mut session, "left-pad", "no");
        classify(&mut session, "sigmaker", "not_determined");
        // Not determined is a stop: the inventory owes nothing more.
        assert_eq!(current(&mut session), (Value::Null, vec![0, 0, 0, 0]));
        let made = facts::source(&mut session);
        assert_eq!(current(&mut session).1, vec![0, 0, 1, 0]);
        call(
            &mut session,
            "add_stop",
            json!({"reason": "effort_limit", "site": made, "note": "The callers of sign were not read in this session."}),
        );
        assert_eq!(current(&mut session).1, vec![0, 0, 0, 0]);
        let answer = call(&mut session, "finish", json!({}));
        // No output directory was set: nothing is written, and it says so.
        assert_eq!(answer["written"], Value::Null);
        assert_eq!(
            answer["stops"].as_u64().unwrap() as usize,
            session.record().stops.len()
        );
        assert!(session
            .record()
            .stops
            .iter()
            .any(|s| s.note.contains("The callers of sign were not read")));
    }

    #[test]
    fn a_use_with_no_source_can_be_met_by_a_stop_that_names_it() {
        let scratch = system("no-source");
        let mut session = open(&scratch);
        classify(&mut session, "left-pad", "no");
        call(
            &mut session,
            "search_text",
            json!({"text": "sigmaker", "under": "src/"}),
        );
        call(
            &mut session,
            "declare_use",
            json!({
                "package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
                "operation": "Named in src/sign.rs; calls not located",
                "cite": {"file": "src/sign.rs", "line_start": 1, "quote": "extern crate sigmaker"},
            }),
        );
        assert_eq!(current(&mut session), (json!("sources"), vec![0, 1, 0, 0]));
        call(
            &mut session,
            "add_stop",
            json!({"reason": "not_attempted", "use": "U-1", "note": "Where the library is called was not looked for."}),
        );
        assert_eq!(current(&mut session), (Value::Null, vec![0, 0, 0, 0]));
    }

    #[test]
    fn the_output_directory_must_be_outside_the_system() {
        let scratch = system("inside");
        let mut session = open(&scratch);
        let refusal = session.write_to(&scratch.0.join("system/out")).unwrap_err();
        assert!(
            refusal.contains("is inside the system being examined"),
            "{refusal}"
        );
    }
}

mod journal {
    use super::*;
    use qs_cli::session::JOURNAL_FILE;

    fn resume(scratch: &Scratch) -> Result<Session, String> {
        let target = resolve_target("ML-DSA-44", &[]).unwrap();
        Session::resume(
            &scratch.0.join("system"),
            target,
            None,
            &scratch.0.join("out"),
        )
    }

    fn entries(scratch: &Scratch) -> Vec<Value> {
        fs::read_to_string(scratch.0.join("out").join(JOURNAL_FILE))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn a_session_started_again_continues_and_gives_the_same_record() {
        let scratch = system("resumed");
        let mut first = resume(&scratch).unwrap();
        first.set_client("example-client", "2.1");
        let made = facts::source(&mut first);
        let sent = facts::header(&mut first, &made);
        // Refused calls and calls that only look are not kept.
        refused(
            &mut first,
            "add_limit",
            json!({"site": "S-99", "none_found": true, "why": "There is no such site."}),
        );
        call(&mut first, "assessment_status", json!({}));
        call(&mut first, "list_files", json!({}));
        let kept = entries(&scratch);
        assert_eq!(kept[0]["journal"], 1);
        assert_eq!(kept[0]["target"], "ML-DSA-44");
        let tools: Vec<&str> = kept[2..]
            .iter()
            .map(|e| e["tool"].as_str().unwrap())
            .collect();
        assert_eq!(
            tools,
            [
                "read_file",
                "read_file",
                "declare_use",
                "add_site",
                "add_site"
            ]
        );
        assert_eq!(kept[1]["client"]["name"], "example-client");
        let before = first.record();
        drop(first);

        let mut second = resume(&scratch).unwrap();
        assert_eq!(second.record(), before);
        // Replaying did not write the calls a second time.
        assert_eq!(entries(&scratch).len(), kept.len());
        // The lines served before can still be cited, and work goes on.
        call(
            &mut second,
            "add_limit",
            json!({"site": sent, "default_row": "http/header", "why": "Proxies commonly limit a header line."}),
        );
        assert_eq!(entries(&scratch).len(), kept.len() + 1);
        assert_eq!(resume(&scratch).unwrap().record(), second.record());
    }

    #[test]
    fn a_journal_of_another_revision_or_target_is_refused() {
        let scratch = system("moved");
        let mut session = resume(&scratch).unwrap();
        facts::source(&mut session);
        drop(session);
        let other = resolve_target("ML-DSA-65", &[]).unwrap();
        let refusal = Session::resume(
            &scratch.0.join("system"),
            other,
            None,
            &scratch.0.join("out"),
        )
        .err()
        .unwrap();
        assert!(
            refusal.contains(
                "was written for target \"ML-DSA-44\" and this session has \"ML-DSA-65\""
            ),
            "{refusal}"
        );
        // The system changes: the revision is no longer the journal's.
        fs::write(scratch.0.join("system/src/extra.rs"), "pub fn extra() {}\n").unwrap();
        let refusal = resume(&scratch).err().unwrap();
        assert!(refusal.contains("was written for revision"), "{refusal}");
    }

    #[test]
    fn a_journal_that_was_altered_does_not_repeat() {
        let scratch = system("altered");
        let mut session = resume(&scratch).unwrap();
        facts::source(&mut session);
        drop(session);
        let path = scratch.0.join("out").join(JOURNAL_FILE);
        let text = fs::read_to_string(&path).unwrap();
        // The quotation of the signing call is changed to text that is
        // not in the file: on replay the citation is refused.
        let altered = text.replace("sm::sign_detached(key, body)", "sm::forge(key, body)");
        assert_ne!(altered, text);
        fs::write(&path, altered).unwrap();
        let refusal = resume(&scratch).err().unwrap();
        assert!(refusal.contains("entry 4 is no longer accepted, so the journal does not repeat: cite: the quotation is not on src/sign.rs lines 4 to 4"), "{refusal}");
    }
}
