//! Where the system's own Rust source names the cryptographic packages it
//! depends on directly.

use crate::Inventory;
use qs_ledger::{locate, LedgerBuilder};
use qs_model::{Examined, Location, Stop, StopReason};
use qs_rust::ParsedFile;
use std::collections::{BTreeMap, BTreeSet};

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SourceSummary {
    pub files_searched: u64,
    pub files_not_parsed: u64,
    pub references: u64,
    pub opaque_macros: u64,
    pub files_with_opaque_macros: u64,
    pub glob_imports: u64,
}

/// One parsed source file, kept for the detectors.
pub struct SourceFile {
    pub bytes: Vec<u8>,
    pub parsed: ParsedFile,
    /// Lines inside test functions and test modules.
    pub test_ranges: Vec<(u32, u32)>,
}

/// True for files that hold only tests, benchmarks or examples.
pub fn is_test_path(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or(path);
    ["tests", "benches", "examples"].contains(&first) || path.contains("/tests/")
}

/// Every Rust file that parsed, by path, and what the system's source may
/// name: each directly used cryptographic crate with the index of its use.
#[derive(Default)]
pub struct Sources {
    pub files: BTreeMap<String, SourceFile>,
    pub watched: BTreeSet<String>,
    pub use_of_crate: BTreeMap<String, usize>,
}

impl Sources {
    /// True when a line is test code: the detectors do not take limits or
    /// sites from it.
    pub fn is_test_code(&self, path: &str, line: u32) -> bool {
        is_test_path(path)
            || self.files.get(path).is_some_and(|file| {
                file.test_ranges
                    .iter()
                    .any(|(start, end)| *start <= line && line <= *end)
            })
    }

    /// A location for lines of a parsed file, with a hash of those lines.
    pub fn locate(&self, path: &str, start: u32, end: u32) -> Option<Location> {
        locate(path, &self.files.get(path)?.bytes, start, end)
    }
}

/// Parses every `.rs` file inside the boundary and adds each reference to a
/// directly used cryptographic package to that package's use.
///
/// Only direct dependencies are watched: Rust source can name a package
/// only if the manifest lists it, and the lock file says which version
/// that is. A file that does not parse becomes a stop and stays not
/// examined; nothing is guessed about it.
pub fn find_source_references(
    builder: &mut LedgerBuilder,
    inventory: &mut Inventory,
) -> (SourceSummary, Sources) {
    let mut summary = SourceSummary::default();
    let by_ident: BTreeMap<String, usize> = inventory.direct.iter().cloned().collect();
    let watched: BTreeSet<String> = by_ident.keys().cloned().collect();
    let mut found: BTreeMap<usize, BTreeSet<(String, u32)>> = BTreeMap::new();
    let mut files: BTreeMap<String, SourceFile> = BTreeMap::new();

    for path in builder.paths().into_iter().filter(|p| p.ends_with(".rs")) {
        let Ok(bytes) = builder.read(&path) else {
            continue;
        };
        let parsed = std::str::from_utf8(&bytes)
            .map_err(|e| e.to_string())
            .and_then(ParsedFile::parse);
        match parsed {
            Ok(parsed) => {
                let file = parsed.references(&watched);
                builder.mark(&path, Examined::Searched, None);
                summary.files_searched += 1;
                summary.opaque_macros += file.opaque_macros.len() as u64;
                summary.files_with_opaque_macros += u64::from(!file.opaque_macros.is_empty());
                summary.glob_imports += file.glob_imports.len() as u64;
                let lines = file
                    .imports
                    .iter()
                    .map(|i| (i.path.as_str(), i.line))
                    .chain(file.references.iter().map(|r| (r.path.as_str(), r.line)));
                for (full_path, line) in lines {
                    let krate = full_path.split("::").next().unwrap_or(full_path);
                    if let Some(&index) = by_ident.get(krate) {
                        if found.entry(index).or_default().insert((path.clone(), line)) {
                            summary.references += 1;
                        }
                    }
                }
                let test_ranges = parsed.test_ranges();
                files.insert(
                    path,
                    SourceFile {
                        bytes,
                        parsed,
                        test_ranges,
                    },
                );
            }
            Err(error) => {
                summary.files_not_parsed += 1;
                let note =
                    format!("{path} could not be parsed as Rust ({error}); it was not examined");
                builder.mark(&path, Examined::NotExamined, Some(&note));
                inventory.stops.push(Stop {
                    id: format!("T-{}", inventory.stops.len() + 1),
                    use_id: None,
                    location: None,
                    reason: StopReason::UnsupportedForm,
                    note,
                    origin: Default::default(),
                });
            }
        }
    }

    for (index, places) in found {
        let located: Vec<Location> = places
            .iter()
            .filter_map(|(path, line)| locate(path, &files[path].bytes, *line, *line))
            .collect();
        inventory.uses[index].locations.extend(located);
    }
    (
        summary,
        Sources {
            files,
            watched,
            use_of_crate: by_ident,
        },
    )
}
