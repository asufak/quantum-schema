//! `quantumschema mcp`: the command, run as a client would run it.

use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn run(dir: &Path, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_quantumschema"))
        .arg("mcp")
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the command starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    // Standard input is closed here: the server ends when its input does.
    child.wait_with_output().unwrap()
}

fn example() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/example")
}

#[test]
fn a_session_over_standard_input_and_output() {
    let input = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "explain_finding", "arguments": {"id": "F-3"}}}),
    ]
    .iter()
    .map(|m| format!("{m}\n"))
    .collect::<String>();
    let output = run(&example(), &input);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let lines: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).expect("every line of output is a message"))
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "quantumschema");
    let names: Vec<&str> = lines[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "record_summary",
            "coverage",
            "list_findings",
            "explain_finding",
            "list_stops",
            "list_sites",
            "inventory"
        ]
    );
    let text = lines[2]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("2,640"));
}

#[test]
fn nothing_is_served_from_a_directory_without_a_valid_record() {
    let dir = std::env::temp_dir().join(format!("qs-mcp-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let missing = run(&dir, "");
    assert_eq!(missing.status.code(), Some(2));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("cannot read"));

    // A record that reads but does not add up: one finding dropped, so
    // the counts by status no longer match.
    let text = std::fs::read_to_string(example().join("record.json")).unwrap();
    let mut record: Value = serde_json::from_str(&text).unwrap();
    record["findings"].as_array_mut().unwrap().pop();
    std::fs::write(dir.join("record.json"), record.to_string()).unwrap();
    let invalid = run(&dir, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("not a valid record"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_record_is_not_changed_by_being_served() {
    let path = example().join("record.json");
    let before = std::fs::read(&path).unwrap();
    let listing = |dir: &Path| {
        let mut names: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        names.sort();
        names
    };
    let files = listing(&example());
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"coverage\"}}\n";
    assert!(run(&example(), input).status.success());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert_eq!(listing(&example()), files);
}
