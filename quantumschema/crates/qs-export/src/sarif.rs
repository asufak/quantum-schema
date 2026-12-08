//! SARIF 2.1.0: findings as results a code host can show.
//!
//! SARIF has two words where the record has one. `kind` says what sort
//! of result it is; `level` says how bad a failure is, and must be
//! `none` unless the kind is `fail`. The record's status says neither:
//! it says how well a finding is supported. The table in [`grade`] is
//! how one is turned into the other, and the status itself is always
//! given in the result's properties and message.
//!
//! What is not written: no repository address (the record has a
//! revision and not where the repository lives), no fingerprints, no
//! invocation, no fixes.

use qs_model::{Finding, Location, Record, Status, Stop};
use serde_json::{json, Value};

pub const SARIF_VERSION: &str = "2.1.0";
pub const SARIF_SCHEMA: &str =
    "https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json";

/// Name of the base that file paths are relative to: the root of the
/// examined system. Its own address is not given; the record has none.
const ROOT: &str = "SRCROOT";

/// The fourteen impact classes of PQ-Trace (section 5): number, name
/// for a rule, and the question the class asks.
const CLASSES: &[(&str, &str, &str)] = &[
    ("I1", "Capacity", "Does every buffer, field, column, cache entry, queue message and file format that holds the object have room for the new size?"),
    ("I2", "LengthRepresentation", "Can every length prefix, counter and index represent the new size?"),
    ("I3", "Encoding", "After hex, Base64, DER, JSON or container encoding, does the encoded form still fit, and is the unit (bytes or characters) correct?"),
    ("I4", "TransportLimits", "Does the object stay within message, header, cookie, URL, frame and packet limits, including those of intermediaries not under our control?"),
    ("I5", "InterfaceShape", "Does the target algorithm offer the same operations as the one it replaces?"),
    ("I6", "StateAndLifecycle", "Does the target algorithm need state kept between operations, limits on the number of uses, or different key generation, storage, rotation or backup?"),
    ("I7", "PerformanceAndResources", "Are CPU time, memory, stack, bandwidth, storage growth and energy acceptable, measured on the real target?"),
    ("I8", "NegotiationAndDowngrade", "Can peers agree on the target algorithm, and can an attacker force them back?"),
    ("I9", "Interoperability", "Will every peer, client version, library, hardware module and intermediary that must handle the object do so?"),
    ("I10", "HybridComposition", "Is the combination of algorithms specified exactly, and can its parts be separated by an attacker?"),
    ("I11", "ImplementationAssurance", "Is the implementation of the target algorithm validated, tested against known answers, and reviewed for side channels?"),
    ("I12", "StoredDataAndLongLivedArtefacts", "What already-encrypted data, issued certificates, signed firmware or archived signatures depend on the algorithm being replaced?"),
    ("I13", "FramingAndProtocolDynamics", "Does any code assume the object arrives in one packet, read, record or message, or does the larger object cross a budget, ratio or timer?"),
    ("I14", "Prerequisites", "Does the target algorithm require a newer protocol version, library, hardware or operating system than is deployed?"),
];

/// The rule every stop is reported under.
pub const STOP_RULE: &str = "PQT-STOP";

fn rule_id(class: &str) -> String {
    format!("PQT-{class}")
}

/// SARIF's kind and level for a finding.
///
/// | The finding | kind | level |
/// |---|---|---|
/// | Contradictory: what it rests on disagrees | `review` | `none` |
/// | Unresolved: something it needs is missing | `open` | `none` |
/// | No impact found (provisional) | `pass` | `none` |
/// | The target breaks the limit, provisional | `fail` | `error` |
/// | The target breaks the limit, conditional | `fail` | `warning` |
/// | The target fits; a further target asked for breaks it | `fail` | `note` |
/// | A capacity: fewer items fit, and no limit is broken | `review` | `none` |
/// | Every target computed fits | `pass` | `none` |
///
/// A conditional finding is a warning and not an error because it holds
/// only if its assumptions do. Whether a smaller capacity is enough is
/// a person's decision, so it is put to review, not graded.
pub fn grade(finding: &Finding) -> (&'static str, &'static str) {
    match finding.status {
        Status::Contradictory => return ("review", "none"),
        Status::Unresolved => return ("open", "none"),
        Status::NoImpactFoundProvisional => return ("pass", "none"),
        Status::Provisional | Status::Conditional => {}
    }
    let Some(target) = finding.sizes.first() else {
        // Nothing was computed: a person has to look.
        return ("review", "none");
    };
    match target.violated {
        Some(true) if finding.status == Status::Provisional => ("fail", "error"),
        Some(true) => ("fail", "warning"),
        _ if finding.sizes.iter().any(|row| row.violated == Some(true)) => ("fail", "note"),
        None => ("review", "none"),
        Some(false) => ("pass", "none"),
    }
}

fn word(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}

/// A path as a relative URI reference: every byte outside the
/// unreserved set and `/` is percent-encoded.
fn uri(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(byte as char);
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn physical(location: &Location) -> Value {
    let mut place = json!({
        "artifactLocation": { "uri": uri(&location.file), "uriBaseId": ROOT },
    });
    // SARIF counts lines from 1; a location without a line names the file.
    if location.line_start >= 1 {
        place["region"] = json!({
            "startLine": location.line_start,
            "endLine": location.line_end.max(location.line_start),
        });
    }
    json!({ "physicalLocation": place })
}

fn rules(classes: &[String]) -> Vec<Value> {
    classes
        .iter()
        .map(|class| {
            let known = CLASSES.iter().find(|(id, _, _)| id == class);
            let mut rule = json!({ "id": rule_id(class) });
            if let Some((id, name, question)) = known {
                rule["name"] = json!(name);
                rule["shortDescription"] = json!({ "text": format!("PQ-Trace impact class {id}") });
                rule["fullDescription"] = json!({ "text": question });
            }
            rule
        })
        .collect()
}

fn result(record: &Record, finding: &Finding, classes: &[String]) -> Value {
    let (kind, level) = grade(finding);
    let site = record.sites.iter().find(|s| s.id == finding.site);
    let mut text = String::new();
    if let Some(summary) = &finding.summary {
        text.push_str(summary);
        text.push(' ');
    }
    text.push_str(&finding.arithmetic);
    text.push_str(&format!(
        " Status: {} ({}). Not established: a person must read the lines listed.",
        word(&finding.status).replace('_', " "),
        match finding.assumptions.len() {
            0 => "nothing assumed".to_string(),
            1 => "1 assumption".to_string(),
            n => format!("{n} assumptions"),
        }
    ));
    let mut out = json!({
        "ruleId": rule_id(&finding.impact_class),
        "ruleIndex": classes.iter().position(|c| c == &finding.impact_class),
        "kind": kind,
        "level": level,
        "message": { "text": text },
        "properties": {
            "finding": finding.id,
            "status": finding.status,
            "site": finding.site,
            "constraints": finding.constraints,
            "sizes": finding.sizes,
            "assumptions": finding.assumptions,
            "remediatingParty": finding.remediating_party,
        },
    });
    if let Some(site) = site {
        out["locations"] = json!([physical(&site.location)]);
    }
    // The lines to read, other than the site's own.
    let related: Vec<Value> = finding
        .lines_to_read
        .iter()
        .filter(|l| site.is_none_or(|s| **l != s.location))
        .enumerate()
        .map(|(index, location)| {
            let mut place = physical(location);
            place["id"] = json!(index);
            place["message"] = json!({ "text": "To be read to check this finding." });
            place
        })
        .collect();
    if !related.is_empty() {
        out["relatedLocations"] = json!(related);
    }
    out
}

fn stop_rule() -> Value {
    json!({
        "id": STOP_RULE,
        "name": "NotFollowed",
        "shortDescription": { "text": "A place the engine could not continue" },
        "fullDescription": {
            "text": "The engine stopped here and says why. A stop is not a finding and not a guess: nothing was computed past this point. Until a person has looked, the absence of a finding here shows nothing.",
        },
    })
}

/// A stop as a result put to review. It has no level: nothing was found
/// to fail. It is in the log so that a reader of the results also sees
/// where the engine did not look.
fn stop_result(stop: &Stop, rule_index: usize) -> Value {
    let mut out = json!({
        "ruleId": STOP_RULE,
        "ruleIndex": rule_index,
        "kind": "review",
        "level": "none",
        "message": {
            "text": format!("Not followed ({}): {}", word(&stop.reason).replace('_', " "), stop.note),
        },
        "properties": { "stop": stop.id, "reason": stop.reason },
    });
    if let Some(location) = &stop.location {
        out["locations"] = json!([physical(location)]);
    }
    if let Some(use_id) = &stop.use_id {
        out["properties"]["use"] = json!(use_id);
    }
    out
}

/// The record's findings and stops as a SARIF log with one run.
pub fn sarif(record: &Record) -> Value {
    // One rule per impact class that has a finding, in the method's order.
    let mut classes: Vec<String> = Vec::new();
    for (id, _, _) in CLASSES {
        if record.findings.iter().any(|f| f.impact_class == *id) {
            classes.push((*id).to_string());
        }
    }
    for finding in &record.findings {
        if !classes.contains(&finding.impact_class) {
            classes.push(finding.impact_class.clone());
        }
    }
    let mut results: Vec<Value> = record
        .findings
        .iter()
        .map(|finding| result(record, finding, &classes))
        .collect();
    let mut rules = rules(&classes);
    if !record.stops.is_empty() {
        let index = rules.len();
        rules.push(stop_rule());
        results.extend(record.stops.iter().map(|stop| stop_result(stop, index)));
    }
    json!({
        "$schema": SARIF_SCHEMA,
        "version": SARIF_VERSION,
        "runs": [{
            "tool": {
                "driver": {
                    "name": record.tool.name,
                    "version": record.tool.version,
                    "rules": rules,
                },
            },
            "results": results,
            "properties": {
                "system": record.system.name,
                "revision": record.system.revision,
                "target": record.target,
                "method": format!("{} {}", record.method.name, record.method.version),
                "staticOnly": record.static_only,
                "findingsByStatus": record.coverage.findings_by_status,
                "stops": record.stops.len(),
                "completeness": record.coverage.completeness,
            },
        }],
    })
}
