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
mod packages;
mod reading;

use crate::{conclude, gather, Added, Gathered};
use qs_model::{Record, Target};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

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
    run: fn(&mut Session, &Map<String, Value>) -> Answer,
}

pub struct Session {
    gathered: Gathered,
    target: Target,
    added: Added,
    /// What was served of each file.
    served: BTreeMap<String, reading::Served>,
    /// The packages the system depends on directly.
    direct: Vec<packages::Direct>,
    /// What the assistant said of packages the table does not know.
    classified: BTreeMap<String, packages::Classified>,
    /// Stops recorded at a site, by the stop's id: the path from that
    /// site was not followed.
    stopped_at: BTreeMap<String, String>,
    /// Sites at which the assistant found no limit, with what it searched.
    no_limit: BTreeMap<String, String>,
}

impl Session {
    /// Reads the system at `root` with the engine's own pass and opens a
    /// session on it.
    pub fn open(root: &Path, target: Target, name: Option<&str>) -> Result<Session, String> {
        let mut session = Session {
            gathered: gather(root, name)?,
            target,
            added: Added::default(),
            served: BTreeMap::new(),
            direct: Vec::new(),
            classified: BTreeMap::new(),
            stopped_at: BTreeMap::new(),
            no_limit: BTreeMap::new(),
        };
        session.direct = packages::direct_packages(&session);
        Ok(session)
    }

    /// The tools, in the order a client is shown them.
    pub fn tools() -> Vec<SessionTool> {
        let mut tools = reading::tools();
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
        (tool.run)(self, arguments)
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
        added
    }
}
