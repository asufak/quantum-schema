//! Findings are counted by the limit they break.

mod common;
use common::*;
use qs_method::{broken, document, write_artefacts, Work};
use serde_json::{json, Value};

struct Case {
    dir: TestDir,
    work: Work,
    id: String,
}

fn begun(name: &str) -> Case {
    let dir = system(name);
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    trace(&mut work, &id);
    add(
        &mut work,
        json!({ "kind": "working_assumption", "use": id, "target": "ML-DSA-44" }),
    );
    Case { dir, work, id }
}

impl Case {
    /// A step for the object and the limit it meets there.
    fn met(&mut self, object: &str, encoding: &str, mut limit: Value) -> (String, String) {
        let step = add(
            &mut self.work,
            json!({
                "kind": "step", "use": self.id, "object": object, "step": "encoding", "happens": "(for the test)",
                "encoding": encoding, "cite": cite("app/tokens.py", 6, "jwt.encode("),
            }),
        );
        limit["kind"] = json!("constraint");
        limit["use"] = json!(self.id);
        limit["step"] = json!(step);
        let limit = add(&mut self.work, limit);
        (step, limit)
    }

    fn compare(&mut self, pairs: &[(String, String)]) {
        finish(&mut self.work, 3, &self.id).unwrap();
        for (step, limit) in pairs {
            add(
                &mut self.work,
                json!({ "kind": "size_finding", "use": self.id, "step": step, "constraint": limit, "class": "I3", "party": "own_system" }),
            );
        }
    }
}

fn at(operator: &str, value: u64, unit: &str, line: u32, quote: &str) -> Value {
    json!({ "operator": operator, "value": value, "unit": unit, "cite": cite("app/tokens.py", line, quote) })
}

#[test]
fn one_buffer_met_by_three_objects_is_one_limit() {
    let mut case = begun("buffer");
    let buffer = || at("at_most", 1023, "characters", 5, "def issue(");
    let pairs = vec![
        case.met("private_key", "base64", buffer()),
        case.met("public_key", "base64", buffer()),
        case.met("signature", "base64", buffer()),
        // The same value elsewhere is another limit.
        case.met(
            "signature",
            "base64",
            at("at_most", 1023, "characters", 8, "def check("),
        ),
        // It fits, so it breaks nothing.
        case.met(
            "public_key",
            "base64",
            at("at_most", 2047, "characters", 5, "def issue("),
        ),
    ];
    case.compare(&pairs);
    let groups = broken(&case.work);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].limit(), "at most 1,023 characters");
    assert_eq!(groups[0].places(), ["app/tokens.py:5"]);
    assert_eq!(
        groups[0].objects(),
        ["private key", "public key", "signature"]
    );
    assert_eq!(groups[0].findings.len(), 3);
    assert!(groups[0]
        .worst()
        .starts_with("ML-DSA-44 private key 2,560 bytes"));
    assert_eq!(groups[0].seed_fits(), Some(true));
    assert_eq!(groups[1].places(), ["app/tokens.py:8"]);
    assert_eq!(groups[1].seed_fits(), None);

    let report = document(&case.work, 6);
    for expected in [
        "## Limits that break",
        "4 size findings rest on 2 limits.",
        "1. **at most 1,023 characters** (app/tokens.py:5), broken by: private key, public key, signature.",
        "A private key kept as its seed would satisfy it.",
    ] {
        assert!(report.contains(expected), "{expected}\n---\n{report}");
    }
    let answer = write_artefacts(&mut case.work, &object(json!({}))).unwrap();
    assert_eq!(answer["limits_that_break"].as_array().unwrap().len(), 2);
    assert_eq!(answer["limits_that_break"][0]["broken_by"][1], "public key");
    drop(case.dir);
}

#[test]
fn an_exact_length_belongs_to_one_kind_of_object() {
    let mut case = begun("exact");
    let checked = || at("exactly", 64, "bytes", 9, "jwt.decode(");
    let pairs = vec![
        case.met("private_key", "raw", checked()),
        case.met("signature", "raw", checked()),
        case.met("signature", "raw", checked()),
    ];
    case.compare(&pairs);
    let groups = broken(&case.work);
    let seen: Vec<(Vec<String>, usize)> = groups
        .iter()
        .map(|group| (group.objects(), group.findings.len()))
        .collect();
    assert_eq!(
        seen,
        [
            (vec!["private key".to_string()], 1),
            (vec!["signature".to_string()], 2)
        ]
    );
    assert_eq!(groups[0].seed_fits(), Some(false));
}

#[test]
fn limits_that_share_a_line_with_a_third_are_one() {
    let mut case = begun("joined");
    let lines = |start: u32, end: u32, quote: &str| {
        let mut limit = at("at_most", 100, "bytes", start, quote);
        limit["cite"]["line_end"] = json!(end);
        limit
    };
    let pairs = vec![
        case.met("signature", "raw", lines(5, 5, "def issue(")),
        case.met("signature", "raw", lines(8, 8, "def check(")),
        case.met("public_key", "raw", lines(5, 8, "def issue(")),
    ];
    case.compare(&pairs);
    assert_eq!(broken(&case.work).len(), 1);
}

#[test]
fn one_default_is_one_limit_and_nothing_broken_is_no_section() {
    let mut case = begun("default");
    assert!(!document(&case.work, 6).contains("## Limits that break"));
    let default = || json!({ "default_row": "http/cookie" });
    let pairs = vec![
        case.met("private_key", "hex", default()),
        case.met("signature", "hex", default()),
    ];
    case.compare(&pairs);
    let groups = broken(&case.work);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].places(), ["default http/cookie"]);
}
