//! Sign-off is a person's, and only of what is complete.

mod common;
use common::*;
use qs_method::{level, sign, state_of, Signing, State, Work};
use serde_json::json;

fn signing<'a>(stage: u8, use_id: Option<&'a str>, role: &'a str, name: &'a str) -> Signing<'a> {
    Signing {
        stage,
        use_id,
        rollout_step: None,
        role,
        name,
        on: "2026-12-16",
    }
}

/// Stages 1 to 6 complete for one use, on a person's decisions.
fn assessed(name: &str) -> (TestDir, Work, String) {
    let dir = system(name);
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
    let (step, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "priority", "use": id, "x_level": "low", "y_level": "medium", "x_basis": "Sessions last 30 days", "y_basis": "One service, one library", "exposure": "Public endpoint", "class": "C", "decided_by": OWNER }),
    );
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
    add(
        &mut work,
        json!({ "kind": "challenge", "use": id, "finding": found, "attempt": "Looked for a path that stores the token elsewhere", "outcome": "stands" }),
    );
    for class in qs_method::IMPACT_CLASSES.iter().skip(1) {
        add(
            &mut work,
            json!({ "kind": "impact", "use": id, "class": class, "result": "deferred", "reason": "Left to the plan", "deferred_to": 7 }),
        );
    }
    finish(&mut work, 6, &id).unwrap();
    (dir, work, id)
}

#[test]
fn only_a_complete_stage_is_signed_and_only_by_its_role() {
    let dir = system("incomplete");
    let mut work = open(&dir);
    let refusal = sign(&mut work, &signing(1, None, "system_owner", OWNER)).unwrap_err();
    assert!(
        refusal.starts_with(
            "stage 1 is not complete and cannot be signed. It still owes: the system's name"
        ),
        "{refusal}"
    );
    scope(&mut work);
    let refusal = sign(&mut work, &signing(1, None, "assessor", OWNER)).unwrap_err();
    assert_eq!(refusal, "stage 1 (Scope) is signed by: System owner. The Assessor does not sign it (method, section 3)");
    assert!(sign(&mut work, &signing(1, None, "owner", OWNER))
        .unwrap_err()
        .starts_with("the roles are: system_owner, assessor, implementer, reviewer"));
    assert!(sign(&mut work, &signing(1, None, "system_owner", "Claude"))
        .unwrap_err()
        .contains("must be a person"));
    let said = sign(&mut work, &signing(1, None, "system_owner", OWNER)).unwrap();
    assert_eq!(
        said,
        "Stage 1 (Scope) signed by Amina Yusuf as System owner on 2026-12-16. The stage is signed."
    );
    assert_eq!(state_of(&work, 1, None, None), State::Signed);
    assert!(sign(&mut work, &signing(1, None, "system_owner", OWNER))
        .unwrap_err()
        .contains("already signed"));

    // An entry recorded in the stage afterwards lapses the signature.
    let answer = record(&mut work, json!({ "kind": "component", "name": "the database", "boundary": "outside", "reason": "Run by another team" })).unwrap();
    assert_eq!(
        answer["reopened"][0],
        "the sign-off of stage 1 by Amina Yusuf has lapsed: it was given before this entry"
    );
    assert_eq!(state_of(&work, 1, None, None), State::Complete);
    sign(&mut work, &signing(1, None, "system_owner", OWNER)).unwrap();
    assert_eq!(work.state.signed.len(), 1);
}

#[test]
fn the_reviewer_is_not_the_assessor_and_a_level_needs_every_signature() {
    let (_dir, mut work, id) = assessed("level");
    assert_eq!(level(&work).0, None);
    assert!(sign(&mut work, &signing(3, None, "assessor", "Bello Musa"))
        .unwrap_err()
        .contains("signed use by use"));
    sign(&mut work, &signing(1, None, "system_owner", OWNER)).unwrap();
    sign(&mut work, &signing(2, None, "assessor", "Bello Musa")).unwrap();
    for stage in [2, 3] {
        sign(
            &mut work,
            &signing(stage, Some(&id), "assessor", "Bello Musa"),
        )
        .unwrap();
    }
    for stage in [4, 5] {
        sign(&mut work, &signing(stage, Some(&id), "system_owner", OWNER)).unwrap();
    }
    let refusal = sign(&mut work, &signing(6, Some(&id), "reviewer", "bello musa")).unwrap_err();
    assert!(
        refusal.contains("the Reviewer must not review their own work"),
        "{refusal}"
    );
    assert_eq!(level(&work).0, None);
    sign(
        &mut work,
        &signing(6, Some(&id), "reviewer", "Chidi Okafor"),
    )
    .unwrap();
    assert_eq!(
        level(&work),
        (
            Some("PQ-Trace-Assessed"),
            "PQ-Trace-Assessed, from static sources only".to_string()
        )
    );

    // The plan takes two signatures.
    let found = work
        .state
        .of("size_finding", Some(&id))
        .next()
        .unwrap()
        .id
        .clone();
    add(
        &mut work,
        json!({
            "kind": "plan_step", "use": id, "rollout_step": "R1", "change": "Widen sessions.token to TEXT", "prerequisites": "none",
            "test_evidence": "A 3,400-character token is stored and read back", "rollback_trigger": "Any failed insert", "rollback_procedure": "Revert the migration",
            "covers": found,
        }),
    );
    add(
        &mut work,
        json!({ "kind": "disorderly_transition", "plan": "Shorten sessions to one hour and rotate the signing key daily until the migration lands" }),
    );
    let said = sign(&mut work, &signing(7, Some(&id), "system_owner", OWNER)).unwrap();
    assert!(
        said.ends_with("It still needs the other signature."),
        "{said}"
    );
    assert_eq!(state_of(&work, 7, Some(&id), None), State::Complete);
    sign(
        &mut work,
        &signing(7, Some(&id), "reviewer", "Chidi Okafor"),
    )
    .unwrap();
    assert_eq!(state_of(&work, 7, Some(&id), None), State::Signed);
    for role in ["system_owner", "reviewer"] {
        let name = if role == "reviewer" {
            "Chidi Okafor"
        } else {
            OWNER
        };
        sign(&mut work, &signing(7, None, role, name)).unwrap();
    }
    assert_eq!(level(&work).0, Some("PQ-Trace-Planned"));
}

#[test]
fn a_step_is_executed_on_signed_stages_and_validated_check_by_check() {
    let (_dir, mut work, id) = assessed("execute");
    let found = work
        .state
        .of("size_finding", Some(&id))
        .next()
        .unwrap()
        .id
        .clone();
    let plan = add(
        &mut work,
        json!({
            "kind": "plan_step", "use": id, "rollout_step": "R1", "change": "Widen sessions.token to TEXT", "prerequisites": "none",
            "test_evidence": "A 3,400-character token is stored and read back", "rollback_trigger": "Any failed insert", "rollback_procedure": "Revert the migration",
            "covers": found,
        }),
    );
    let deployed = json!({ "kind": "deployment", "use": id, "rollout_step": "R1", "plan_step": plan, "deployed": "migration 0007, production", "on": "2027-01-20", "outcome": "deployed", "reported_by": "Dayo Ade" });
    assert!(record(&mut work, deployed.clone())
        .unwrap_err()
        .contains("stage 6 is not signed for this use"));
    sign(
        &mut work,
        &signing(6, Some(&id), "reviewer", "Chidi Okafor"),
    )
    .unwrap();
    let mut wrong_step = deployed.clone();
    wrong_step["rollout_step"] = json!("R2");
    assert!(record(&mut work, wrong_step)
        .unwrap_err()
        .contains("is for R1, not R2"));
    let check = json!({ "kind": "check", "use": id, "rollout_step": "R1", "check": "boundary", "result": "pass", "evidence": "Tokens of 511, 512, 513 and 3,400 characters stored and read back", "reported_by": "Dayo Ade" });
    assert!(record(&mut work, check.clone())
        .unwrap_err()
        .contains("R1 is not recorded as deployed"));
    add(&mut work, deployed);
    add(&mut work, check);
    let step = Signing {
        stage: 9,
        use_id: Some(&id),
        rollout_step: Some("R1"),
        role: "reviewer",
        name: "Chidi Okafor",
        on: "2027-01-21",
    };
    assert!(sign(&mut work, &step)
        .unwrap_err()
        .contains("the check re_analysis for R1"));
    for name in qs_method::CHECKS {
        if *name == "boundary" {
            continue;
        }
        let result = if *name == "real_path" {
            "undecided"
        } else {
            "not_applicable"
        };
        add(
            &mut work,
            json!({ "kind": "check", "use": id, "rollout_step": "R1", "check": name, "result": result, "evidence": "A column width; nothing on the wire changed", "reported_by": "Dayo Ade" }),
        );
    }
    let refusal = sign(&mut work, &step).unwrap_err();
    assert!(refusal.contains("the check real_path for R1 ended undecided: it blocks the step unless the system owner accepts it"), "{refusal}");
    add(
        &mut work,
        json!({ "kind": "check_accepted", "use": id, "rollout_step": "R1", "check": "real_path", "reason": "No network path is involved in a column change", "decided_by": OWNER }),
    );
    sign(&mut work, &step).unwrap();
    assert_eq!(state_of(&work, 9, Some(&id), Some("R1")), State::Signed);
}
