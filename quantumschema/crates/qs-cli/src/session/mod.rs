//! A session: an assessment carried out step by step by an assistant,
//! with the engine checking and recording what it states.
//!
//! The protocol is `docs/assisted-assessment.md`. The engine's own pass
//! runs first; the assistant then reads the system through the session
//! and states facts, each with a citation the session checks. Sizes
//! after the change, arithmetic and status stay with the engine.
//!
//! Every tool takes its arguments as a JSON object and answers with JSON
//! or with a refusal in words. A refusal changes nothing.

mod args;
mod citation;
mod facts;
mod journal;
pub use journal::JOURNAL_FILE;
mod packages;
mod reading;
mod served;
pub use served::{call_once, SESSION_INSTRUCTIONS};
mod steps;

use crate::{conclude, gather, Added, Gathered};
use qs_model::{Record, Target};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What a tool hands back, or why it refused.
pub type Answer = Result<Value, String>;

/// One tool of a session, as it is listed to a client.
pub struct SessionTool {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema of the arguments' properties.
    pub properties: fn() -> Value,
    pub required: &'static [&'static str],
    /// True when the tool only reads: it adds no fact to the record. A
    /// tool that serves lines still counts them in the ledger.
    pub reads_only: bool,
    /// True when an accepted call changes what the record will hold,
    /// facts or ledger, and so belongs in the journal.
    pub kept: bool,
    run: fn(&mut Session, &Map<String, Value>) -> Answer,
}

pub struct Session {
    gathered: Gathered,
    target: Target,
    added: Added,
    /// What was served of each file.
    served: qs_ledger::Reading,
    /// The packages the system depends on directly.
    direct: Vec<packages::Direct>,
    /// What the assistant said of packages the table does not know.
    classified: BTreeMap<String, packages::Classified>,
    /// Stops recorded at a site, by the stop's id: the path from that
    /// site was not followed.
    stopped_at: BTreeMap<String, String>,
    /// Sites at which the assistant found no limit, with what it searched.
    no_limit: BTreeMap<String, String>,
    /// The assistant's name and version, as its client gave them. A
    /// label for people: nothing is decided by it.
    client: Option<(String, String)>,
    /// Where `finish` writes the record and the documents, if anywhere.
    out: Option<PathBuf>,
    /// Where accepted calls are kept, if they are.
    journal: Option<PathBuf>,
}

impl Session {
    /// Reads the system at `root` with the engine's own pass and opens a
    /// session on it.
    pub fn open(root: &Path, target: Target, name: Option<&str>) -> Result<Session, String> {
        let mut session = Session {
            gathered: gather(root, name)?,
            target,
            added: Added::default(),
            served: qs_ledger::Reading::default(),
            direct: Vec::new(),
            classified: BTreeMap::new(),
            stopped_at: BTreeMap::new(),
            no_limit: BTreeMap::new(),
            client: None,
            out: None,
            journal: None,
        };
        session.direct = packages::direct_packages(&session);
        Ok(session)
    }

    /// Sets where `finish` writes. The directory must be outside the
    /// examined system: the engine writes nothing into what it examines.
    pub fn write_to(&mut self, out: &Path) -> Result<(), String> {
        crate::refuse_inside(&self.gathered.root, out)?;
        self.out = Some(out.to_path_buf());
        Ok(())
    }

    /// Notes who the assistant says it is, for the coverage statement.
    pub fn set_client(&mut self, name: &str, version: &str) {
        let client = Some((name.trim().to_string(), version.trim().to_string()));
        if self.client != client {
            self.client = client;
            // A label only; a journal that cannot take it loses nothing
            // the record's facts rest on.
            let _ = self.keep_client(name.trim(), version.trim());
        }
    }

    /// The tools, in the order a client is shown them.
    pub fn tools() -> Vec<SessionTool> {
        let mut tools = steps::tools();
        tools.extend(reading::tools());
        tools.extend(citation::tools());
        tools.extend(packages::tools());
        tools.extend(facts::tools());
        tools
    }

    /// Runs a tool. An argument the tool does not know is refused, and so
    /// is a missing one: a call that was half understood must not look
    /// like an answer.
    pub fn call(&mut self, name: &str, arguments: &Map<String, Value>) -> Answer {
        let tools = Session::tools();
        let Some(tool) = tools.iter().find(|tool| tool.name == name) else {
            return Err(format!("no tool named {name}"));
        };
        args::check_names(tool.name, &(tool.properties)(), tool.required, arguments)?;
        let answer = (tool.run)(self, arguments)?;
        if tool.kept {
            self.keep(name, arguments).map_err(|error| {
                format!("the call was accepted in this session but could not be kept in the journal, so the run will not repeat: {error}")
            })?;
        }
        Ok(answer)
    }

    /// Records a stop stated in the session and returns its id. The
    /// numbers follow the engine's own stops.
    fn add_stop(
        &mut self,
        reason: qs_model::StopReason,
        location: Option<qs_model::Location>,
        use_id: Option<String>,
        note: String,
    ) -> String {
        let id = format!(
            "T-{}",
            self.gathered.inventory.stops.len() + self.added.stops.len() + 1
        );
        self.added.stops.push(qs_model::Stop {
            id: id.clone(),
            use_id,
            location,
            reason,
            note,
            origin: qs_model::Origin::Assistant,
        });
        id
    }

    /// The record as it stands: the engine's findings and whatever has
    /// been stated so far, computed together.
    pub fn record(&self) -> Record {
        conclude(&self.gathered, self.target.clone(), &self.composed())
    }

    /// What the session adds to the engine's reading, as it goes into
    /// the record.
    fn composed(&self) -> Added {
        let mut added = self.added.clone();
        for site in &mut added.sites {
            if let (Some(searched), Some(basis)) = (self.no_limit.get(&site.id), &mut site.basis) {
                basis.push_str(&format!(
                    ". The assistant found no limit here; it searched: {}",
                    searched.trim_end_matches('.')
                ));
            }
        }
        let (name, version) = match &self.client {
            Some((name, version)) if !name.is_empty() => (
                format!("assistant ({name})"),
                if version.is_empty() {
                    "not given".to_string()
                } else {
                    version.clone()
                },
            ),
            _ => ("assistant (not named)".to_string(), "not given".to_string()),
        };
        let stated = added.uses.len() + added.sites.len() + added.constraints.len();
        added.tool = Some(qs_model::ToolEntry {
            name,
            version,
            blind_spots: vec![
                format!(
                    "An AI assistant stated {stated} facts ({} uses, {} sites, {} limits) and {} stops. The engine checked that the text each cites is on lines it had served; what those lines mean was checked by nobody",
                    added.uses.len(),
                    added.sites.len(),
                    added.constraints.len(),
                    added.stops.len()
                ),
                "A second run with an assistant may state different facts. The journal beside the record repeats this run, not another".to_string(),
                "Lines were served to the assistant; that does not show they were understood".to_string(),
                "Packages set aside as not performing cryptography were set aside on the assistant's reason alone".to_string(),
                "The size of an object today is the assistant's statement wherever a site says so; the size after the change is always the engine's".to_string(),
            ],
            miss_rate: None,
        });
        let qs_ledger::ServedCounts {
            files_in_full: full,
            files_in_part: part,
            lines,
            files_searched_only: searched,
        } = self.served.counts();
        added.notes.push((
            "Source code".to_string(),
            format!(
                "Files of any kind served to an assistant through the engine: {full} in full, {part} in part, {lines} lines in all; {searched} more were searched and no line of them was served"
            ),
        ));
        if let Some(note) = self.packages_note() {
            added.notes.push(("Dependencies".to_string(), note));
        }
        added
    }
}
