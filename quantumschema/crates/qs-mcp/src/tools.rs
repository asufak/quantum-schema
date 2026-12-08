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
    }]
}

fn record_summary(record: &Record, _: &Map<String, Value>) -> Outcome {
    Ok(json!({
        "system": record.system,
        "target": record.target,
        "method": record.method,
        "tool": record.tool,
        "static_only": record.static_only,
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
