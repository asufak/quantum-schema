//! The state of one assessment.
//!
//! Everything recorded is an entry: what kind it is, which stage and
//! use it belongs to, its fields, the lines it cites and who decided or
//! reported it. Nothing is ever removed; an entry that is withdrawn or
//! replaced stays, marked as gone.
//!
//! The state is one file in a directory outside the examined system.

use crate::method::{kind, FORMER_NAME, METHOD};
use qs_ledger::{git_revision_above, sha256_hex, LedgerBuilder, Reading, SavedFile};
use qs_model::Location;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub const STATE_FILE: &str = "assessment.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub stage: u8,
    /// The use it belongs to. Absent for the system's own entries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_id: Option<String>,
    pub fields: Map<String, Value>,
    /// The lines cited, each with the hash the server computed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<Location>,
    /// The person who made the decision, as told to the assistant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<String>,
    /// The person who reported it, as told to the assistant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported_by: Option<String>,
    /// What the server worked out for the entry: sizes, margin, status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computed: Option<Value>,
    /// Why the entry no longer stands, when it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gone: Option<String>,
}

impl Entry {
    pub fn live(&self) -> bool {
        self.gone.is_none()
    }

    /// A text field; empty when it was not given.
    pub fn text(&self, name: &str) -> &str {
        self.fields.get(name).and_then(Value::as_str).unwrap_or("")
    }

    pub fn number(&self, name: &str) -> Option<u64> {
        self.fields.get(name).and_then(Value::as_u64)
    }

    pub fn is(&self, name: &str, value: &str) -> bool {
        self.text(name) == value
    }

    /// How well the entry is supported, in the words of method 4.1.
    pub fn evidence(&self) -> String {
        if let Some(name) = &self.decided_by {
            return format!("decision of {name}, as told to the assistant");
        }
        if self.kind == "working_assumption" {
            return "assumption: not a decision".to_string();
        }
        if let Some(name) = &self.reported_by {
            return format!("E3, not located: as reported by {name} to the assistant");
        }
        if self.cites.is_empty() {
            "E3, not located: stated by the assistant with no lines cited".to_string()
        } else {
            "text E1; meaning E3, located: a person can check it by reading the cited lines"
                .to_string()
        }
    }

    /// True when a person can check the entry by reading cited lines.
    pub fn located(&self) -> bool {
        !self.cites.is_empty() && self.reported_by.is_none()
    }
}

/// The assistant's statement that it has finished a stage for a use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declared {
    pub stage: u8,
    pub use_id: String,
}

/// A sign-off, made by a person with the command and never by a tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignOff {
    pub stage: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rollout_step: Option<String>,
    pub role: String,
    pub name: String,
    pub on: String,
    /// True once something was recorded in the stage after the signing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServedLines {
    pub path: String,
    pub ranges: Vec<(u32, u32)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub searched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub method: String,
    /// The commit the files were at, when they are in a git work tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// A hash over the path and hash of every file inside the boundary.
    pub boundary_sha256: String,
    pub files: u64,
    #[serde(default)]
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub declared: Vec<Declared>,
    #[serde(default)]
    pub signed: Vec<SignOff>,
    #[serde(default)]
    pub served: Vec<ServedLines>,
    /// Who the client said it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(default)]
    pub counter: u64,
}

impl Assessment {
    pub fn live(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|entry| entry.live())
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Live entries of a kind that belong to this use, or to the system
    /// when no use is named.
    pub fn of<'a>(
        &'a self,
        kind: &'a str,
        use_id: Option<&'a str>,
    ) -> impl Iterator<Item = &'a Entry> {
        self.live()
            .filter(move |entry| entry.kind == kind && entry.use_id.as_deref() == use_id)
    }

    pub fn of_kind<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Entry> {
        self.live().filter(move |entry| entry.kind == kind)
    }

    pub fn has(&self, kind: &str, use_id: Option<&str>) -> bool {
        self.of(kind, use_id).next().is_some()
    }

    pub fn uses(&self) -> impl Iterator<Item = &Entry> {
        self.live().filter(|entry| entry.kind == "use")
    }

    pub fn a_use(&self, id: &str) -> Option<&Entry> {
        self.uses().find(|entry| entry.id == id)
    }

    /// The class of a use: the one a person gave in stage 4, and until
    /// then the provisional one of the inventory.
    pub fn class_of(&self, use_id: &str) -> &str {
        let priority = self
            .live()
            .find(|entry| entry.kind == "priority" && entry.use_id.as_deref() == Some(use_id));
        if let Some(priority) = priority {
            return priority.text("class");
        }
        self.a_use(use_id)
            .map_or("", |entry| entry.text("provisional_class"))
    }

    /// True for a use the method takes through stages 3 to 9: classes A,
    /// B and C. Class D is checked against policy and not traced.
    pub fn is_traced(&self, use_id: &str) -> bool {
        self.class_of(use_id) != "D"
    }

    pub fn is_declared(&self, stage: u8, use_id: &str) -> bool {
        self.declared
            .iter()
            .any(|declared| declared.stage == stage && declared.use_id == use_id)
    }
}

/// An assessment at work: its state, the files of the system and the
/// account of what was served of them.
pub struct Work {
    pub state: Assessment,
    pub builder: LedgerBuilder,
    pub reading: Reading,
    out: Option<PathBuf>,
    /// The state file as this process last read or wrote it.
    on_disk: Option<String>,
}

fn saved(state: &Assessment) -> Vec<SavedFile> {
    state
        .served
        .iter()
        .map(|served| SavedFile {
            path: served.path.clone(),
            ranges: served.ranges.clone(),
            searched: served.searched,
        })
        .collect()
}

fn boundary_hash(builder: &LedgerBuilder) -> (String, u64) {
    let ledger = builder.snapshot();
    let mut all = String::new();
    for file in &ledger.files {
        all.push_str(&file.path);
        all.push('\0');
        all.push_str(&file.sha256);
        all.push('\n');
    }
    (sha256_hex(all.as_bytes()), ledger.files.len() as u64)
}

impl Work {
    /// Opens the assessment of the system at `root`. With `out`, the
    /// state is kept in that directory and taken up again if it is
    /// there. Refused when the files are not those the kept assessment
    /// was made on.
    pub fn open(root: &Path, out: Option<&Path>) -> Result<Work, String> {
        let mut builder =
            LedgerBuilder::scan(root).map_err(|e| format!("{}: {e}", root.display()))?;
        let (boundary_sha256, files) = boundary_hash(&builder);
        let kept = out
            .map(|out| out.join(STATE_FILE))
            .filter(|file| file.exists());
        let Some(kept) = kept else {
            let state = Assessment {
                method: METHOD.to_string(),
                revision: git_revision_above(root).map(|(commit, _)| commit),
                boundary_sha256,
                files,
                entries: Vec::new(),
                declared: Vec::new(),
                signed: Vec::new(),
                served: Vec::new(),
                client: None,
                counter: 0,
            };
            return Ok(Work {
                state,
                builder,
                reading: Reading::default(),
                out: out.map(Path::to_path_buf),
                on_disk: None,
            });
        };
        let text =
            std::fs::read_to_string(&kept).map_err(|e| format!("{}: {e}", kept.display()))?;
        let mut state: Assessment = serde_json::from_str(&text).map_err(|e| {
            format!(
                "{} is not an assessment this version reads: {e}",
                kept.display()
            )
        })?;
        if state.method == FORMER_NAME {
            state.method = METHOD.to_string();
        }
        if state.method != METHOD {
            return Err(format!(
                "{} was made with {}; this server holds {METHOD}",
                kept.display(),
                state.method
            ));
        }
        if state.boundary_sha256 != boundary_sha256 {
            return Err(format!(
                "the files of {} are not those the assessment in {} was made on: its citations would no longer be checked against what it read. Assess the changed system in a new output directory (method, stage 9: re-analysis is done on the new revision)",
                root.display(),
                kept.display()
            ));
        }
        let reading = Reading::restore(&mut builder, &saved(&state));
        Ok(Work {
            state,
            builder,
            reading,
            out: out.map(Path::to_path_buf),
            on_disk: Some(text),
        })
    }

    /// Takes up what another process wrote since this one last did: a
    /// person signs with the command while the server runs, and the
    /// server must not write its older state over the signature.
    pub fn refresh(&mut self) -> Result<(), String> {
        let Some(file) = self.out.as_ref().map(|out| out.join(STATE_FILE)) else {
            return Ok(());
        };
        if !file.exists() {
            return Ok(());
        }
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        if self.on_disk.as_ref() == Some(&text) {
            return Ok(());
        }
        let state: Assessment =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        if state.boundary_sha256 != self.state.boundary_sha256 {
            return Err(format!(
                "{} now holds an assessment of other files; start the server again",
                file.display()
            ));
        }
        self.reading = Reading::restore(&mut self.builder, &saved(&state));
        self.state = state;
        self.on_disk = Some(text);
        Ok(())
    }

    /// Writes the state, whole, beside the old one and then in its place.
    pub fn save(&mut self) -> Result<(), String> {
        let Some(out) = self.out.clone() else {
            return Ok(());
        };
        self.state.served = self
            .reading
            .saved()
            .into_iter()
            .map(|saved| ServedLines {
                path: saved.path,
                ranges: saved.ranges,
                searched: saved.searched,
            })
            .collect();
        std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let text = serde_json::to_string_pretty(&self.state).map_err(|e| e.to_string())? + "\n";
        if self.on_disk.as_ref() == Some(&text) {
            return Ok(());
        }
        let partial = out.join(format!("{STATE_FILE}.partial"));
        std::fs::write(&partial, &text).map_err(|e| format!("{}: {e}", partial.display()))?;
        std::fs::rename(&partial, out.join(STATE_FILE)).map_err(|e| e.to_string())?;
        self.on_disk = Some(text);
        Ok(())
    }

    pub fn out(&self) -> Option<&Path> {
        self.out.as_deref()
    }
}

/// The stage a kind of entry belongs to; a question belongs to the
/// stage of what it asks about.
pub(crate) fn stage_of(kind_name: &str, about: Option<&str>) -> u8 {
    let asked = about.and_then(kind).map(|kind| kind.stage);
    asked.unwrap_or_else(|| kind(kind_name).map_or(0, |kind| kind.stage))
}
