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

use super::reading::lines_of;
use super::{args, Answer, Session, SessionTool};
use qs_ledger::locate;
use qs_model::Location;
use serde_json::{json, Map, Value};

/// Most lines one citation may span: enough for a function's signature
/// and body, too few to cite a file in place of reading it.
pub(super) const MOST_CITED: u32 = 40;
/// Fewest characters of a quotation, white space apart.
const SHORTEST_QUOTE: usize = 3;

/// Runs of white space as one space, ends trimmed: a quotation is not
/// refused for how it was wrapped or indented.
fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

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
    /// True when the session has shown this line.
    fn was_served(&self, path: &str, line: u32) -> bool {
        self.served
            .get(path)
            .is_some_and(|served| served.lines.contains(&line))
    }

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
        let quote = plain(args::text(fields, "quote")?.unwrap_or_default());
        if end < start {
            return Err(format!(
                "{name}: line_end {end} is before line_start {start}"
            ));
        }
        if end - start >= MOST_CITED {
            return Err(format!(
                "{name}: {} lines are cited; a citation spans at most {MOST_CITED}. Cite the lines that carry the fact",
                end - start + 1
            ));
        }
        if quote.chars().filter(|c| !c.is_whitespace()).count() < SHORTEST_QUOTE {
            return Err(format!(
                "{name}: the quotation must have at least {SHORTEST_QUOTE} characters"
            ));
        }
        let text = self.text_of(file)?;
        let lines = lines_of(&text);
        if end as usize > lines.len() {
            return Err(format!(
                "{name}: {file} has {} lines; lines {start} to {end} were cited",
                lines.len()
            ));
        }
        let unseen: Vec<String> = (start..=end)
            .filter(|line| !self.was_served(file, *line))
            .map(|line| line.to_string())
            .collect();
        if !unseen.is_empty() {
            return Err(format!(
                "{name}: this session has not served {file} line {}. Read the lines with read_file, then state the fact",
                unseen.join(", ")
            ));
        }
        let cited = plain(&lines[(start - 1) as usize..end as usize].join("\n"));
        if !cited.contains(&quote) {
            return Err(format!(
                "{name}: the quotation is not on {file} lines {start} to {end}. Those lines read: {cited}"
            ));
        }
        locate(file, text.as_bytes(), start, end)
            .ok_or_else(|| format!("{name}: {file} lines {start} to {end} could not be hashed"))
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
