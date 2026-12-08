//! The SARIF export, on the worked example record.

use qs_export::{grade, sarif};
use qs_model::{Record, Status};
use serde_json::{json, Value};

const EXAMPLE: &str = include_str!("../../../spec/example/record.json");

fn record() -> Record {
    serde_json::from_str(EXAMPLE).expect("the example record")
}

/// The results that are findings; the stops follow them.
fn results(log: &Value) -> Vec<&Value> {
    log["runs"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["ruleId"] != qs_export::STOP_RULE)
        .collect()
}

fn stops(log: &Value) -> Vec<&Value> {
    log["runs"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["ruleId"] == qs_export::STOP_RULE)
        .collect()
}

#[test]
fn the_log_names_the_version_the_tool_and_what_was_examined() {
    let record = record();
    let log = sarif(&record);
    assert_eq!(log["version"], "2.1.0");
    assert_eq!(log["runs"].as_array().unwrap().len(), 1);
    let run = &log["runs"][0];
    assert_eq!(run["tool"]["driver"]["name"], record.tool.name.as_str());
    assert_eq!(
        run["properties"]["revision"],
        record.system.revision.as_str()
    );
    assert_eq!(
        run["properties"]["target"]["algorithm"],
        record.target.algorithm.as_str()
    );
    assert_eq!(run["properties"]["stops"], record.stops.len());
    // No repository address: the record has none.
    assert!(run.get("versionControlProvenance").is_none());
    assert_eq!(sarif(&record).to_string(), log.to_string());
}

#[test]
fn each_finding_is_a_result_at_its_site_with_its_status() {
    let record = record();
    let log = sarif(&record);
    let results = results(&log);
    assert_eq!(results.len(), record.findings.len());
    for (result, finding) in results.iter().zip(&record.findings) {
        let site = record.sites.iter().find(|s| s.id == finding.site).unwrap();
        assert_eq!(result["properties"]["finding"], finding.id.as_str());
        assert_eq!(
            result["properties"]["status"],
            serde_json::to_value(finding.status).unwrap()
        );
        assert_eq!(
            result["properties"]["assumptions"],
            json!(finding.assumptions)
        );
        let place = &result["locations"][0]["physicalLocation"];
        assert_eq!(
            place["artifactLocation"]["uri"],
            site.location.file.as_str()
        );
        assert_eq!(place["artifactLocation"]["uriBaseId"], "SRCROOT");
        assert_eq!(place["region"]["startLine"], site.location.line_start);
        let text = result["message"]["text"].as_str().unwrap();
        assert!(text.contains(&finding.arithmetic));
        assert!(text.contains("Not established"));
    }
    // F-2 has a second line to read, in another file.
    let related = results[1]["relatedLocations"].as_array().unwrap();
    assert_eq!(related.len(), 1);
    assert_eq!(
        related[0]["physicalLocation"]["artifactLocation"]["uri"],
        "config.toml"
    );
}

#[test]
fn a_rule_per_impact_class_in_the_methods_order_and_every_result_points_at_one() {
    let mut record = record();
    record.findings[0].impact_class = "I4".to_string();
    let log = sarif(&record);
    let rules = log["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let ids: Vec<&str> = rules.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["PQT-I1", "PQT-I4", "PQT-I13", "PQT-STOP"]);
    assert_eq!(rules[1]["name"], "TransportLimits");
    assert!(rules[0]["fullDescription"]["text"]
        .as_str()
        .unwrap()
        .contains("room for the new size"));
    for result in results(&log) {
        let index = result["ruleIndex"].as_u64().unwrap() as usize;
        assert_eq!(rules[index]["id"], result["ruleId"]);
    }
}

#[test]
fn kind_and_level_follow_the_table() {
    let record = record();
    let mut finding = record
        .findings
        .iter()
        .find(|f| f.sizes.len() >= 2)
        .unwrap()
        .clone();
    let mut graded = |status: Status, violated: &[Option<bool>]| {
        finding.status = status;
        finding.sizes.truncate(violated.len());
        for (row, v) in finding.sizes.iter_mut().zip(violated) {
            row.violated = *v;
        }
        grade(&finding)
    };
    let (yes, no) = (Some(true), Some(false));
    assert_eq!(graded(Status::Provisional, &[yes, yes]), ("fail", "error"));
    assert_eq!(
        graded(Status::Conditional, &[yes, yes]),
        ("fail", "warning")
    );
    assert_eq!(graded(Status::Conditional, &[no, yes]), ("fail", "note"));
    assert_eq!(graded(Status::Provisional, &[no, yes]), ("fail", "note"));
    assert_eq!(graded(Status::Conditional, &[no, no]), ("pass", "none"));
    assert_eq!(
        graded(Status::Conditional, &[None, None]),
        ("review", "none")
    );
    assert_eq!(
        graded(Status::Contradictory, &[yes, yes]),
        ("review", "none")
    );
    assert_eq!(graded(Status::Unresolved, &[yes, yes]), ("open", "none"));
    assert_eq!(
        graded(Status::NoImpactFoundProvisional, &[no, no]),
        ("pass", "none")
    );
    assert_eq!(graded(Status::Conditional, &[]), ("review", "none"));
}

/// SARIF: the level is `none` unless the kind is `fail`.
#[test]
fn only_a_failure_has_a_level() {
    let log = sarif(&record());
    for result in results(&log) {
        if result["kind"] != "fail" {
            assert_eq!(result["level"], "none", "{result}");
        } else {
            assert_ne!(result["level"], "none");
        }
    }
}

#[test]
fn a_path_is_written_as_a_uri_reference() {
    let mut record = record();
    record.sites[0].location.file = "src/my file#1/é.rs".to_string();
    record.sites[0].location.line_start = 0;
    let log = sarif(&record);
    let finding = record
        .findings
        .iter()
        .position(|f| f.site == record.sites[0].id)
        .unwrap();
    let place = &results(&log)[finding]["locations"][0]["physicalLocation"];
    assert_eq!(
        place["artifactLocation"]["uri"],
        "src/my%20file%231/%C3%A9.rs"
    );
    // No line known: the file is named and no region is given.
    assert!(place.get("region").is_none());
}

#[test]
fn each_stop_is_a_result_put_to_review_after_the_findings() {
    let mut record = record();
    let mut nowhere = record.stops[0].clone();
    nowhere.id = "T-2".to_string();
    nowhere.location = None;
    nowhere.use_id = Some("U-1".to_string());
    record.stops.push(nowhere);
    let log = sarif(&record);
    let all = log["runs"][0]["results"].as_array().unwrap();
    assert_eq!(all.len(), record.findings.len() + 2);
    let stops = stops(&log);
    let first = stops[0];
    let stop = &record.stops[0];
    assert_eq!(
        (first["kind"].clone(), first["level"].clone()),
        (json!("review"), json!("none"))
    );
    assert_eq!(first["properties"]["stop"], "T-1");
    assert!(first["message"]["text"]
        .as_str()
        .unwrap()
        .ends_with(&stop.note));
    assert!(first["message"]["text"]
        .as_str()
        .unwrap()
        .starts_with("Not followed (opaque component): "));
    assert_eq!(
        first["locations"][0]["physicalLocation"]["region"]["startLine"],
        stop.location.as_ref().unwrap().line_start
    );
    // A stop without a place has no location, and says which use it is about.
    assert!(stops[1].get("locations").is_none());
    assert_eq!(stops[1]["properties"]["use"], "U-1");
    let rules = log["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    assert_eq!(
        rules[first["ruleIndex"].as_u64().unwrap() as usize]["id"],
        "PQT-STOP"
    );
}

#[test]
fn a_record_without_stops_has_no_stop_rule() {
    let mut record = record();
    record.stops.clear();
    let log = sarif(&record);
    let rules = log["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    assert!(rules.iter().all(|r| r["id"] != "PQT-STOP"));
    assert!(stops(&log).is_empty());
}
