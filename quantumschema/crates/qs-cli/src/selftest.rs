//! `quantumschema selftest`: how much does the engine miss on this system?
//!
//! The system's files are copied to a temporary directory, the planted
//! cases are added to the copy, and the copy is assessed. The system
//! itself is only read. Nothing in the copy is built or run, and the copy
//! is removed afterwards.

use crate::{assess, plants, Expect, Plant};
use qs_data::{known_types, KnownType};
use qs_ledger::LedgerBuilder;
use qs_model::{Action, Built, MissRate, Record, Target};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantResult {
    pub name: &'static str,
    pub what: &'static str,
    pub location: String,
    pub found: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfTest {
    pub results: Vec<PlantResult>,
    /// Cases that could not be planted in this system, with the reason.
    pub not_planted: Vec<String>,
}

impl SelfTest {
    pub fn missed(&self) -> Vec<&PlantResult> {
        self.results.iter().filter(|r| !r.found).collect()
    }

    /// The miss rate for the coverage statement. Always self-graded: the
    /// cases were written by the authors of the detectors.
    pub fn miss_rate(&self) -> MissRate {
        MissRate {
            planted: self.results.len() as u32,
            missed: self.missed().len() as u32,
            self_graded: true,
        }
    }
}

/// Puts the measured miss rate, and what was missed, into the record's
/// coverage statement.
pub fn record_selftest(record: &mut Record, test: &SelfTest) {
    let Some(tool) = record.coverage.tools.first_mut() else {
        return;
    };
    tool.miss_rate = Some(test.miss_rate());
    let missed: Vec<&str> = test.missed().iter().map(|r| r.what).collect();
    if !missed.is_empty() {
        tool.blind_spots.push(format!(
            "Missed in the self-test on this system ({} of {} planted cases): {}",
            missed.len(),
            test.results.len(),
            missed.join("; ")
        ));
    }
    for reason in &test.not_planted {
        tool.blind_spots
            .push(format!("Not planted in the self-test: {reason}"));
    }
}

/// A row of the known-types table for a library this system uses, so that
/// the planted parse is one the engine watches for here.
fn library_row(record: &Record) -> Option<&'static KnownType> {
    // A row the engine already matched in this system, if there is one.
    let matched = record
        .sites
        .iter()
        .filter(|s| s.action == Action::Parse)
        .flat_map(|s| record.constraints.iter().filter(move |c| c.site == s.id))
        .find_map(|c| known_types().by_row_id(c.table_row.as_deref()?));
    matched.or_else(|| {
        known_types().types.iter().find(|row| {
            record.uses.iter().any(|u| {
                u.package.name.replace('-', "_") == row.krate
                    && u.package.built != Built::NotBuilt
                    && !u.locations.is_empty()
            })
        })
    })
}

/// Whether the record of the copy holds what a planted case expects.
fn found(record: &Record, plant: &Plant) -> bool {
    let line = plant.line();
    let covers =
        |file: &str, start: u32, end: u32| file == plant.file && start <= line && line <= end;
    let sites: Vec<&str> = record
        .sites
        .iter()
        .filter(|s| covers(&s.location.file, s.location.line_start, s.location.line_end))
        .map(|s| s.id.as_str())
        .collect();
    match plant.expect {
        Expect::Site => !sites.is_empty(),
        Expect::Finding => record
            .findings
            .iter()
            .any(|f| sites.contains(&f.site.as_str())),
        Expect::Lead => record
            .leads
            .iter()
            .any(|l| covers(&l.location.file, l.location.line_start, l.location.line_end)),
    }
}

/// Removes the copy when the self-test ends, however it ends.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write_file(root: &Path, relative: &str, bytes: &[u8]) -> Result<(), String> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    fs::write(&path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Plants the cases in a copy of the system at `root` and reports which
/// of them the engine found. `record` is the record of the system itself.
pub fn selftest(root: &Path, record: &Record, target: Target) -> Result<SelfTest, String> {
    selftest_in(root, record, target, &std::env::temp_dir())
}

/// As [`selftest`], with the directory the copy is made in.
pub fn selftest_in(
    root: &Path,
    record: &Record,
    target: Target,
    scratch: &Path,
) -> Result<SelfTest, String> {
    static RUNS: AtomicU32 = AtomicU32::new(0);
    let run = RUNS.fetch_add(1, Ordering::Relaxed);
    let root_abs = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    let temp = scratch
        .canonicalize()
        .map_err(|e| format!("{}: {e}", scratch.display()))?;
    if temp.starts_with(&root_abs) {
        return Err(format!(
            "the temporary directory {} is inside the system being examined; the self-test would write into it",
            temp.display()
        ));
    }
    // A name no other run has, and a directory that must not exist yet:
    // the copy never lands on top of something else.
    let path = temp.join(format!(
        "quantumschema-selftest-{}-{run}",
        std::process::id()
    ));
    fs::create_dir(&path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let copy = Copy(path);

    let builder = LedgerBuilder::scan(root).map_err(|e| format!("{}: {e}", root.display()))?;
    for path in builder.paths() {
        let bytes = builder
            .read(&path)
            .map_err(|e| format!("cannot read {path}: {e}"))?;
        write_file(&copy.0, &path, &bytes)?;
    }

    let row = library_row(record);
    let mut not_planted = Vec::new();
    if row.is_none() {
        not_planted.push(
            "The six cases that need a library parse (two parses, four traced fields): the system uses no library that the known-types table has a row for".to_string(),
        );
    }
    let planted = plants(row);
    for plant in &planted {
        if builder.paths().contains(&plant.file) {
            return Err(format!(
                "the system already has a file named {}; the self-test will not replace it",
                plant.file
            ));
        }
        write_file(&copy.0, &plant.file, plant.content.as_bytes())?;
    }

    let copy_record = assess(&copy.0, target)?;
    let results = planted
        .iter()
        .map(|plant| PlantResult {
            name: plant.name,
            what: plant.what,
            location: format!("{}:{}", plant.file, plant.line()),
            found: found(&copy_record, plant),
        })
        .collect();
    Ok(SelfTest {
        results,
        not_planted,
    })
}
