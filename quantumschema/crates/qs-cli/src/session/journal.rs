//! The journal: every call the session accepted, in order
//! (`docs/assisted-assessment.md`, section 8).
//!
//! A run with an assistant is not the same twice, so the run is kept.
//! Replaying the journal on the same revision with the same engine gives
//! the same record: the record is then a function of the revision, the
//! engine, its tables and this file, and a third party can recompute it.
//! Refused calls are not kept: they changed nothing.

use super::Session;
use qs_model::Target;
use serde_json::{json, Map, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The journal's file, beside the record.
pub const JOURNAL_FILE: &str = "journal.jsonl";
/// Version of the journal's own layout.
const LAYOUT: u64 = 1;

fn append(path: &Path, line: &Value) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    writeln!(file, "{line}").map_err(|e| format!("cannot write {}: {e}", path.display()))
}

impl Session {
    /// The first line of a journal: what it is a journal of.
    fn journal_header(&self) -> Value {
        json!({
            "journal": LAYOUT,
            "tool": crate::TOOL_NAME,
            "version": env!("CARGO_PKG_VERSION"),
            "revision": self.record().system.revision,
            "target": self.target.algorithm,
            "also": self.target.also,
        })
    }

    /// Opens a session that writes to `out` and keeps its journal there.
    /// If a journal is already there, the session continues from it: its
    /// calls are made again, in order. A journal of another revision,
    /// target or engine version is refused, and so is one with a call
    /// that is no longer accepted; nothing is then changed on disk.
    pub fn resume(
        root: &Path,
        target: Target,
        name: Option<&str>,
        out: &Path,
    ) -> Result<Session, String> {
        let mut session = Session::open(root, target, name)?;
        session.write_to(out)?;
        let path: PathBuf = out.join(JOURNAL_FILE);
        let header = session.journal_header();
        match fs::read_to_string(&path) {
            Ok(text) => {
                let mut lines = text.lines().filter(|line| !line.trim().is_empty());
                let first: Value = lines
                    .next()
                    .and_then(|line| serde_json::from_str(line).ok())
                    .ok_or_else(|| {
                        format!(
                            "{} does not start with a journal's first line",
                            path.display()
                        )
                    })?;
                for field in ["journal", "tool", "version", "revision", "target", "also"] {
                    if first[field] != header[field] {
                        return Err(format!(
                            "{} was written for {field} {} and this session has {}. A journal repeats only on the revision, target and engine version it was written with; start a new one with another --out",
                            path.display(),
                            first[field],
                            header[field]
                        ));
                    }
                }
                for (index, line) in lines.enumerate() {
                    let entry: Value = serde_json::from_str(line)
                        .map_err(|e| format!("{} entry {}: {e}", path.display(), index + 1))?;
                    session.replay(&entry).map_err(|refusal| {
                        format!(
                            "{} entry {} is no longer accepted, so the journal does not repeat: {refusal}",
                            path.display(),
                            index + 1
                        )
                    })?;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(out)
                    .map_err(|e| format!("cannot create {}: {e}", out.display()))?;
                append(&path, &header)?;
            }
            Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
        }
        session.journal = Some(path);
        Ok(session)
    }

    fn replay(&mut self, entry: &Value) -> Result<(), String> {
        if let Some(client) = entry.get("client") {
            self.client = Some((
                client["name"].as_str().unwrap_or_default().to_string(),
                client["version"].as_str().unwrap_or_default().to_string(),
            ));
            return Ok(());
        }
        let tool = entry["tool"].as_str().ok_or("an entry names no tool")?;
        let none = Map::new();
        let arguments = entry["arguments"].as_object().unwrap_or(&none);
        self.call(tool, arguments).map(|_| ())
    }

    /// Keeps an accepted call. Without a journal, nothing is kept.
    pub(super) fn keep(&self, tool: &str, arguments: &Map<String, Value>) -> Result<(), String> {
        match &self.journal {
            None => Ok(()),
            Some(path) => append(path, &json!({ "tool": tool, "arguments": arguments })),
        }
    }

    /// Keeps who the assistant says it is.
    pub(super) fn keep_client(&self, name: &str, version: &str) -> Result<(), String> {
        match &self.journal {
            None => Ok(()),
            Some(path) => append(
                path,
                &json!({ "client": { "name": name, "version": version } }),
            ),
        }
    }
}
