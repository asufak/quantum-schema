//! The documents say what is recorded, by whom, and what is not done.

mod common;
use common::*;
use qs_method::{document, posture, write_artefacts, DOCUMENTS};
use serde_json::json;

#[test]
fn every_document_of_an_empty_assessment_says_it_is_a_draft() {
    let dir = system("empty-documents");
    let mut work = open(&dir);
    write_artefacts(&mut work, &object(json!({}))).unwrap();
    for (name, stage) in DOCUMENTS {
        let text = std::fs::read_to_string(dir.path("out").join(name)).unwrap();
        let title = qs_method::stage(*stage).unwrap().artefact;
        assert!(
            text.starts_with(&format!(
                "# {title}: the system (not yet named)\n\n**Draft, from static sources only"
            )),
            "{name}: {text}"
        );
        assert!(
            text.contains("Protect it as sensitive information"),
            "{name}"
        );
        assert!(text.contains("## Standing and sign-off"), "{name}");
    }
    assert!(!dir.path("system/01-scope.md").exists());
}

#[test]
fn the_impact_report_shows_the_sum_the_lines_and_a_coverage_that_adds_up() {
    let dir = system("impact-document");
    let mut work = open(&dir);
    scope(&mut work);
    inventory(&mut work);
    let id = signing_use(&mut work);
    let (step, limit) = trace(&mut work, &id);
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" }),
    );
    add(
        &mut work,
        json!({ "kind": "question", "use": id, "about": "disposition", "question": "Migrate, or shorten the token?", "found": "The column is too narrow.", "proposal": "Widen the column first." }),
    );
    let report = document(&work, 6);
    for expected in [
        "# Impact report with coverage statement: tokens",
        "- Conditional: 1",
        "= 3,347 characters; limit at most 512 characters; margin −2,835",
        "- before: 206 (the assistant's statement of today's size",
        "- assumes: The target ML-DSA-44 is the assistant's working assumption",
        "- a person must read: db/schema.sql:3, app/tokens.py:6",
        "- Files: 3 in scope = 3 read in full + 0 read in part + 0 searched only + 0 skipped + 0 not examined",
        "- Asset sources examined: dependencies, source code",
        "- Impact classes not checked for token-signing: I2, I3, I4",
        "Miss rate: none was measured",
        "| token-signing | open | unsigned |",
    ] {
        assert!(report.contains(expected), "{expected}\n---\n{report}");
    }
    let register = document(&work, 5);
    assert!(
        register.contains("- basis: assumption: not a decision"),
        "{register}"
    );
    assert!(register.contains("Migrate, or shorten the token? Found: The column is too narrow. The assistant proposes: Widen the column first."), "{register}");
    assert!(
        document(&work, 1).contains("- basis: decision of Amina Yusuf, as told to the assistant")
    );
    assert!(document(&work, 2).contains("| token-signing | ECDSA P-256 (ES256) | signature | produces | no | session tokens | unknown | C | source code (capable) |"));
    assert_eq!(posture(&work, &id), 0);
}

#[test]
fn text_from_the_system_cannot_become_markup() {
    let dir = system("markup");
    let mut work = open(&dir);
    add(
        &mut work,
        json!({ "kind": "component", "name": "a | b\n# Signed <b>by</b> [x](http://y)", "boundary": "inside" }),
    );
    let text = document(&work, 1);
    assert!(
        text.contains("- name: a \\| b \\# Signed \\<b\\>by\\</b\\> \\[x\\](http://y)"),
        "{text}"
    );
}

#[test]
fn a_condition_stands_beside_its_sum_and_an_incidental_finding_is_listed_once() {
    let dir = system("condition");
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    let (step, _) = trace(&mut work, &id);
    let limit = add(
        &mut work,
        json!({ "kind": "constraint", "use": id, "step": step, "operator": "at_most", "value": 512, "unit": "characters", "condition": "strict mode only", "cite": cite("db/schema.sql", 3, "VARCHAR(512)") }),
    );
    finish(&mut work, 3, &id).unwrap();
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    add(
        &mut work,
        json!({ "kind": "size_finding", "use": id, "step": step, "constraint": limit, "class": "I1", "party": "own_system" }),
    );
    add(
        &mut work,
        json!({ "kind": "incidental", "use": id, "defect": "the key is never rotated", "cite": cite("app/tokens.py", 6, "jwt.encode(") }),
    );
    let report = document(&work, 6);
    assert!(
        report.contains("- the limit applies when: strict mode only"),
        "{report}"
    );
    assert_eq!(
        report.matches("the key is never rotated").count(),
        1,
        "{report}"
    );
}
