//! `quantumschema method`, run as a client, an agent with a shell and a
//! person would run it.

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A system in Go: the method does not depend on the engine's readers.
fn system(name: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("qs-method-cli-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("system")).unwrap();
    fs::write(
        dir.join("system/sign.go"),
        "package demo\n\nimport \"crypto/ed25519\"\n\nfunc Sign(k ed25519.PrivateKey, m []byte) (out [64]byte) {\n\tcopy(out[:], ed25519.Sign(k, m))\n\treturn\n}\n",
    )
    .unwrap();
    Scratch(dir)
}

fn command(scratch: &Scratch, verb: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_quantumschema"));
    command
        .args(["method", verb])
        .arg(scratch.0.join("system"))
        .arg("--out")
        .arg(scratch.0.join("out"));
    command
}

fn once(scratch: &Scratch, tool: &str, arguments: Value) -> Output {
    command(scratch, "call")
        .args([tool, &arguments.to_string()])
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[test]
fn a_client_is_told_the_method_and_goes_by_its_status() {
    let scratch = system("serve");
    let mut child = command(&scratch, "serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let messages = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "clientInfo": {"name": "test-client", "version": "1.0"}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "method_status", "arguments": {}}}),
    ];
    let input: String = messages.iter().map(|m| format!("{m}\n")).collect();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let answers: Vec<Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(answers.len(), 3);
    let told = answers[0]["result"]["instructions"].as_str().unwrap();
    assert!(told.starts_with("This server holds PQ-Trace"));
    assert_eq!(answers[1]["result"]["tools"].as_array().unwrap().len(), 12);
    let text = answers[2]["result"]["content"][0]["text"].as_str().unwrap();
    let status: Value = serde_json::from_str(text).unwrap();
    assert!(status["next"]
        .as_str()
        .unwrap()
        .starts_with("Stage 1 (Scope)"));
    // An agent with a shell can read the same instructions.
    let printed = command(&scratch, "call")
        .arg("instructions")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(printed.stdout).unwrap().trim_end(), told);
}

#[test]
fn single_calls_go_on_from_one_another() {
    let scratch = system("call");
    let entry = json!({
        "kind": "use",
        "fields": { "id": "signing", "algorithm": "Ed25519", "role": "signature", "side": "produces", "negotiated": "no", "component": "crypto/ed25519", "protects": "messages", "protected_for": "unknown", "provisional_class": "C" },
        "cite": [{ "file": "sign.go", "line_start": 6, "quote": "ed25519.Sign(k, m)" }],
    });
    let refused = once(&scratch, "record", entry.clone());
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        stderr(&refused).contains("has not served sign.go line 6"),
        "{}",
        stderr(&refused)
    );
    assert!(once(&scratch, "read_file", json!({ "file": "sign.go" }))
        .status
        .success());
    let done = once(&scratch, "record", entry);
    assert!(done.status.success(), "{}", stderr(&done));
    assert!(once(&scratch, "write_artefacts", json!({}))
        .status
        .success());
    let inventory = fs::read_to_string(scratch.0.join("out/02-inventory.md")).unwrap();
    assert!(inventory.contains("| signing | Ed25519"), "{inventory}");
    let files: Vec<_> = fs::read_dir(scratch.0.join("system")).unwrap().collect();
    assert_eq!(files.len(), 1, "nothing is written inside the system");
}

#[test]
fn signing_needs_a_terminal_and_an_output_directory_outside_the_system() {
    let scratch = system("sign");
    let output = command(&scratch, "sign")
        .args(["--stage", "1", "--role", "system_owner"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("signed by a person in a terminal"),
        "{}",
        stderr(&output)
    );

    let inside = Command::new(env!("CARGO_BIN_EXE_quantumschema"))
        .args(["method", "call"])
        .arg(scratch.0.join("system"))
        .arg("--out")
        .arg(scratch.0.join("system/out"))
        .arg("method_status")
        .output()
        .unwrap();
    assert_eq!(inside.status.code(), Some(2));
    assert!(
        stderr(&inside).contains("is inside the system"),
        "{}",
        stderr(&inside)
    );
}
