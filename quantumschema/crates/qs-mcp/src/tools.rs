//! The tools: each reads the record and returns part of it.
//!
//! A tool changes nothing and reads nothing but the record the server
//! was started with. What it returns is taken from the record as it
//! stands; nothing is computed again and nothing is added.

use qs_model::Record;
use serde_json::{json, Map, Value};

/// What a tool hands back, or why it could not.
pub(crate) type Outcome = Result<Value, String>;

pub(crate) struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema of the arguments' properties, and which are required.
    pub properties: fn() -> Value,
    pub required: &'static [&'static str],
    pub run: fn(&Record, &Map<String, Value>) -> Outcome,
}

impl Tool {
    /// The entry `tools/list` gives for this tool.
    pub fn listed(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": {
                "type": "object",
                "properties": (self.properties)(),
                "required": self.required,
                "additionalProperties": false,
            },
            // Every tool reads the record and nothing else.
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        })
    }

    /// Runs the tool after checking the names of the arguments. An
    /// argument the tool does not know is refused, not passed over: a
    /// filter that was silently dropped would return more than was asked
    /// for and look like an answer.
    pub fn call(&self, record: &Record, arguments: &Map<String, Value>) -> Outcome {
        let properties = (self.properties)();
        let known = properties.as_object().cloned().unwrap_or_default();
        for name in arguments.keys() {
            if !known.contains_key(name) {
                let mut names: Vec<&str> = known.keys().map(String::as_str).collect();
                names.sort_unstable();
                return Err(if names.is_empty() {
                    format!("{} takes no arguments; got {name}", self.name)
                } else {
                    format!(
                        "{} has no argument {name}; it takes: {}",
                        self.name,
                        names.join(", ")
                    )
                });
            }
        }
        for name in self.required {
            if !arguments.contains_key(*name) {
                return Err(format!("{} needs the argument {name}", self.name));
            }
        }
        (self.run)(record, arguments)
    }
}

const STATUSES: &[&str] = &[
    "provisional",
    "conditional",
    "unresolved",
    "contradictory",
    "no_impact_found_provisional",
];

/// Most entries a list returns when no limit is given, and the most it
/// returns at all.
const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 200;

static LIMIT: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
    json!({
        "type": "integer",
        "minimum": 1,
        "maximum": MAX_LIMIT,
        "description": format!("Most entries to return. Default {DEFAULT_LIMIT}. The result says how many were left out."),
    })
});

/// A text argument, if given.
fn text<'a>(arguments: &'a Map<String, Value>, name: &str) -> Result<Option<&'a str>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(format!("{name} must be text; got {other}")),
    }
}

/// A text argument that must be one of a few words.
fn word<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
    allowed: &[&str],
) -> Result<Option<&'a str>, String> {
    match text(arguments, name)? {
        Some(given) if !allowed.contains(&given) => Err(format!(
            "{name} must be one of: {}; got {given}",
            allowed.join(", ")
        )),
        other => Ok(other),
    }
}

fn limit(arguments: &Map<String, Value>) -> Result<usize, String> {
    match arguments.get("limit") {
        None | Some(Value::Null) => Ok(DEFAULT_LIMIT),
        Some(given) => match given.as_u64() {
            Some(n) if (1..=MAX_LIMIT as u64).contains(&n) => Ok(n as usize),
            _ => Err(format!(
                "limit must be a whole number from 1 to {MAX_LIMIT}; got {given}"
            )),
        },
    }
}

/// The snake_case word a value of the model is written as.
fn written(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}

/// A list cut at the limit, with how many matched and how many were
/// left out, so that a cut list is never taken for the whole.
fn cut(name: &str, mut entries: Vec<Value>, limit: usize) -> Value {
    let matched = entries.len();
    entries.truncate(limit);
    json!({
        "matched": matched,
        "shown": entries.len(),
        "left_out": matched - entries.len(),
        name: entries,
    })
}

const STOP_REASONS: &[&str] = &[
    "boundary",
    "external_party",
    "opaque_component",
    "run_time_choice",
    "unsupported_form",
    "generic_container",
    "effort_limit",
    "not_attempted",
];

const OBJECTS: &[&str] = &[
    "public_key",
    "private_key",
    "signature",
    "ciphertext",
    "key_share",
    "shared_secret",
    "certificate",
    "container",
];

const ACTIONS: &[&str] = &[
    "create",
    "parse",
    "validate",
    "transport",
    "store",
    "index",
    "retrieve",
    "verify",
    "log",
    "queue",
    "cache",
    "embed",
];

/// All tools, in the order `tools/list` gives them.
pub(crate) fn all() -> Vec<Tool> {
    vec![Tool {
        name: "record_summary",
        description: "What was examined and what was found, in counts: the system and its revision, the target algorithm, the method and tool versions, and how many uses, sites, constraints, findings (by status), stops and leads the record holds. Start here.",
        properties: || json!({}),
        required: &[],
        run: record_summary,
    },
    Tool {
        name: "coverage",
        description: "How far the record can be trusted to be complete: how many files were read, searched, skipped or not examined; which sources of cryptographic assets were examined; each detector's blind spots; the measured miss rate and whether it was self-graded; and the completeness estimate with its basis. Read this before saying that something is absent from the system.",
        properties: || json!({}),
        required: &[],
        run: coverage,
    },
        Tool {
            name: "list_findings",
            description: "The findings, one line each: id, status, impact class, summary, where the site is, and the margin for the target algorithm (limit minus new size; negative when the limit is broken; for a capacity finding, the number of items that fit). Filter by status, impact class or file. A finding is what the engine computed from what it read; none is established, and each carries assumptions that explain_finding lists.",
            properties: || {
                json!({
                    "status": { "type": "string", "enum": STATUSES, "description": "Only findings with this status." },
                    "impact_class": { "type": "string", "description": "Only findings of this impact class, for example I4." },
                    "file": { "type": "string", "description": "Only findings whose site, or a line to read, is in this file. The path as the record gives it, from the root of the system." },
                    "limit": LIMIT.clone(),
                })
            },
            required: &[],
            run: list_findings,
        },
    Tool {
            name: "explain_finding",
            description: "Everything the record holds about one finding, so that it can be explained and checked: the sizes before and after for each target, the arithmetic written out, the status and what that status means, each assumption, the lines a person must read, the site and how it was found, each constraint with where its value comes from, and the stops recorded in the same file. Take the id from list_findings.",
            properties: || {
                json!({
                    "id": { "type": "string", "description": "The finding's id, for example F-3." },
                })
            },
            required: &["id"],
            run: explain_finding,
        },
        Tool {
            name: "list_stops",
            description: "The places where the engine could not continue, each with its reason and a note saying what was not followed. A stop is not a finding and not a guess: it marks something a person must look at, or that a later version must learn to read. Filter by reason or file. Where there are stops, the absence of a finding proves nothing.",
            properties: || {
                json!({
                    "reason": { "type": "string", "enum": STOP_REASONS, "description": "Only stops with this reason." },
                    "file": { "type": "string", "description": "Only stops in this file. The path as the record gives it." },
                    "limit": LIMIT.clone(),
                })
            },
            required: &[],
            run: list_stops,
        },
Tool {
            name: "list_sites",
            description: "The places where a key, signature or other cryptographic object is created, parsed, stored, indexed, sent or logged, or where a limit on one is set. Each has its object, action, encoding, location and the basis on which it was found: by a library call, by tracing a value, by the protocol table, or by a name alone. Filter by file, object or action.",
            properties: || {
                json!({
                    "file": { "type": "string", "description": "Only sites in this file. The path as the record gives it." },
                    "object": { "type": "string", "enum": OBJECTS, "description": "Only sites for this kind of object." },
                    "action": { "type": "string", "enum": ACTIONS, "description": "Only sites where this is done to the object." },
                    "limit": LIMIT.clone(),
                })
            },
            required: &[],
            run: list_sites,
        },
Tool {
            name: "inventory",
            description: "Where the system performs cryptography: one entry per operation and side, with the algorithm, its role, the package that provides it with its version and whether that package is part of the built system, and the lines where it is called. This is the list the rest of the record is traced from: a use that is missing here was not followed anywhere.",
            properties: || {
                json!({
                    "algorithm": { "type": "string", "description": "Only uses of this algorithm, as the record names it. Letter case is ignored." },
                    "package": { "type": "string", "description": "Only uses provided by the package of this name." },
                    "limit": LIMIT.clone(),
                })
            },
            required: &[],
            run: inventory,
        },
        // More tools go above this line.
    ]
}

fn record_summary(record: &Record, _: &Map<String, Value>) -> Outcome {
    Ok(json!({
        "system": record.system,
        "target": record.target,
        "method": record.method,
        "tool": record.tool,
        "static_only": record.static_only,
        "assisted": record.assisted,
        "counts": {
            "uses": record.uses.len(),
            "sites": record.sites.len(),
            "constraints": record.constraints.len(),
            "findings": record.findings.len(),
            "findings_by_status": record.coverage.findings_by_status,
            "stops": record.stops.len(),
            "leads": record.leads.len(),
            "incidental": record.incidental.len(),
        },
        "files": record.ledger.totals,
    }))
}

fn coverage(record: &Record, _: &Map<String, Value>) -> Outcome {
    // Files that were not read in full, by the reason the ledger gives.
    let mut reasons: std::collections::BTreeMap<&str, u64> = Default::default();
    for file in &record.ledger.files {
        if let Some(reason) = &file.reason {
            *reasons.entry(reason.as_str()).or_default() += 1;
        }
    }
    Ok(json!({
        "static_only": record.static_only,
        "files": record.ledger.totals,
        "files_not_read_in_full_by_reason": reasons,
        "asset_sources": record.coverage.asset_sources,
        "tools": record.coverage.tools,
        "completeness": record.coverage.completeness,
        "findings_by_status": record.coverage.findings_by_status,
        "stops": record.stops.len(),
    }))
}

fn list_findings(record: &Record, arguments: &Map<String, Value>) -> Outcome {
    let status = word(arguments, "status", STATUSES)?;
    let class = text(arguments, "impact_class")?;
    let file = text(arguments, "file")?;
    let limit = limit(arguments)?;
    let entries = record
        .findings
        .iter()
        .filter_map(|finding| {
            let site = record.sites.iter().find(|s| s.id == finding.site);
            if status.is_some_and(|s| written(&finding.status) != s)
                || class.is_some_and(|c| !finding.impact_class.eq_ignore_ascii_case(c))
            {
                return None;
            }
            if let Some(file) = file {
                let in_file = site.is_some_and(|s| s.location.file == file)
                    || finding.lines_to_read.iter().any(|l| l.file == file);
                if !in_file {
                    return None;
                }
            }
            // The first row is the target; the others are the further
            // targets the run was asked to compute.
            let first = finding.sizes.first();
            Some(json!({
                "id": finding.id,
                "status": finding.status,
                "impact_class": finding.impact_class,
                "summary": finding.summary,
                "site": finding.site,
                "location": site.map(|s| s.location.display()),
                "target": first.map(|row| &row.target),
                "margin": first.map(|row| row.margin),
                "unit": first.map(|row| row.unit),
                "violated": first.and_then(|row| row.violated),
                "assumptions": finding.assumptions.len(),
            }))
        })
        .collect();
    Ok(cut("findings", entries, limit))
}

/// What a status says about a finding, in the method's terms (PQ-Trace
/// 4.2). Given with each explanation so that a status is not read as a
/// grade of severity, which it is not.
fn status_meaning(status: qs_model::Status) -> &'static str {
    use qs_model::Status::*;
    match status {
        Provisional => "Provisional: everything it rests on was read in the system at a stated line. It awaits a reader: it becomes established only when a person other than the engine has read the lines listed and agrees.",
        Conditional => "Conditional: it rests on at least one thing that was not read in the system, such as a default taken from a table or a value found by its name. Each is listed under assumptions; the finding holds only if they do.",
        Unresolved => "Unresolved: something it needs is missing. The finding says what.",
        Contradictory => "Contradictory: the things it rests on disagree. Both sides are listed; which one holds was not decided.",
        NoImpactFoundProvisional => "No impact found (provisional): the engine found nothing the new sizes break here. This is not a statement about security, and it awaits a reader.",
    }
}

fn explain_finding(record: &Record, arguments: &Map<String, Value>) -> Outcome {
    let id = text(arguments, "id")?.unwrap_or_default();
    let Some(finding) = record.findings.iter().find(|f| f.id == id) else {
        return Err(format!(
            "no finding {id} in this record; it holds {} finding(s), listed by list_findings",
            record.findings.len()
        ));
    };
    let site = record.sites.iter().find(|s| s.id == finding.site);
    let found_use = finding
        .use_id
        .as_ref()
        .and_then(|id| record.uses.iter().find(|u| &u.id == id));
    let constraints: Vec<_> = finding
        .constraints
        .iter()
        .filter_map(|id| record.constraints.iter().find(|c| &c.id == id))
        .collect();
    let class = record
        .impact_classes
        .iter()
        .find(|c| c.class == finding.impact_class);
    // Stops in the file of the site: what was not followed there bears
    // on how far the finding can be relied on.
    let stops: Vec<_> = record
        .stops
        .iter()
        .filter(|stop| {
            site.is_some_and(|s| {
                stop.location
                    .as_ref()
                    .is_some_and(|l| l.file == s.location.file)
            })
        })
        .collect();
    Ok(json!({
        "finding": finding,
        "status_meaning": status_meaning(finding.status),
        "site": site,
        "use": found_use,
        "constraints": constraints,
        "impact_class": class,
        "stops_in_the_same_file": stops,
    }))
}

fn list_stops(record: &Record, arguments: &Map<String, Value>) -> Outcome {
    let reason = word(arguments, "reason", STOP_REASONS)?;
    let file = text(arguments, "file")?;
    let limit = limit(arguments)?;
    let chosen: Vec<_> = record
        .stops
        .iter()
        .filter(|stop| reason.is_none_or(|r| written(&stop.reason) == r))
        .filter(|stop| file.is_none_or(|f| stop.location.as_ref().is_some_and(|l| l.file == f)))
        .collect();
    // Counted before the cut, so the spread of reasons is always whole.
    let mut by_reason: std::collections::BTreeMap<String, u64> = Default::default();
    for stop in &chosen {
        *by_reason.entry(written(&stop.reason)).or_default() += 1;
    }
    let entries = chosen
        .iter()
        .map(|stop| {
            json!({
                "id": stop.id,
                "reason": stop.reason,
                "location": stop.location.as_ref().map(|l| l.display()),
                "use": stop.use_id,
                "note": stop.note,
            })
        })
        .collect();
    let mut result = cut("stops", entries, limit);
    result["by_reason"] = json!(by_reason);
    Ok(result)
}

fn list_sites(record: &Record, arguments: &Map<String, Value>) -> Outcome {
    let file = text(arguments, "file")?;
    let object = word(arguments, "object", OBJECTS)?;
    let action = word(arguments, "action", ACTIONS)?;
    let limit = limit(arguments)?;
    let entries = record
        .sites
        .iter()
        .filter(|site| file.is_none_or(|f| site.location.file == f))
        .filter(|site| object.is_none_or(|o| written(&site.object) == o))
        .filter(|site| action.is_none_or(|a| written(&site.action) == a))
        .map(|site| {
            let findings: Vec<&str> = record
                .findings
                .iter()
                .filter(|f| f.site == site.id)
                .map(|f| f.id.as_str())
                .collect();
            json!({
                "id": site.id,
                "object": site.object,
                "action": site.action,
                "encoding": site.encoding,
                "subject": site.subject,
                "location": site.location.display(),
                "enclosing": site.enclosing,
                "basis": site.basis,
                "use": site.use_id,
                "constraints": record.constraints.iter().filter(|c| c.site == site.id).count(),
                "findings": findings,
            })
        })
        .collect();
    Ok(cut("sites", entries, limit))
}

fn inventory(record: &Record, arguments: &Map<String, Value>) -> Outcome {
    let algorithm = text(arguments, "algorithm")?;
    let package = text(arguments, "package")?;
    let limit = limit(arguments)?;
    let entries = record
        .uses
        .iter()
        .filter(|u| algorithm.is_none_or(|a| u.algorithm.eq_ignore_ascii_case(a)))
        .filter(|u| package.is_none_or(|p| u.package.name == p))
        .map(|u| {
            json!({
                "id": u.id,
                "operation": u.operation,
                "side": u.side,
                "algorithm": u.algorithm,
                "role": u.role,
                "negotiated": u.negotiated,
                "package": u.package,
                "locations": u.locations.iter().map(|l| l.display()).collect::<Vec<_>>(),
                "sites": record.sites.iter().filter(|s| s.use_id.as_ref() == Some(&u.id)).count(),
                "findings": record.findings.iter().filter(|f| f.use_id.as_ref() == Some(&u.id)).count(),
                "stops": record.stops.iter().filter(|s| s.use_id.as_ref() == Some(&u.id)).count(),
            })
        })
        .collect();
    let mut result = cut("uses", entries, limit);
    // What the inventory was drawn from, and what it could not see.
    result["asset_sources"] = json!(record.coverage.asset_sources);
    Ok(result)
}
