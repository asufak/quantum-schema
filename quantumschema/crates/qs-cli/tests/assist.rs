//! `quantumschema assist` and `quantumschema call`, run as a client or
//! an agent with a shell would run them.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\ndependencies = [\n \"sigmaker\",\n]\n\n[[package]]\nname = \"sigmaker\"\nversion = \"3.1.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
const MANIFEST: &str = "[package]\nname = \"demo\"\n\n[dependencies]\nsigmaker = \"3\"\n";
const SIGN: &str = "pub(crate) extern crate sigmaker as sm;\n\npub fn sign(key: &sm::Key, body: &[u8]) -> [u8; 64] {\n    sm::sign_detached(key, body)\n}\n";

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn system(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("qs-assist-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("system/src")).unwrap();
    fs::write(dir.join("system/Cargo.toml"), MANIFEST).unwrap();
    fs::write(dir.join("system/Cargo.lock"), LOCK).unwrap();
    fs::write(dir.join("system/src/sign.rs"), SIGN).unwrap();
    Scratch(dir)
}

fn command(scratch: &Scratch, verb: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_quantumschema"));
    command
        .arg(verb)
        .arg(scratch.0.join("system"))
        .args(["--target", "ML-DSA-44", "--out"])
        .arg(scratch.0.join("out"));
    command
}

fn serve(scratch: &Scratch, messages: &[Value]) -> Vec<Value> {
    let mut child = command(scratch, "assist")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command starts");
    let input: String = messages.iter().map(|m| format!("{m}\n")).collect();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("every line of output is a message"))
        .collect()
}

fn tool(id: u32, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": arguments}})
}

fn text(answer: &Value) -> Value {
    let text = answer["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap_or_else(|_| json!(text))
}

#[test]
fn an_assistant_carries_out_an_assessment_over_the_protocol() {
    let scratch = system("served");
    let cite =
        |line: u32, quote: &str| json!({"file": "src/sign.rs", "line_start": line, "quote": quote});
    let answers = serve(
        &scratch,
        &[
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18", "clientInfo": {"name": "test-client", "version": "1.0"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            tool(3, "assessment_status", json!({})),
            // Stated before the file was read: refused.
            tool(
                4,
                "declare_use",
                json!({"package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
                "operation": "Signs request bodies", "cite": cite(1, "extern crate sigmaker as sm")}),
            ),
            tool(5, "read_file", json!({"file": "src/sign.rs"})),
            tool(
                6,
                "declare_use",
                json!({"package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
                "operation": "Signs request bodies", "cite": cite(1, "extern crate sigmaker as sm")}),
            ),
            tool(
                7,
                "add_site",
                json!({"object": "signature", "action": "create", "encoding": "raw", "use": "U-1",
                "today": {"bytes": 64, "algorithm": "Ed25519"}, "cite": cite(4, "sm::sign_detached(key, body)"),
                "shows": "The signature is made by the library here."}),
            ),
            tool(
                8,
                "add_site",
                json!({"object": "signature", "action": "transport", "encoding": "raw", "from": "S-1",
                "cite": cite(3, "-> [u8; 64]"), "shows": "The signature is returned to the caller as 64 raw bytes."}),
            ),
            tool(
                9,
                "add_limit",
                json!({"site": "S-2", "value": 64, "operator": "exactly", "unit": "bytes",
                "written_in": "code", "why": "The return type holds exactly 64 bytes.", "cite": cite(3, "[u8; 64]")}),
            ),
            tool(10, "list_findings", json!({})),
            tool(11, "finish", json!({})),
        ],
    );
    assert_eq!(answers.len(), 11);
    assert!(answers[0]["result"]["instructions"]
        .as_str()
        .unwrap()
        .starts_with("This server lets you carry out an assessment"));
    let names: Vec<&str> = answers[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "assessment_status",
            "finish",
            "list_files",
            "read_file",
            "search_text",
            "check_citation",
            "list_packages",
            "classify_package",
            "declare_use",
            "add_site",
            "add_limit",
            "add_stop",
            "record_summary",
            "coverage",
            "list_findings",
            "explain_finding",
            "list_stops",
            "list_sites",
            "inventory",
        ]
    );
    assert_eq!(text(&answers[2])["current_step"], "inventory");
    assert_eq!(answers[3]["result"]["isError"], true);
    assert!(text(&answers[3])
        .as_str()
        .unwrap()
        .starts_with("Refused: cite: this session has not served src/sign.rs line 1"));
    assert_eq!(text(&answers[5])["recorded"], "U-1");
    assert_eq!(text(&answers[8])["recorded"], "C-1");
    // The reading tools see the record as it stands: the engine did the sum.
    let findings = text(&answers[9]);
    assert_eq!(findings["result"]["findings"][0]["margin"], 64 - 2420);
    assert_eq!(findings["result"]["findings"][0]["violated"], true);
    let finished = text(&answers[10]);
    assert_eq!(finished["finished"], true);
    let record: Value =
        serde_json::from_str(&fs::read_to_string(scratch.0.join("out/record.json")).unwrap())
            .unwrap();
    assert_eq!(record["assisted"], true);
    assert_eq!(
        record["coverage"]["tools"][1]["name"],
        "assistant (test-client)"
    );
    assert_eq!(record["sites"][1]["evidence"]["origin"], "assistant");
}

fn once(scratch: &Scratch, name: &str, arguments: Option<Value>) -> Output {
    let mut command = command(scratch, "call");
    command.arg(name);
    if let Some(arguments) = arguments {
        command.arg(arguments.to_string());
    }
    command.output().unwrap()
}

fn printed(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn one_call_at_a_time_continues_the_same_assessment() {
    let scratch = system("calls");
    let listed = printed(&once(&scratch, "tools", None));
    assert_eq!(listed.as_array().unwrap().len(), 19);
    let cite =
        json!({"file": "src/sign.rs", "line_start": 1, "quote": "extern crate sigmaker as sm"});
    let declare = json!({"package": "sigmaker", "algorithm": "Ed25519", "role": "signature",
        "operation": "Signs request bodies", "cite": cite});
    // A refusal: said on standard error, exit code 1, nothing kept.
    let refused = once(&scratch, "declare_use", Some(declare.clone()));
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr)
        .starts_with("refused: cite: this session has not served"));
    // Each call is its own process; the journal carries the session.
    printed(&once(
        &scratch,
        "read_file",
        Some(json!({"file": "src/sign.rs"})),
    ));
    assert_eq!(
        printed(&once(&scratch, "declare_use", Some(declare)))["recorded"],
        "U-1"
    );
    let status = printed(&once(&scratch, "assessment_status", None));
    assert_eq!(status["current_step"], "sources");
    assert_eq!(status["stated_by_you"]["uses"], 1);
    assert_eq!(status["served"]["files_in_full"], 1);
    // The reading tools answer on the record so far.
    let inventory = printed(&once(&scratch, "inventory", None));
    assert_eq!(inventory["result"]["uses"][0]["algorithm"], "Ed25519");
    // Arguments that are not an object are an error of use, not a refusal.
    let wrong = once(&scratch, "read_file", Some(json!(["src/sign.rs"])));
    assert_eq!(wrong.status.code(), Some(2));
    let journal = fs::read_to_string(scratch.0.join("out/journal.jsonl")).unwrap();
    assert_eq!(
        journal.lines().filter(|l| l.contains("\"tool\"")).count(),
        2 + 1
    );
}

#[test]
fn the_output_directory_inside_the_system_is_refused_before_anything_is_written() {
    let scratch = system("inside");
    let inside: &Path = &scratch.0.join("system/out");
    let output = Command::new(env!("CARGO_BIN_EXE_quantumschema"))
        .arg("call")
        .arg(scratch.0.join("system"))
        .args(["--target", "ML-DSA-44", "--out"])
        .arg(inside)
        .arg("assessment_status")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("is inside the system being examined"));
    assert!(!inside.exists());
}
