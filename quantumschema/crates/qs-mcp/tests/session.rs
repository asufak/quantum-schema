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
