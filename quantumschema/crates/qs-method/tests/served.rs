//! The tools as a client sees them.

mod common;
use common::*;
use qs_mcp::Server;
use qs_method::{sign, Signing};
use serde_json::{json, Value};

fn call(server: &Server, name: &str, arguments: Value) -> Result<Value, String> {
    server
        .call_once(name, &object(arguments))
        .map(|text| serde_json::from_str(&text).unwrap())
}

#[test]
fn the_tools_are_the_specification_s_and_none_signs() {
    let dir = system("tools");
    let server = Server::on(Box::new(open(&dir)));
    let tools = call(&server, "tools", json!({})).unwrap();
    let names: Vec<&str> = tools
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "method_status",
            "stage_guide",
            "list_files",
            "read_file",
            "search_text",
            "check_citation",
            "record",
            "withdraw_entry",
            "list_entries",
            "sizes",
            "complete_stage",
            "write_artefacts"
        ]
    );
    let spec = include_str!("../../../../docs/method-server.md");
    for name in names {
        assert!(
            spec.contains(&format!("`{name}`")),
            "{name} is not in the specification"
        );
        assert!(!name.contains("sign"));
    }
    assert!(qs_method::INSTRUCTIONS.contains("do not run that command for them"));
}

#[test]
fn the_guide_gives_every_stage_with_its_kinds() {
    for stage in 1..=10u8 {
        let guide = qs_method::stage_guide(&object(json!({ "stage": stage }))).unwrap();
        assert_eq!(
            guide["records"].as_array().unwrap().len(),
            qs_method::kinds_of(stage).count()
        );
        assert_eq!(guide["instead_of_a_decision"]["kind"], "question");
    }
    let six = qs_method::stage_guide(&object(json!({ "stage": 6 }))).unwrap();
    assert!(six["impact_classes"]["I13"]
        .as_str()
        .unwrap()
        .starts_with("Framing"));
    let five = qs_method::stage_guide(&object(json!({ "stage": 5 }))).unwrap();
    assert!(five["records"][0]["whose"]
        .as_str()
        .unwrap()
        .starts_with("a person's decision"));
    assert!(qs_method::stage_guide(&object(json!({ "stage": 11 }))).is_err());
    assert_eq!(
        qs_method::stage_guide(&object(json!({}))).unwrap()["stages"]
            .as_array()
            .unwrap()
            .len(),
        10
    );
}

#[test]
fn an_entry_s_own_fields_go_under_fields() {
    let dir = system("fields");
    let server = Server::on(Box::new(open(&dir)));
    let refusal = call(
        &server,
        "record",
        json!({ "kind": "component", "name": "app", "boundary": "inside" }),
    )
    .unwrap_err();
    assert!(
        refusal.contains("The fields of the kind go under fields"),
        "{refusal}"
    );
    let refusal = call(&server, "record", json!({ "kind": "threat_assumption", "fields": { "assumption": "x", "decided_by": "Amina Yusuf" } })).unwrap_err();
    assert_eq!(refusal, "decided_by is given beside fields, not under it");
    call(&server, "read_file", json!({ "file": "app/tokens.py" })).unwrap();
    let done = call(&server, "record", json!({
        "kind": "use",
        "fields": { "id": "token-signing", "algorithm": "ECDSA", "role": "signature", "side": "produces", "negotiated": "no", "component": "PyJWT", "protects": "session tokens", "protected_for": "unknown", "provisional_class": "C" },
        "cite": [cite("app/tokens.py", 6, "jwt.encode(")],
    })).unwrap();
    assert_eq!(done["recorded"], "token-signing");
    let listed = call(&server, "list_entries", json!({ "stage": 2 })).unwrap();
    assert_eq!(listed["entries"][0]["lines"], json!(["app/tokens.py:6"]));
    // Each accepted call is kept: a new process goes on from it.
    assert_eq!(open(&dir).state.uses().count(), 1);
}

#[test]
fn a_signature_given_while_the_server_runs_is_not_written_over() {
    let dir = system("two-processes");
    let mut first = open(&dir);
    scope(&mut first);
    first.save().unwrap();
    let server = Server::on(Box::new(first));

    let mut person = open(&dir);
    sign(
        &mut person,
        &Signing {
            stage: 1,
            use_id: None,
            rollout_step: None,
            role: "system_owner",
            name: OWNER,
            on: "2026-12-16",
        },
    )
    .unwrap();
    person.save().unwrap();

    let said = call(&server, "method_status", json!({})).unwrap();
    assert_eq!(said["system"]["1"]["state"], "signed");
    call(&server, "record", json!({ "kind": "completeness_estimate", "fields": { "estimate": "partial", "basis": "one pass" } })).unwrap();
    assert_eq!(open(&dir).state.signed.len(), 1);
}
