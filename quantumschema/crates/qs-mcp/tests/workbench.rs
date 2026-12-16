//! The server on a workbench: its tools come first, calls are passed on,
//! and the reading tools answer from the record as it then stands.

use qs_mcp::{ListedTool, Server, Workbench};
use qs_model::Record;
use serde_json::{json, Map, Value};

const EXAMPLE: &str = include_str!("../../../spec/example/record.json");

/// A workbench with one tool, which removes the record's last finding.
struct Bench {
    record: Record,
    keeps_a_record: bool,
    client: Option<(String, String)>,
}

impl Workbench for Bench {
    fn instructions(&self) -> String {
        "Work through the steps.".to_string()
    }

    fn tools(&self) -> Vec<ListedTool> {
        vec![ListedTool {
            name: "drop_last".to_string(),
            description: "Removes the last finding.".to_string(),
            properties: json!({ "why": { "type": "string" } }),
            required: vec!["why".to_string()],
            reads_only: false,
        }]
    }

    fn call(&mut self, name: &str, arguments: &Map<String, Value>) -> Result<Value, String> {
        assert_eq!(name, "drop_last");
        if !arguments.contains_key("why") {
            return Err("drop_last needs the argument why".to_string());
        }
        self.record.findings.pop();
        Ok(json!({ "left": self.record.findings.len(), "client": self.client }))
    }

    fn record(&self) -> Option<Record> {
        self.keeps_a_record.then(|| self.record.clone())
    }

    fn client(&mut self, name: &str, version: &str) {
        self.client = Some((name.to_string(), version.to_string()));
    }
}

fn server() -> Server {
    bench(true)
}

fn bench(keeps_a_record: bool) -> Server {
    Server::on(Box::new(Bench {
        record: serde_json::from_str(EXAMPLE).unwrap(),
        keeps_a_record,
        client: None,
    }))
}

fn ask(server: &Server, message: Value) -> Value {
    serde_json::from_str(&server.handle_line(&message.to_string()).unwrap()).unwrap()
}

fn call(server: &Server, name: &str, arguments: Value) -> Value {
    ask(
        server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}),
    )["result"]
        .clone()
}

#[test]
fn the_workbench_gives_the_instructions_and_is_told_the_client() {
    let server = server();
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "clientInfo": {"name": "a-client", "version": "9"}
        }}),
    );
    assert_eq!(answer["result"]["instructions"], "Work through the steps.");
    let done = call(&server, "drop_last", json!({"why": "to see"}));
    let said: Value = serde_json::from_str(done["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(said["client"], json!(["a-client", "9"]));
}

#[test]
fn its_tools_are_listed_first_and_marked_as_writing() {
    let server = server();
    let listed = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
    );
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools[0]["name"], "drop_last");
    assert_eq!(tools[0]["annotations"]["readOnlyHint"], false);
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["why"]));
    assert_eq!(tools[0]["inputSchema"]["additionalProperties"], false);
    // The reading tools follow, unchanged.
    assert_eq!(tools[1]["name"], "record_summary");
    assert_eq!(tools[1]["annotations"]["readOnlyHint"], true);
    assert_eq!(tools.len(), 8);
}

#[test]
fn the_reading_tools_answer_from_the_record_as_it_stands() {
    let server = server();
    let count = |server: &Server| {
        let summary = call(server, "record_summary", json!({}));
        let text: Value =
            serde_json::from_str(summary["content"][0]["text"].as_str().unwrap()).unwrap();
        text["result"]["counts"]["findings"].as_u64().unwrap()
    };
    let before = count(&server);
    assert_eq!(before as usize, server.record().unwrap().findings.len());
    let done = call(&server, "drop_last", json!({"why": "to see"}));
    assert_eq!(done["isError"], false);
    assert_eq!(count(&server), before - 1);
}

#[test]
fn a_refusal_is_a_result_the_assistant_can_read() {
    let server = server();
    let refused = call(&server, "drop_last", json!({}));
    assert_eq!(refused["isError"], true);
    assert_eq!(
        refused["content"][0]["text"],
        "Refused: drop_last needs the argument why"
    );
    // Nothing changed.
    let example: Record = serde_json::from_str(EXAMPLE).unwrap();
    assert_eq!(
        server.record().unwrap().findings.len(),
        example.findings.len()
    );
}

#[test]
fn a_workbench_without_a_record_offers_its_own_tools_alone() {
    let server = bench(false);
    assert!(server.record().is_none());
    let none = serde_json::Map::new();
    let tools: Value = serde_json::from_str(&server.call_once("tools", &none).unwrap()).unwrap();
    assert_eq!(tools.as_array().unwrap().len(), 1);
    assert_eq!(tools[0]["name"], "drop_last");
    assert_eq!(
        server.call_once("drop_last", &none).unwrap_err(),
        "drop_last needs the argument why"
    );
    assert_eq!(
        server.call_once("record_summary", &none).unwrap_err(),
        "tool not known: record_summary"
    );
}
