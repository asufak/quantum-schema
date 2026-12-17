//! Sizes and sums are the server's.

mod common;
use common::*;
use qs_method::{owes, sizes};
use serde_json::json;

#[test]
fn the_tables_are_listed_and_one_size_is_worked_out() {
    let said = sizes(&object(json!({}))).unwrap();
    assert!(said["targets"]
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row["target"] == "ML-DSA-44" && row["signature"] == 2420));
    assert!(!said["default_limits"].as_array().unwrap().is_empty());

    let said = sizes(&object(json!({ "target": "ml-dsa-44", "object": "signature", "encoding": "base64url", "around": 120, "limit": 512 }))).unwrap();
    assert_eq!(said["size"], 3347);
    assert_eq!(said["unit"], "characters");
    assert_eq!(said["arithmetic"], "ML-DSA-44 signature 2,420 bytes → base64url 3,227 characters + 120 around it = 3,347 characters");
    assert_eq!(said["margin"], -2835);
    assert_eq!(said["fits"], false);

    assert!(sizes(&object(
        json!({ "target": "ML-DSA-44", "object": "ciphertext" })
    ))
    .unwrap_err()
    .contains("has no ciphertext: it is a signature scheme"));
    assert!(sizes(&object(
        json!({ "target": "ML-DSA-44", "object": "public_key", "encoding": "pem" })
    ))
    .unwrap_err()
    .contains("depends on headers or structure"));
    assert!(sizes(&object(
        json!({ "target": "Dilithium-9" , "object": "signature" })
    ))
    .unwrap_err()
    .contains("hold no sizes for Dilithium-9"));
}

fn traced(name: &str) -> (TestDir, qs_method::Work, String, String, String) {
    let dir = system(name);
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let (step, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    (dir, work, id, step, limit)
}

#[test]
fn a_size_finding_is_computed_from_a_step_and_a_constraint() {
    let (_dir, mut work, id, step, limit) = traced("finding");
    let finding = json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" });
    assert!(record(&mut work, finding.clone())
        .unwrap_err()
        .contains("has no target to compute against"));
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let mut with_a_size = finding.clone();
    with_a_size["size_after"] = json!(100);
    assert!(record(&mut work, with_a_size)
        .unwrap_err()
        .contains("size_finding has no field size_after"));

    let answer = record(&mut work, finding.clone()).unwrap();
    let computed = &answer["computed"];
    assert_eq!(
        computed["size_before"], 206,
        "64 bytes as base64url is 86 characters, and 120 around it"
    );
    assert_eq!(computed["size_after"], 3347);
    assert_eq!(computed["margin"], -2835);
    assert_eq!(computed["result"], "violated");
    assert_eq!(computed["arithmetic"], "ML-DSA-44 signature 2,420 bytes → base64url 3,227 characters + 120 around it = 3,347 characters; limit at most 512 characters; margin −2,835");
    assert_eq!(computed["status"], "Conditional");
    assert_eq!(
        computed["assumptions"][0],
        "The target ML-DSA-44 is the assistant's working assumption, not a person's disposition"
    );
    assert_eq!(
        computed["lines_to_read"],
        json!(["db/schema.sql:3", "app/tokens.py:6"])
    );
    assert!(record(&mut work, finding)
        .unwrap_err()
        .contains("already recorded"));
}

#[test]
fn on_a_person_s_disposition_a_finding_awaits_only_a_reader() {
    let (_dir, mut work, id, step, limit) = traced("decided");
    add(
        &mut work,
        json!({
            "kind": "disposition", "use": id, "disposition": "migrate", "target": "ML-DSA-44", "standard": "FIPS 204", "hybrid": "no",
            "hybrid_reason": "Tokens are short-lived", "assurance_route": "none required", "peer_support": "own service only", "fallback": "ML-DSA-65",
            "decided_by": OWNER,
        }),
    );
    let found = add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" }),
    );
    let entry = work.state.entry(&found).unwrap();
    assert_eq!(qs_method::finding_status(&work, entry), "Provisional");
    assert!(qs_method::is_violation(&work, entry));
    assert!(owes(&work, 6, Some(&id), None).iter().any(|owed| owed
        .what
        .contains(&format!("{found} (Provisional) has no recorded challenge"))));

    // A change of target leaves the finding computed for the old one.
    let decided = work
        .state
        .of("disposition", Some(&id))
        .next()
        .unwrap()
        .id
        .clone();
    add(
        &mut work,
        json!({
            "kind": "disposition", "use": id, "replaces": decided, "disposition": "migrate", "target": "ML-DSA-65", "standard": "FIPS 204", "hybrid": "no",
            "hybrid_reason": "Tokens are short-lived", "assurance_route": "none required", "peer_support": "own service only", "fallback": "ML-DSA-87",
            "decided_by": OWNER,
        }),
    );
    assert!(owes(&work, 6, Some(&id), None).iter().any(|owed| owed
        .what
        .contains("was computed for ML-DSA-44; the target is now ML-DSA-65")));
}

#[test]
fn what_cannot_be_computed_is_unresolved_and_a_default_is_conditional() {
    let (_dir, mut work, id, _step, _limit) = traced("unresolved");
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let pem = add(
        &mut work,
        json!({
            "kind": "step", "use": id, "object": "public_key", "step": "transport", "happens": "(for the test) the key is sent as PEM",
            "encoding": "pem", "cite": cite("app/tokens.py", 9, "jwt.decode("),
        }),
    );
    let limit = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": pem, "default_row": "http/header" }),
    );
    // A step recorded after the trace was finished opens it again.
    assert!(record(&mut work, json!({ "kind": "size_finding", "use": id, "step": pem, "constraint": limit, "class": "I4", "party": "own_system" })).unwrap_err().contains("stage 3 (Trace) is not finished"));
    finish(&mut work, 3, &id).unwrap();
    let answer = record(&mut work, json!({ "kind": "size_finding", "use": id, "step": pem, "constraint": limit, "class": "I4", "party": "own_system" })).unwrap();
    assert_eq!(answer["computed"]["status"], "Unresolved");
    assert_eq!(answer["computed"]["result"], "not_computed");
    assert!(answer["computed"]["missing"]
        .as_str()
        .unwrap()
        .contains("depends on headers or structure"));

    let raw = add(
        &mut work,
        json!({
            "kind": "step", "use": id, "object": "signature", "step": "embedding", "happens": "(for the test) the signature is put in a cookie",
            "encoding": "base64", "cite": cite("app/tokens.py", 6, "jwt.encode("),
        }),
    );
    let cookie = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": raw, "default_row": "http/cookie" }),
    );
    finish(&mut work, 3, &id).unwrap();
    let answer = record(&mut work, json!({ "kind": "size_finding", "use": id, "step": raw, "constraint": cookie, "class": "I4", "party": "third_party_network" })).unwrap();
    let computed = &answer["computed"];
    assert_eq!(computed["size_after"], 3228);
    assert_eq!(computed["margin"], 868);
    assert_eq!(computed["status"], "No impact found (conditional)");
    assert!(computed["assumptions"].as_array().unwrap().iter().any(|a| a
        .as_str()
        .unwrap()
        .starts_with(
            "The limit is the default http/cookie (HTTP cookie), not one the system states"
        )));
}

#[test]
fn a_private_key_is_also_worked_out_as_its_seed() {
    let said = sizes(&object(json!({ "target": "ML-DSA-44", "object": "private_key", "encoding": "base64", "around": 52, "limit": 1023 }))).unwrap();
    assert_eq!(said["size"], 3468);
    assert_eq!(said["fits"], false);
    assert_eq!(said["as_seed"]["arithmetic"], "ML-DSA-44 private key as a seed, 32 bytes → base64 44 characters + 52 around it = 96 characters");
    assert_eq!(said["as_seed"]["margin"], 927);
    assert_eq!(said["as_seed"]["fits"], true);
    for (target, what) in [("ML-DSA-44", "signature"), ("SLH-DSA-128s", "private_key")] {
        let said = sizes(&object(json!({ "target": target, "object": what }))).unwrap();
        assert!(said["as_seed"].is_null(), "{target} {what}: {said}");
    }
}

#[test]
fn a_finding_on_a_private_key_keeps_its_result_and_shows_the_seed_beside_it() {
    let (_dir, mut work, id, _step, _limit) = traced("seed");
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let step = add(
        &mut work,
        json!({
            "kind": "step", "use": id, "object": "private_key", "step": "persistence", "happens": "(for the test) the key is stored in the column",
            "encoding": "hex", "cite": cite("db/schema.sql", 3, "token VARCHAR(512)"),
        }),
    );
    let limit = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "operator": "at_most", "value": 512, "unit": "characters", "cite": cite("db/schema.sql", 3, "VARCHAR(512)") }),
    );
    finish(&mut work, 3, &id).unwrap();
    let answer = record(&mut work, json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" })).unwrap();
    assert_eq!(answer["computed"]["result"], "violated");
    assert_eq!(answer["computed"]["as_seed"]["fits"], true);
    let report = qs_method::document(&work, 6);
    assert!(report.contains("- if the key is kept as its seed instead: ML-DSA-44 private key as a seed, 32 bytes → hex 64 characters; it satisfies the limit"), "{report}");
}
