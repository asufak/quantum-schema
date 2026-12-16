//! The rule of citation (`docs/assisted-assessment.md`, section 3).
//!
//! A fact names a file, lines and a quotation. It is refused unless the
//! file is in the ledger, the lines exist and were served in this
//! session, and the quotation is on them. The hash of the lines is then
//! computed here; an assistant never supplies one.
//!
//! This shows that the text is there. It does not show that the text
//! means what the assistant says: that stays an assertion for a person
//! to check, and nothing here can raise it.

use super::{args, Answer, Session, SessionTool};
use qs_ledger::MOST_CITED;
use qs_model::Location;
use serde_json::{json, Map, Value};

/// The properties of a citation, for a tool's schema.
pub(super) fn schema(what: &str) -> Value {
    json!({
        "type": "object",
        "description": format!("{what} Cite lines that read_file or search_text served in this session, and quote text that is on them."),
        "additionalProperties": false,
        "required": ["file", "line_start", "quote"],
        "properties": {
            "file": { "type": "string", "description": "Path from the root of the system." },
            "line_start": { "type": "integer", "minimum": 1, "description": "First cited line, counted from 1." },
            "line_end": { "type": "integer", "minimum": 1, "description": format!("Last cited line. Default: the first. At most {MOST_CITED} lines.") },
            "quote": { "type": "string", "description": "Text copied from the cited lines. Differences of white space are ignored; nothing else is." },
        },
    })
}

impl Session {
    /// Checks a citation and returns the place with the hash of its
    /// lines. `name` is the argument it was given as, for the refusal.
    pub(super) fn cite(&self, citation: &Value, name: &str) -> Result<Location, String> {
        let Some(fields) = citation.as_object() else {
            return Err(format!(
                "{name} must be a citation: an object with file, line_start and quote"
            ));
        };
        args::check_names(
            name,
            &json!({"file": 0, "line_start": 0, "line_end": 0, "quote": 0}),
            &["file", "line_start", "quote"],
            fields,
        )?;
        let file = args::text(fields, "file")?.unwrap_or_default();
        let most = u64::from(u32::MAX);
        let start = args::number(fields, "line_start", 1, most)?.unwrap_or(1) as u32;
        let end = args::number(fields, "line_end", 1, most)?.map_or(start, |n| n as u32);
        let quote = args::text(fields, "quote")?.unwrap_or_default();
        self.served
            .cite(&self.gathered.builder, file, start, end, quote, name)
    }
}

fn check_citation(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let location = session.cite(&Value::Object(arguments.clone()), "the citation")?;
    Ok(json!({
        "accepted": true,
        "location": location.display(),
        "text_sha256": location.text_sha256,
        "establishes": "That this text is on these lines of the pinned revision. Not what it means: that is for whoever states a fact about it, and for a person to check.",
    }))
}

pub(super) fn tools() -> Vec<SessionTool> {
    vec![SessionTool {
        name: "check_citation",
        description: "Says whether a citation would be accepted, without recording anything: the file is in the system, the lines were served in this session, and the quotation is on them. Every fact stated to this server needs such a citation. A refusal says which condition failed and, when the quotation is not there, what the lines do read.",
        properties: || {
            schema("")["properties"].clone()
        },
        required: &["file", "line_start", "quote"],
        reads_only: true,
        kept: false,
        run: check_citation,
    }]
}
