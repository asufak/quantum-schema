//! Recording entries: what is accepted, what is refused and why.

mod common;
use common::*;
use qs_method::Work;
use serde_json::json;

#[test]
fn a_decision_is_refused_until_a_person_is_named() {
    let dir = system("decision");
    let mut work = open(&dir);
    let entry = json!({ "kind": "threat_assumption", "assumption": "A quantum computer able to break P-256, and classical advances against RSA" });
    let refusal = record(&mut work, entry.clone()).unwrap_err();
    assert!(refusal.contains("a person's decision"), "{refusal}");
    assert!(
        refusal.contains("kind: question, about: threat_assumption"),
        "{refusal}"
    );
    assert!(work.state.entries.is_empty());

    let mut by_ai = entry.clone();
    by_ai["decided_by"] = json!("Claude");
    assert!(record(&mut work, by_ai)
        .unwrap_err()
        .contains("must be a person"));
    let mut by_nobody = entry.clone();
    by_nobody["decided_by"] = json!("the user");
    assert!(record(&mut work, by_nobody)
        .unwrap_err()
        .contains("must name the person"));

    let mut decided = entry;
    decided["decided_by"] = json!("Amina Yusuf");
    let answer = record(&mut work, decided).unwrap();
    assert_eq!(
        answer["evidence"],
        "decision of Amina Yusuf, as told to the assistant"
    );
    assert_eq!(answer["stage"], 1);
}

#[test]
fn a_question_stands_in_for_a_decision_and_only_for_one() {
    let dir = system("question");
    let mut work = open(&dir);
    let answer = record(
        &mut work,
        json!({ "kind": "question", "about": "planning_horizon", "question": "Which year do you plan against?", "found": "Nothing in the repository states one." }),
    )
    .unwrap();
    assert_eq!(
        answer["stage"], 1,
        "a question belongs to the stage it asks about"
    );
    let refusal = record(
        &mut work,
        json!({ "kind": "question", "about": "step", "question": "Where does the key go?", "found": "?" }),
    )
    .unwrap_err();
    assert!(
        refusal.contains("is analysis, which is yours to do"),
        "{refusal}"
    );
    let refusal = record(&mut work, json!({ "kind": "asset_source", "source": "source_code", "examined": "yes", "note": "all three files", "decided_by": "Amina Yusuf" })).unwrap_err();
    assert!(refusal.contains("is not a decision"), "{refusal}");
}

#[test]
fn a_fact_about_the_system_cites_lines_that_were_served() {
    let dir = system("cite");
    let mut work = open(&dir);
    let entry = json!({
        "kind": "use", "algorithm": "ECDSA", "role": "signature", "side": "produces", "negotiated": "no",
        "component": "PyJWT", "protects": "session tokens", "protected_for": "unknown", "provisional_class": "C",
    });
    assert!(record(&mut work, entry.clone())
        .unwrap_err()
        .contains("cite the lines"));
    let mut cited = entry;
    cited["cite"] = cite(
        "app/tokens.py",
        6,
        "jwt.encode(claims, key, algorithm=ALGORITHM)",
    );
    let refusal = record(&mut work, cited.clone()).unwrap_err();
    assert!(
        refusal.contains("has not served app/tokens.py line 6"),
        "{refusal}"
    );
    read_all(&mut work);
    let mut wrong = cited.clone();
    wrong["cite"]["quote"] = json!("jwt.encode(claims, key, algorithm=\"RS256\")");
    assert!(record(&mut work, wrong)
        .unwrap_err()
        .contains("the quotation is not on"));
    let answer = record(&mut work, cited).unwrap();
    assert_eq!(answer["recorded"], "use-1");
    assert!(answer["evidence"]
        .as_str()
        .unwrap()
        .starts_with("text E1; meaning E3, located"));
    let entry = work.state.a_use("use-1").unwrap();
    assert_eq!(entry.cites[0].text_sha256.as_ref().unwrap().len(), 64);

    // A step always cites; a use may instead be reported by a person.
    let refusal = record(&mut work, json!({ "kind": "step", "use": "use-1", "object": "signature", "step": "creation", "happens": "the token is signed", "encoding": "base64url" })).unwrap_err();
    assert!(refusal.contains("step needs cite"), "{refusal}");
    let reported = add(
        &mut work,
        json!({
            "kind": "use", "id": "hsm-root-signing", "algorithm": "RSA", "parameters": "4096", "role": "signature", "side": "produces",
            "negotiated": "no", "component": "the hardware module", "protects": "the root certificate", "protected_for": "20 years, as stated by the owner",
            "provisional_class": "B", "reported_by": "Amina Yusuf",
        }),
    );
    assert_eq!(
        work.state.a_use(&reported).unwrap().evidence(),
        "E3, not located: as reported by Amina Yusuf to the assistant"
    );
}

#[test]
fn a_use_has_a_class_that_fits_its_role_and_a_name_of_its_own() {
    let dir = system("use");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    assert_eq!(id, "token-signing");
    let again = json!({
        "kind": "use", "id": "token-signing", "algorithm": "ECDSA", "role": "signature", "side": "consumes", "negotiated": "no",
        "component": "PyJWT", "protects": "session tokens", "protected_for": "unknown", "provisional_class": "C",
        "cite": cite("app/tokens.py", 9, "jwt.decode(token, key, algorithms=[ALGORITHM])"),
    });
    assert!(record(&mut work, again.clone())
        .unwrap_err()
        .contains("already called token-signing"));
    let mut class_a = again.clone();
    class_a["id"] = json!("token-verifying");
    class_a["provisional_class"] = json!("A");
    let refusal = record(&mut work, class_a).unwrap_err();
    assert!(
        refusal.contains("class A does not fit the role signature"),
        "{refusal}"
    );
    let mut bad_name = again;
    bad_name["id"] = json!("Token Verifying");
    assert!(record(&mut work, bad_name)
        .unwrap_err()
        .contains("use.id must be"));

    let refusal = record(&mut work, json!({ "kind": "side_path", "use": "tokens", "path": "logging", "status": "unknown", "note": "not looked at" })).unwrap_err();
    assert!(refusal.contains("the uses are: token-signing"), "{refusal}");
    let refusal = record(&mut work, json!({ "kind": "side_path", "path": "logging", "status": "unknown", "note": "not looked at" })).unwrap_err();
    assert!(refusal.contains("belongs to a use"), "{refusal}");
    let refusal = record(&mut work, json!({ "kind": "side_path", "use": "token-signing", "path": "logging", "status": "maybe", "note": "?" })).unwrap_err();
    assert!(
        refusal.contains("must be one of: followed, not_applicable, unknown"),
        "{refusal}"
    );
    let refusal = record(&mut work, json!({ "kind": "side_path", "use": "token-signing", "path": "logging", "status": "unknown", "note": "?", "severity": "high" })).unwrap_err();
    assert!(
        refusal.contains("side_path has no field severity; its fields are: path, status, note"),
        "{refusal}"
    );
}

#[test]
fn one_entry_per_key_and_a_change_replaces_it() {
    let dir = system("replace");
    let mut work = open(&dir);
    let first = add(
        &mut work,
        json!({ "kind": "asset_source", "source": "suppliers", "examined": "no", "note": "No supplier documents in the repository" }),
    );
    let second = json!({ "kind": "asset_source", "source": "suppliers", "examined": "yes", "note": "Read docs/suppliers.md" });
    let refusal = record(&mut work, second.clone()).unwrap_err();
    assert!(
        refusal.contains(&format!("already recorded as {first}")),
        "{refusal}"
    );
    let mut replacing = second;
    replacing["replaces"] = json!(first);
    let new = add(&mut work, replacing);
    assert_eq!(
        work.state.entry(&first).unwrap().gone.as_deref(),
        Some(format!("replaced by {new}").as_str())
    );
    assert_eq!(work.state.of("asset_source", None).count(), 1);
    // Another source is another key.
    add(
        &mut work,
        json!({ "kind": "asset_source", "source": "stored_data", "examined": "no", "note": "No database was available" }),
    );
}

#[test]
fn a_constraint_is_cited_or_is_a_named_default() {
    let dir = system("constraint");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let step = add(
        &mut work,
        json!({ "kind": "step", "use": id, "object": "signature", "step": "persistence", "happens": "stored", "encoding": "base64url", "cite": cite("db/schema.sql", 3, "token VARCHAR(512)") }),
    );
    let stated = json!({ "kind": "constraint", "use": id, "step": step, "operator": "at_most", "value": 512, "unit": "characters" });
    assert!(record(&mut work, stated.clone())
        .unwrap_err()
        .contains("needs cite"));
    let mut cited = stated;
    cited["cite"] = cite("db/schema.sql", 3, "token VARCHAR(512) NOT NULL");
    add(&mut work, cited);
    let row = &qs_data::default_limits().limits[0].id;
    add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "default_row": row }),
    );
    assert!(record(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "default_row": "no-such-row" })
    )
    .unwrap_err()
    .contains("no default limit has the id"));
    assert!(record(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "default_row": row, "value": 9 })
    )
    .unwrap_err()
    .contains("leave operator, value and unit out"));
    // That none was found is said, and said alone.
    let none = json!({ "kind": "constraint", "use": id, "step": step, "none_found": "Read every file; the column is the only limit" });
    let mut both = none.clone();
    both["value"] = json!(512);
    assert!(record(&mut work, both)
        .unwrap_err()
        .contains("none_found says there is no limit; leave value out"));
    add(&mut work, none);
    assert!(record(
        &mut work,
        json!({ "kind": "constraint", "use": id, "default_row": "http/cookie" })
    )
    .unwrap_err()
    .contains("constraint needs step"));
}

#[test]
fn a_disposition_needs_what_the_method_requires_of_it() {
    let dir = system("disposition");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let refusal = record(&mut work, json!({ "kind": "disposition", "use": id, "disposition": "migrate", "target": "ML-DSA-44", "decided_by": "Amina Yusuf" })).unwrap_err();
    assert!(
        refusal.contains(
            "also needs: standard, hybrid, hybrid_reason, assurance_route, peer_support, fallback"
        ),
        "{refusal}"
    );
    let refusal = record(&mut work, json!({ "kind": "disposition", "use": id, "disposition": "retire", "decided_by": "Amina Yusuf" })).unwrap_err();
    assert!(refusal.contains("also needs: date"), "{refusal}");
    add(
        &mut work,
        json!({ "kind": "disposition", "use": id, "disposition": "retire", "date": "2028-06-30", "decided_by": "Amina Yusuf" }),
    );

    // Accepting the risk of a top-tier use needs the owner, one by one.
    let key_exchange = add(
        &mut work,
        json!({
            "kind": "use", "algorithm": "X25519", "role": "key_establishment", "side": "initiates", "negotiated": "yes", "component": "the TLS library",
            "protects": "traffic to the payment provider", "protected_for": "unknown", "provisional_class": "A", "reported_by": "Amina Yusuf",
        }),
    );
    let accept = json!({ "kind": "disposition", "use": key_exchange, "disposition": "accept", "reason": "The provider sets the algorithm", "review_date": "2027-06-01", "decided_by": "Amina Yusuf" });
    assert!(record(&mut work, accept.clone())
        .unwrap_err()
        .contains("needs owner_approval"));
    let mut approved = accept;
    approved["owner_approval"] = json!("Amina Yusuf");
    add(&mut work, approved);

    // An assumption is not a decision, and names a target with sizes.
    let refusal = record(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "Dilithium-2000" }),
    )
    .unwrap_err();
    assert!(
        refusal.contains("is not a target the server has sizes for"),
        "{refusal}"
    );
    let answer = record(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    )
    .unwrap();
    assert_eq!(answer["evidence"], "assumption: not a decision");
}

#[test]
fn what_happened_outside_the_files_is_recorded_as_someone_reports_it() {
    let dir = system("world");
    let mut work = open(&dir);
    let review =
        json!({ "kind": "review", "reviewed": "NIST guidance, no change", "on": "2027-01-15" });
    assert!(record(&mut work, review.clone())
        .unwrap_err()
        .contains("Name in reported_by the person who told you"));
    let mut reported = review;
    reported["reported_by"] = json!("Amina Yusuf");
    add(&mut work, reported);
    assert!(record(&mut work, json!({ "kind": "review", "reviewed": "x", "on": "2027-02-30", "reported_by": "Amina Yusuf" })).unwrap_err().contains("YYYY-MM-DD"));

    assert!(record(
        &mut work,
        json!({ "kind": "programme_input", "input": "algorithm_profile", "value": "CNSA 2.0" })
    )
    .unwrap_err()
    .contains("comes from the programme, not from the assistant"));
    add(
        &mut work,
        json!({ "kind": "programme_input", "input": "algorithm_profile", "missing": "yes" }),
    );
    assert!(
        record(&mut work, json!({ "kind": "deadline", "applies": "no" }))
            .unwrap_err()
            .contains("for the organisation to say")
    );
}

#[test]
fn nothing_is_removed_and_what_others_rest_on_stays() {
    let dir = system("withdraw");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let step = add(
        &mut work,
        json!({
            "kind": "step", "use": id, "object": "signature", "step": "persistence", "happens": "the token, which carries the signature, is stored in sessions.token",
            "encoding": "base64url", "size_today": 64, "cite": cite("db/schema.sql", 3, "token VARCHAR(512)"),
        }),
    );
    let limit = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "operator": "at_most", "value": 512, "unit": "characters", "cite": cite("db/schema.sql", 3, "VARCHAR(512)") }),
    );
    let withdraw =
        |work: &mut Work, entry: serde_json::Value| qs_method::withdraw(work, &object(entry));
    let refusal = withdraw(&mut work, json!({ "id": step, "reason": "wrong line" })).unwrap_err();
    assert!(
        refusal.contains(&format!("is what {limit} rest on")),
        "{refusal}"
    );
    assert!(
        withdraw(&mut work, json!({ "id": id, "reason": "not a use" }))
            .unwrap_err()
            .contains("withdraw them first")
    );
    withdraw(
        &mut work,
        json!({ "id": limit, "reason": "the column holds the whole token" }),
    )
    .unwrap();
    withdraw(&mut work, json!({ "id": step, "reason": "wrong line" })).unwrap();
    assert_eq!(work.state.entries.len(), 3);
    assert_eq!(work.state.live().count(), 1);
    assert_eq!(
        work.state.entry(&step).unwrap().gone.as_deref(),
        Some("withdrawn: wrong line")
    );

    let decision = add(
        &mut work,
        json!({ "kind": "reduced_path", "reason": "No defensible year", "decided_by": "Amina Yusuf" }),
    );
    assert!(withdraw(
        &mut work,
        json!({ "id": decision, "reason": "changed my mind" })
    )
    .unwrap_err()
    .contains("withdrawn only by a person"));
    withdraw(
        &mut work,
        json!({ "id": decision, "reason": "a year was chosen", "decided_by": "Amina Yusuf" }),
    )
    .unwrap();
}

#[test]
fn a_replaced_use_keeps_its_name_and_what_was_recorded_for_it() {
    let dir = system("replace-use");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    add(
        &mut work,
        json!({ "kind": "side_path", "use": id, "path": "logging", "status": "not_applicable", "note": "No logging call in the three files" }),
    );
    let new = add(
        &mut work,
        json!({
            "kind": "use", "replaces": id, "algorithm": "ECDSA", "parameters": "P-256 (ES256)", "role": "signature", "side": "produces",
            "negotiated": "no", "component": "PyJWT", "protects": "session tokens", "protected_for": "30 days, the session lifetime given by the owner",
            "provisional_class": "C", "cite": cite("app/tokens.py", 6, "jwt.encode("),
        }),
    );
    assert_eq!(new, id);
    assert_eq!(work.state.uses().count(), 1);
    assert!(work
        .state
        .a_use(&id)
        .unwrap()
        .text("protected_for")
        .starts_with("30 days"));
    assert_eq!(work.state.of("side_path", Some(&id)).count(), 1);
}

#[test]
fn the_state_is_kept_and_taken_up_on_the_same_files_only() {
    let dir = system("kept");
    let mut work = open(&dir);
    read_all(&mut work);
    signing_use(&mut work);
    work.save().unwrap();
    assert!(dir.path("out/assessment.json").exists());
    assert!(!dir.path("system/assessment.json").exists());

    let mut again = open(&dir);
    assert_eq!(again.state.uses().count(), 1);
    // Lines served before are still served: a citation needs no new read.
    add(
        &mut again,
        json!({
            "kind": "step", "use": "token-signing", "object": "signature", "step": "verification", "happens": "the token's signature is verified",
            "encoding": "base64url", "cite": cite("app/tokens.py", 9, "jwt.decode(token, key, algorithms=[ALGORITHM])"),
        }),
    );
    again.save().unwrap();

    dir.write("system/app/tokens.py", &TOKENS.replace("ES256", "RS256"));
    let refusal = Work::open(&dir.path("system"), Some(&dir.path("out")))
        .err()
        .unwrap();
    assert!(
        refusal.contains("are not those the assessment"),
        "{refusal}"
    );
}

#[test]
fn work_saved_under_the_methods_former_name_still_opens() {
    let dir = system("former-name");
    let mut work = open(&dir);
    scope(&mut work);
    work.save().unwrap();
    let entries = work.state.entries.len();
    drop(work);

    let kept = dir.path("out/assessment.json");
    let text = std::fs::read_to_string(&kept).unwrap();
    assert!(text.contains("\"pqtrace 0.4\""));
    std::fs::write(&kept, text.replace("\"pqtrace 0.4\"", "\"PQ-Trace 0.4\"")).unwrap();

    let work = open(&dir);
    assert_eq!(work.state.method, "pqtrace 0.4");
    assert_eq!(work.state.entries.len(), entries);
}
