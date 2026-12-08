//! A session with the server, on the worked example record.

use qs_mcp::{Server, METHOD_NOT_FOUND, PROTOCOL_VERSIONS};
use serde_json::{json, Value};

const EXAMPLE: &str = include_str!("../../../spec/example/record.json");

fn server() -> Server {
    Server::new(serde_json::from_str(EXAMPLE).expect("the example record"))
}

fn ask(server: &Server, message: Value) -> Value {
    let line = server
        .handle_line(&message.to_string())
        .expect("a request is answered");
    serde_json::from_str(&line).unwrap()
}

#[test]
fn initialize_names_the_server_and_speaks_the_clients_version_if_known() {
    let server = server();
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"}
        }}),
    );
    assert_eq!(answer["id"], 1);
    assert_eq!(answer["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(answer["result"]["serverInfo"]["name"], "quantumschema");
    assert!(answer["result"]["capabilities"]["tools"].is_object());
}

#[test]
fn an_unknown_version_gets_the_servers_newest() {
    let server = server();
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "1999-01-01"}}),
    );
    assert_eq!(answer["result"]["protocolVersion"], PROTOCOL_VERSIONS[0]);
}

#[test]
fn ping_is_answered_and_notifications_are_not() {
    let server = server();
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": "p", "method": "ping"}),
    );
    assert_eq!(answer, json!({"jsonrpc": "2.0", "id": "p", "result": {}}));
    for method in [
        "notifications/initialized",
        "notifications/cancelled",
        "notifications/unheard-of",
    ] {
        let note = json!({"jsonrpc": "2.0", "method": method});
        assert_eq!(server.handle_line(&note.to_string()), None);
    }
}

#[test]
fn an_unknown_method_is_refused_with_the_standard_error() {
    let server = server();
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/list"}),
    );
    assert_eq!(answer["error"]["code"], METHOD_NOT_FOUND);
    assert_eq!(answer["id"], 2);
}

#[test]
fn a_whole_session_over_the_streams() {
    let server = server();
    let input = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        "\n\n",
        "this is not json\n",
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
        "\n",
    );
    let mut output = Vec::new();
    server.serve(input.as_bytes(), &mut output).unwrap();
    let lines: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    // One answer each for initialize, the bad line and ping.
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["id"], 1);
    assert_eq!(lines[1]["error"]["code"], -32700);
    assert_eq!(lines[2]["id"], 2);
}

/// Calls a tool and reads the JSON it returned.
fn call(server: &Server, name: &str, arguments: Value) -> Result<Value, String> {
    let answer = ask(
        server,
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": name, "arguments": arguments}}),
    );
    let result = &answer["result"];
    let text = result["content"][0]["text"].as_str().expect("text content");
    if result["isError"] == true {
        Err(text.to_string())
    } else {
        Ok(serde_json::from_str(text).expect("a tool returns JSON"))
    }
}

fn listed(server: &Server) -> Vec<Value> {
    let answer = ask(
        server,
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
    );
    answer["result"]["tools"].as_array().unwrap().clone()
}

#[test]
fn every_listed_tool_is_read_only_and_closed_to_unknown_arguments() {
    let server = server();
    let tools = listed(&server);
    assert!(!tools.is_empty());
    for tool in &tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true, "{tool}");
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
        assert!(tool["description"].as_str().unwrap().len() > 40);
    }
}

#[test]
fn the_summary_counts_what_the_record_holds() {
    let server = server();
    let record = server.record();
    let summary = call(&server, "record_summary", json!({})).unwrap();
    assert_eq!(summary["system"]["name"], record.system.name.as_str());
    assert_eq!(
        summary["target"]["algorithm"],
        record.target.algorithm.as_str()
    );
    assert_eq!(summary["counts"]["findings"], record.findings.len());
    assert_eq!(summary["counts"]["stops"], record.stops.len());
    assert_eq!(summary["counts"]["findings_by_status"]["established"], 0);
    assert_eq!(summary["files"]["in_scope"], record.ledger.totals.in_scope);
}

#[test]
fn a_call_that_cannot_be_made() {
    let server = server();
    // An unknown tool and arguments of the wrong shape: protocol errors.
    for params in [
        json!({"name": "delete_everything"}),
        json!({"arguments": {}}),
        json!({"name": "record_summary", "arguments": [1]}),
    ] {
        let answer = ask(
            &server,
            json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": params}),
        );
        assert_eq!(answer["error"]["code"], -32602, "{answer}");
    }
    // An argument the tool does not have: the tool says so.
    let refused = call(&server, "record_summary", json!({"verbose": true})).unwrap_err();
    assert!(refused.contains("takes no arguments"), "{refused}");
    // No arguments at all is the same as none given.
    let answer = ask(
        &server,
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "record_summary"}}),
    );
    assert_eq!(answer["result"]["isError"], false);
}

#[test]
fn coverage_gives_the_blind_spots_and_the_miss_rate_as_recorded() {
    let server = server();
    let record = server.record();
    let coverage = call(&server, "coverage", json!({})).unwrap();
    assert_eq!(
        coverage["tools"],
        serde_json::to_value(&record.coverage.tools).unwrap()
    );
    assert_eq!(
        coverage["completeness"]["basis"],
        record.coverage.completeness.basis.as_str()
    );
    assert_eq!(
        coverage["files"]["not_examined"],
        record.ledger.totals.not_examined
    );
    let counted: u64 = coverage["files_not_read_in_full_by_reason"]
        .as_object()
        .unwrap()
        .values()
        .map(|n| n.as_u64().unwrap())
        .sum();
    let with_reason = record
        .ledger
        .files
        .iter()
        .filter(|f| f.reason.is_some())
        .count();
    assert_eq!(counted, with_reason as u64);
}
