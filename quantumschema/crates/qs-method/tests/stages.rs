//! Where an assessment stands, and what a stage lets through.

mod common;
use common::*;
use qs_method::{complete_stage, owes, state_of, status, From, State};
use serde_json::json;

#[test]
fn a_new_assessment_starts_at_scope_and_says_what_is_a_person_s() {
    let dir = system("fresh");
    let work = open(&dir);
    let said = status(&work);
    assert!(
        said["next"]
            .as_str()
            .unwrap()
            .starts_with("Stage 1 (Scope): the system's name and repositories"),
        "{}",
        said["next"]
    );
    assert_eq!(said["system"]["1"]["state"], "open");
    assert!(said["result"].as_str().unwrap().starts_with(
        "Draft, from static sources only: carried out by an AI assistant, nothing signed"
    ));
    let owed = owes(&work, 1, None, None);
    assert_eq!(
        owed.iter()
            .filter(|owed| owed.from == From::Assistant)
            .count(),
        3
    );
    assert_eq!(
        owed.iter().filter(|owed| owed.from == From::Person).count(),
        8
    );
    let asked = said["ask_the_user"]["decisions_and_reports_owed"]
        .as_array()
        .unwrap();
    assert!(asked
        .iter()
        .any(|what| what.as_str().unwrap().contains("the planning horizon Z")));
}

#[test]
fn scope_waits_for_a_person_and_is_complete_but_never_signed_by_a_tool() {
    let dir = system("scope");
    let mut work = open(&dir);
    add(
        &mut work,
        json!({ "kind": "system", "name": "tokens", "repositories": "one" }),
    );
    add(
        &mut work,
        json!({ "kind": "component", "name": "app", "boundary": "inside" }),
    );
    add(
        &mut work,
        json!({ "kind": "external_party", "none_because": "It is a library" }),
    );
    assert_eq!(state_of(&work, 1, None, None), State::Awaiting);
    let answer = complete_stage(&mut work, &object(json!({ "stage": 1 }))).unwrap();
    assert_eq!(answer["state"], "awaiting_a_person");
    assert_eq!(answer["awaiting_a_person"].as_array().unwrap().len(), 8);

    let mut work = open(&dir);
    scope(&mut work);
    assert_eq!(state_of(&work, 1, None, None), State::Complete);
    let answer = complete_stage(&mut work, &object(json!({ "stage": 1 }))).unwrap();
    assert_eq!(answer["state"], "complete_unsigned");
    assert_eq!(answer["signed_by"], json!(["System owner"]));
    assert!(work.state.signed.is_empty());
}

#[test]
fn the_inventory_owes_every_source_and_every_file_of_a_small_system() {
    let dir = system("inventory");
    let mut work = open(&dir);
    let owed = owes(&work, 2, None, None);
    assert!(
        owed[0]
            .what
            .starts_with("14 asset sources are not yet marked"),
        "{}",
        owed[0].what
    );
    assert!(
        owed[1]
            .what
            .contains("3 are neither: app/tokens.py, db/schema.sql, requirements.txt"),
        "{}",
        owed[1].what
    );
    qs_method::reading::read_file(&mut work, &object(json!({ "file": "app/tokens.py" }))).unwrap();
    add(
        &mut work,
        json!({ "kind": "not_read", "under": "db/", "reason": "Schema files were left for a second pass" }),
    );
    let owed = owes(&work, 2, None, None);
    assert!(
        owed[1].what.contains("1 are neither: requirements.txt"),
        "{}",
        owed[1].what
    );
    inventory(&mut work);
    assert_eq!(state_of(&work, 2, None, None), State::Complete);

    // A use whose lifetime nobody has stated waits for a person.
    let id = signing_use(&mut work);
    assert_eq!(state_of(&work, 2, Some(&id), None), State::Awaiting);
}

#[test]
fn impact_waits_for_the_trace_and_the_trace_is_finished_when_the_assistant_says_so() {
    let dir = system("trace");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let impact = json!({ "kind": "impact", "use": id, "class": "I7", "result": "deferred", "reason": "Needs measurement on the real target", "deferred_to": 9 });
    let refusal = record(&mut work, impact.clone()).unwrap_err();
    assert!(
        refusal.contains("has no disposition to analyse under"),
        "{refusal}"
    );
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let refusal = record(&mut work, impact.clone()).unwrap_err();
    assert!(
        refusal.contains("stage 3 (Trace) is not finished for token-signing"),
        "{refusal}"
    );

    let refusal = finish(&mut work, 3, &id).unwrap_err();
    assert!(refusal.contains("a flow map"), "{refusal}");
    assert!(refusal.contains("side paths not yet marked"), "{refusal}");
    trace(&mut work, &id);
    assert_eq!(
        state_of(&work, 3, Some(&id), None),
        State::Open,
        "not finished until it is said to be"
    );
    let answer = finish(&mut work, 3, &id).unwrap();
    assert_eq!(answer["state"], "complete_unsigned");
    assert_eq!(answer["signed_by"], json!(["Assessor"]));
    add(&mut work, impact);

    // A step found later opens the trace again.
    let answer = record(&mut work, json!({
        "kind": "step", "use": id, "object": "signature", "step": "verification", "happens": "the token's signature is verified",
        "encoding": "base64url", "cite": cite("app/tokens.py", 9, "jwt.decode(token, key, algorithms=[ALGORITHM])"),
    }))
    .unwrap();
    assert_eq!(
        answer["reopened"][0],
        "stage 3 is open again for token-signing: complete_stage when it is finished"
    );
    assert_eq!(state_of(&work, 3, Some(&id), None), State::Open);
}

#[test]
fn every_impact_class_is_owed_and_a_finding_is_challenged() {
    let dir = system("impact");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let (traced, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": traced, "constraint": limit, "class": "I3", "party": "own_system" }),
    );
    for class in qs_method::IMPACT_CLASSES.iter().skip(1) {
        add(
            &mut work,
            json!({ "kind": "impact", "use": id, "class": class, "result": "not_applicable", "reason": "Nothing in the three files bears on it" }),
        );
    }
    let refusal = finish(&mut work, 6, &id).unwrap_err();
    assert!(
        refusal.contains("impact classes not yet checked"),
        "{refusal}"
    );
    assert!(refusal.ends_with(": I1"), "{refusal}");
    let finding = add(
        &mut work,
        json!({
            "kind": "impact", "use": id, "class": "I1", "result": "no_impact", "reason": "The column is declared wide enough",
            "cite": cite("db/schema.sql", 3, "VARCHAR(512)"),
        }),
    );
    // On an assumed target nothing is better than conditional.
    assert_eq!(
        qs_method::finding_status(&work, work.state.entry(&finding).unwrap()),
        "No impact found (conditional)"
    );
    let refusal = finish(&mut work, 6, &id).unwrap_err();
    assert!(
        refusal.contains(&format!(
            "{finding} (No impact found (conditional)) has no recorded challenge"
        )),
        "{refusal}"
    );
    add(
        &mut work,
        json!({ "kind": "challenge", "use": id, "finding": finding, "attempt": "Looked for a second column holding the token", "outcome": "stands" }),
    );
    assert_eq!(
        finish(&mut work, 6, &id).unwrap()["state"],
        "complete_unsigned"
    );
}

#[test]
fn planning_waits_for_the_person_s_stages_and_no_regret_work_does_not() {
    let dir = system("plan");
    let mut work = open(&dir);
    scope(&mut work);
    inventory(&mut work);
    let id = add(
        &mut work,
        json!({
            "kind": "use", "id": "token-signing", "algorithm": "ECDSA", "role": "signature", "side": "produces", "negotiated": "no", "component": "PyJWT",
            "protects": "session tokens", "protected_for": "30 days, the session lifetime given by the owner", "provisional_class": "C",
            "cite": cite("app/tokens.py", 6, "jwt.encode("),
        }),
    );
    let step = |rollout: &str| {
        json!({
            "kind": "plan_step", "use": id, "rollout_step": rollout, "change": "Log the algorithm and the token length", "prerequisites": "none",
            "test_evidence": "A log line per issued token", "rollback_trigger": "Error rate above 0.1% for five minutes", "rollback_procedure": "Revert the commit",
        })
    };
    // R0 may be planned once the scope is complete.
    add(&mut work, step("R0"));
    let refusal = record(&mut work, step("R1")).unwrap_err();
    assert!(
        refusal.contains("stage 3 (Trace) is not complete for token-signing"),
        "{refusal}"
    );
    let (traced, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": traced, "constraint": limit, "class": "I3", "party": "own_system" }),
    );
    for class in qs_method::IMPACT_CLASSES {
        add(
            &mut work,
            json!({ "kind": "impact", "use": id, "class": class, "result": "deferred", "reason": "Left to the plan", "deferred_to": 7 }),
        );
    }
    finish(&mut work, 6, &id).unwrap();
    add(&mut work, step("R1"));
    let refusal = record(&mut work, step("R3")).unwrap_err();
    assert!(
        refusal.contains("stage 4 (Prioritise) is not complete"),
        "{refusal}"
    );
    // Nothing is executed on an unsigned stage.
    let plan = work
        .state
        .of("plan_step", Some(&id))
        .next()
        .unwrap()
        .id
        .clone();
    let refusal = record(&mut work, json!({ "kind": "deployment", "use": id, "rollout_step": "R0", "plan_step": plan, "deployed": "logging, everywhere", "on": "2027-01-10", "outcome": "deployed", "reported_by": OWNER })).unwrap_err();
    assert!(refusal.contains("stage 1 is not signed"), "{refusal}");
    let said = status(&work);
    assert_eq!(said["uses"][0]["stages"]["4"]["state"], "awaiting_a_person");
    assert_eq!(
        said["uses"][0]["target"]["basis"],
        "your working assumption, not a decision"
    );
}

#[test]
fn a_symmetric_use_is_recorded_and_not_traced() {
    let dir = system("class-d");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = add(
        &mut work,
        json!({
            "kind": "use", "algorithm": "SHA-256", "role": "hashing", "side": "produces", "negotiated": "no", "component": "hashlib",
            "protects": "token digests", "protected_for": "unknown", "provisional_class": "D", "reported_by": OWNER,
        }),
    );
    assert!(matches!(
        state_of(&work, 3, Some(&id), None),
        State::NotApplicable(_)
    ));
    assert!(finish(&mut work, 3, &id)
        .unwrap_err()
        .contains("does not apply to this use: class D"));
    assert_eq!(qs_method::level(&work).0, None);
}

#[test]
fn complete_stage_asks_for_what_the_stage_is_completed_by() {
    let dir = system("arguments");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let call = |work: &mut qs_method::Work, arguments: serde_json::Value| {
        complete_stage(work, &object(arguments)).unwrap_err()
    };
    assert!(call(&mut work, json!({ "stage": 3 })).contains("completed use by use"));
    assert!(call(&mut work, json!({ "stage": 1, "use": id })).contains("belongs to the system"));
    assert!(call(&mut work, json!({ "stage": 8, "use": id })).contains("once per rollout step"));
    assert!(call(&mut work, json!({ "stage": 11 })).contains("from 1 to 10"));
    assert!(call(&mut work, json!({ "stage": 3, "use": "nothing" }))
        .contains("no use is called nothing"));
    assert!(call(
        &mut work,
        json!({ "stage": 9, "use": id, "rollout_step": "R1" })
    )
    .contains("R1 is not recorded as deployed"));
}

#[test]
fn a_step_without_a_limit_and_a_limit_without_a_sum_are_owed() {
    let dir = system("silence");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let (step, limit) = trace(&mut work, &id);
    let second = add(
        &mut work,
        json!({
            "kind": "step", "use": id, "object": "signature", "step": "verification", "happens": "the token's signature is verified",
            "encoding": "base64url", "cite": cite("app/tokens.py", 9, "jwt.decode(token, key"),
        }),
    );
    let refusal = finish(&mut work, 3, &id).unwrap_err();
    assert!(
        refusal.contains(&format!("where you looked): {second}")),
        "{refusal}"
    );
    let none = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": second, "none_found": "The call takes a token of any length in the files read" }),
    );
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    let refusal = finish(&mut work, 6, &id).unwrap_err();
    assert!(
        refusal.contains(&format!("with the limit's own step): {limit}")),
        "{refusal}"
    );
    let finding = |step: &str, limit: &str| json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" });
    assert!(record(&mut work, finding(&second, &limit))
        .unwrap_err()
        .contains(&format!(
            "{limit} is a limit at step {step}, not at {second}"
        )));
    assert!(record(&mut work, finding(&second, &none))
        .unwrap_err()
        .contains("says that no limit was found"));
    add(&mut work, finding(&step, &limit));
    assert!(!finish(&mut work, 6, &id)
        .unwrap_err()
        .contains("limits the new size"));
}

#[test]
fn the_upkeep_of_a_migrated_system_is_not_asked_for_at_the_start() {
    let dir = system("upkeep");
    let work = open(&dir);
    let said = status(&work).to_string();
    assert!(!said.contains("Stage 10: the schedules"), "{said}");
}
