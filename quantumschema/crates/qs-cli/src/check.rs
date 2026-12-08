//! `quantumschema check`: is a record well-formed and does it add up?

use qs_model::{validate, Record};
use std::fs;
use std::path::Path;

/// Name of the record file inside an output directory.
pub const RECORD_FILE: &str = "record.json";

/// Reads and validates the record in `dir`.
///
/// `Ok(problems)` lists what is wrong with a record that could be read;
/// an empty list means it is valid. `Err` means it could not be read at all.
pub fn check_dir(dir: &Path) -> Result<Vec<String>, String> {
    let path = dir.join(RECORD_FILE);
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let record: Record = serde_json::from_str(&text)
        .map_err(|e| format!("{} does not match the record format: {e}", path.display()))?;
    Ok(validate(&record))
}

/// Reads the record in `dir` for a command that only presents it. A
/// record that does not validate is refused: nothing is presented from a
/// record that does not add up.
pub fn read_record(dir: &Path) -> Result<Record, String> {
    let path = dir.join(RECORD_FILE);
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let record: Record = serde_json::from_str(&text)
        .map_err(|e| format!("{} does not match the record format: {e}", path.display()))?;
    let problems = validate(&record);
    if problems.is_empty() {
        Ok(record)
    } else {
        Err(format!(
            "{} is not a valid record; nothing is served from it: {}",
            path.display(),
            problems.join("; ")
        ))
    }
}
