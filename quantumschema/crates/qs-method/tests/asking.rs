//! A person is asked a few things at a time, in the order they matter.

mod common;
use common::*;
use qs_method::{ask_the_user, open_questions, Work};
use serde_json::{json, Value};

fn ask(work: &mut Work, about: &str, use_id: Option<&str>, question: &str) -> String {
    let mut entry = json!({ "kind": "question", "about": about, "question": question, "found": "Nothing states it." });
    if let Some(id) = use_id {
        entry["use"] = json!(id);
    }
    add(work, entry)
}

fn now(work: &Work) -> Vec<Value> {
    ask_the_user(work)["ask_now"].as_array().unwrap().clone()
}

#[test]
fn the_questions_that_hold_up_the_earliest_stage_come_first() {
    let dir = system("asking-order");
    let mut work = open(&dir);
    inventory(&mut work);
    let id = signing_use(&mut work);
    ask(&mut work, "disposition", Some(&id), "Migrate?");
    ask(&mut work, "threat_assumption", None, "Which advances?");
    ask(&mut work, "deadline", None, "Any deadline?");
    let first = now(&work);
    assert_eq!(first.len(), 3);
    assert_eq!(first[0]["question"], "Which advances?");
    assert_eq!(first[1]["question"], "Any deadline?");
    // Owed in stage 1 and no question recorded for it: it is given as owed.
    assert!(first[2]["needed"]
        .as_str()
        .unwrap()
        .contains("the programme input"));
    // What a recorded question asks for is not listed a second time.
    let all = ask_the_user(&work);
    assert!(all["still_to_come"].as_u64().unwrap() > 0);
    assert!(!now(&work).iter().any(|item| item["needed"]
        .as_str()
        .is_some_and(|what| what.contains("kind deadline"))));
}

#[test]
fn a_question_with_no_answer_yet_waits_behind_the_others() {
    let dir = system("asking-again");
    let mut work = open(&dir);
    let threat = ask(&mut work, "threat_assumption", None, "Which advances?");
    assert_eq!(now(&work)[0]["question_id"], json!(threat));
    let again = add(
        &mut work,
        json!({ "kind": "question", "replaces": threat, "about": "threat_assumption", "question": "Which advances?", "found": "Nothing states it.", "asked": "yes" }),
    );
    assert!(now(&work)
        .iter()
        .all(|item| item["question_id"] != json!(again)));
    assert_eq!(open_questions(&work).len(), 1, "it is still open");
}

#[test]
fn the_reduced_path_answers_the_question_about_the_horizon() {
    let dir = system("asking-horizon");
    let mut work = open(&dir);
    ask(&mut work, "planning_horizon", None, "Which year?");
    assert_eq!(open_questions(&work).len(), 1);
    add(
        &mut work,
        json!({ "kind": "reduced_path", "reason": "No defensible year", "decided_by": OWNER }),
    );
    assert!(open_questions(&work).is_empty());
}

#[test]
fn one_question_for_every_use_closes_when_each_has_its_answer() {
    let dir = system("asking-uses");
    let mut work = open(&dir);
    scope(&mut work);
    inventory(&mut work);
    let id = signing_use(&mut work);
    ask(&mut work, "disposition", None, "What happens to each?");
    assert_eq!(open_questions(&work).len(), 1);
    add(
        &mut work,
        json!({
            "kind": "disposition", "use": id, "disposition": "migrate", "target": "ML-DSA-44", "standard": "FIPS 204", "hybrid": "no",
            "hybrid_reason": "Tokens are short-lived", "assurance_route": "none required", "peer_support": "own service only", "fallback": "ML-DSA-65",
            "decided_by": OWNER,
        }),
    );
    assert!(open_questions(&work).is_empty());
}
