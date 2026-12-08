//! `quantumschema render`: the documents, from the record and the decisions.

use crate::RECORD_FILE;
use qs_model::{validate, Record};
use qs_report::{blank_decisions, render_all, Decisions};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub use qs_report::DECISIONS_FILE;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// True when there was no decisions file and a blank one was written.
    pub created_decisions: bool,
    pub documents: Vec<PathBuf>,
}

/// Renders the documents in `dir` from its record and decisions file.
///
/// The record is read and never changed. The decisions file is written
/// only when there is none, and then with nothing decided: a file a
/// person has filled in is never overwritten.
pub fn render_dir(dir: &Path) -> Result<Rendered, String> {
    let record_path = dir.join(RECORD_FILE);
    let text = fs::read_to_string(&record_path)
        .map_err(|e| format!("cannot read {}: {e}", record_path.display()))?;
    let record: Record = serde_json::from_str(&text).map_err(|e| {
        format!(
            "{} does not match the record format: {e}",
            record_path.display()
        )
    })?;
    let problems = validate(&record);
    if !problems.is_empty() {
        return Err(format!(
            "{} is not a valid record; nothing is rendered from it: {}",
            record_path.display(),
            problems.join("; ")
        ));
    }

    let decisions_path = dir.join(DECISIONS_FILE);
    // create_new fails if the file exists, so an existing file cannot be
    // replaced even if it appears between a check and the write.
    let created_decisions = match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&decisions_path)
    {
        Ok(mut file) => {
            file.write_all(blank_decisions(&record).as_bytes())
                .map_err(|e| format!("cannot write {}: {e}", decisions_path.display()))?;
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
        Err(e) => return Err(format!("cannot create {}: {e}", decisions_path.display())),
    };
    let text = fs::read_to_string(&decisions_path)
        .map_err(|e| format!("cannot read {}: {e}", decisions_path.display()))?;
    let decisions = Decisions::parse(&text)?;

    let rendered = render_all(&record, &decisions).map_err(|problems| {
        format!(
            "{} does not fit {}: {}. If the system was assessed again, keep the old decisions file under another name and carry the decisions over",
            decisions_path.display(),
            record_path.display(),
            problems.join("; ")
        )
    })?;
    let mut documents = Vec::new();
    for (name, text) in rendered {
        let path = dir.join(name);
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        documents.push(path);
    }
    Ok(Rendered {
        created_decisions,
        documents,
    })
}
