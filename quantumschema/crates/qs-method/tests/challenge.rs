//! What a challenge does to the finding it challenges.

mod common;
use common::*;
use qs_method::{document, finding_status, is_violation, owes, withdraw, Work};
use serde_json::json;

/// The sample system with its one finding, on an assumed target.
fn found(name: &str) -> (TestDir, Work, String, String) {
    let dir = system(name);
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let (step, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let finding = add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" }),
    );
    (dir, work, id, finding)
}

fn owed(work: &Work, id: &str) -> String {
    owes(work, 6, Some(id), None)
        .into_iter()
        .map(|owed| owed.what + "\n")
        .collect()
}

#[test]
fn a_changed_finding_gives_way_to_the_one_recorded_in_its_place() {
    let (_dir, mut work, id, old) = found("changed");
    let challenge = json!({ "kind": "challenge", "use": id, "finding": old, "attempt": "Looked for a wider column", "outcome": "changed" });
    assert!(record(&mut work, challenge.clone())
        .unwrap_err()
        .contains("Record the corrected finding first"));
    let mut itself = challenge.clone();
    itself["corrected_by"] = json!(old);
    assert!(record(&mut work, itself)
        .unwrap_err()
        .contains("must name a finding that holds in place of"));

    let new = add(
        &mut work,
        json!({ "kind": "impact", "use": id, "class": "I1", "result": "finding", "party": "own_system", "reason": "The column is 512 wide and a trigger cuts it to 256" }),
    );
    let mut corrected = challenge.clone();
    corrected["corrected_by"] = json!(new);
    add(&mut work, corrected);

    let entry = work.state.entry(&old).unwrap();
    assert!(entry.live(), "the finding is kept");
    assert_eq!(
        finding_status(&work, entry),
        "Overtaken by a corrected finding"
    );
    assert!(!is_violation(&work, entry));
    assert!(is_violation(&work, work.state.entry(&new).unwrap()));
    assert!(!owed(&work, &id).contains(&old), "{}", owed(&work, &id));
    let report = document(&work, 6);
    assert!(
        report.contains(&format!(
            "- a challenge changed it: {new} holds in its place"
        )),
        "{report}"
    );

    // The two cannot each stand in for the other.
    let back = json!({ "kind": "challenge", "use": id, "finding": new, "attempt": "x", "outcome": "changed", "corrected_by": old });
    assert!(record(&mut work, back)
        .unwrap_err()
        .contains("must name a finding that holds in place of"));

    // Without the corrected finding the first is owed an answer again.
    withdraw(
        &mut work,
        &object(json!({ "id": new, "reason": "there is no trigger" })),
    )
    .unwrap();
    assert!(
        owed(&work, &id).contains("no corrected finding holds in its place"),
        "{}",
        owed(&work, &id)
    );
}

#[test]
fn a_finding_that_does_not_survive_is_withdrawn_by_the_server() {
    let (_dir, mut work, id, finding) = found("withdrawn");
    let answer = record(&mut work, json!({ "kind": "challenge", "use": id, "finding": finding, "attempt": "The column is dropped by the next migration", "outcome": "withdrawn" })).unwrap();
    assert_eq!(answer["withdrew"], json!(finding));
    let gone = work.state.entry(&finding).unwrap();
    assert!(!gone.live());
    assert!(gone
        .gone
        .as_ref()
        .unwrap()
        .contains("did not survive challenge"));
    // Its limit has been compared with nothing now.
    assert!(owed(&work, &id).contains("limits the new size has not been compared with"));
}

#[test]
fn a_finding_that_stands_is_left_as_it_was() {
    let (_dir, mut work, id, finding) = found("stands");
    let mut challenge = json!({ "kind": "challenge", "use": id, "finding": finding, "attempt": "Looked for a wider column", "outcome": "stands" });
    let answer = record(&mut work, challenge.clone()).unwrap();
    assert!(answer["withdrew"].is_null());
    assert_eq!(
        finding_status(&work, work.state.entry(&finding).unwrap()),
        "Conditional"
    );
    challenge["corrected_by"] = json!(finding);
    assert!(record(&mut work, challenge)
        .unwrap_err()
        .contains("goes with the outcome changed"));
}

#[test]
fn work_saved_before_this_rule_is_told_what_is_missing() {
    let (_dir, mut work, id, finding) = found("older");
    let challenge = add(
        &mut work,
        json!({ "kind": "challenge", "use": id, "finding": finding, "attempt": "Looked for a wider column", "outcome": "stands" }),
    );
    for entry in &mut work.state.entries {
        if entry.id == challenge {
            entry.fields.insert("outcome".to_string(), json!("changed"));
        }
    }
    assert!(owed(&work, &id).contains(&format!("with replaces: {challenge} and corrected_by")));
}
