//! `quantumschema assess`: examine a system and write its record.

use crate::{
    detect_fixed_size_parses, find_source_references, inventory_dependencies, SourceSummary,
    RECORD_FILE,
};
use qs_data::{classical_sizes, default_limits, known_types, pq_sizes};
use qs_ledger::{git_revision, sha256_hex, LedgerBuilder};
use qs_model::{
    impact_class_names, AssetSource, ClassState, Completeness, Coverage, DataTables,
    ImpactClassEntry, Method, Record, RevisionKind, SourceState, StatusCounts, System, Target,
    Tool, ToolEntry, SCHEMA_VERSION,
};
use std::fs;
use std::path::{Path, PathBuf};

/// Name under which the engine records itself.
pub const TOOL_NAME: &str = "quantumschema";
/// The PQ-Trace version this engine implements.
pub const METHOD_VERSION: &str = "0.4";

/// The asset sources of PQ-Trace stage 2, in the order the method lists them.
pub const ASSET_SOURCES: &[&str] = &[
    "Dependencies",
    "Source code",
    "Documentation and deployment guides",
    "Build and delivery pipeline",
    "Configuration",
    "Certificates and keys",
    "Protocols and formats",
    "Observed network traffic and active probing",
    "Run-time and audit logs",
    "Hardware and managed services",
    "Operational technology and firmware-update paths",
    "Binaries without source",
    "Suppliers",
    "Stored data",
];

/// Examines the system at `root` and returns its record.
pub fn assess(root: &Path, target: Target) -> Result<Record, String> {
    let mut builder =
        LedgerBuilder::scan(root).map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    let mut inventory = inventory_dependencies(&mut builder);
    let (source, sources) = find_source_references(&mut builder, &mut inventory);
    detect_fixed_size_parses(&sources, &mut inventory);
    crate::detect_length_leads(&sources, &mut inventory);
    let code_limits = crate::detect_code_limits(&sources, &mut inventory);
    let settings = crate::detect_config_limits(&mut builder, &mut inventory, &code_limits);
    let _sql = crate::detect_sql_sites(&sources, &mut builder, &mut inventory);
    crate::detect_url_sites(&sources, &mut inventory);

    let ledger = builder.finish();
    let incidental_count = inventory.incidental.len() as u64;
    let system = describe_system(root, &ledger);

    let impact_classes = impact_class_names()
        .into_iter()
        .map(|class| ImpactClassEntry {
            class,
            state: ClassState::Deferred,
            reason: "Not checked by this version of the engine; for the assessor".to_string(),
        })
        .collect();

    let asset_sources = ASSET_SOURCES
        .iter()
        .map(|source_name| match (&inventory.note, *source_name) {
            (Some(note), "Dependencies") => AssetSource {
                source: source_name.to_string(),
                state: SourceState::Examined,
                note: note.clone(),
            },
            (_, "Source code") if source.files_searched > 0 => AssetSource {
                source: source_name.to_string(),
                state: SourceState::PartlyExamined,
                note: source_note(&source),
            },
            (_, "Configuration") if settings.files_searched > 0 => AssetSource {
                source: source_name.to_string(),
                state: SourceState::PartlyExamined,
                note: format!(
                    "{} configuration files searched for settings named as size limits: {} found. Other settings were not read",
                    settings.files_searched, settings.limits_found
                ),
            },
            _ => AssetSource {
                source: source_name.to_string(),
                state: SourceState::NotExamined,
                note: "Not examined by this version of the engine".to_string(),
            },
        })
        .collect();

    Ok(Record {
        schema_version: SCHEMA_VERSION.to_string(),
        method: Method {
            name: "PQ-Trace".to_string(),
            version: METHOD_VERSION.to_string(),
        },
        tool: Tool {
            name: TOOL_NAME.to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            data_tables: DataTables {
                pq_sizes: pq_sizes().version.clone(),
                classical_sizes: classical_sizes().version.clone(),
                default_limits: default_limits().version.clone(),
                known_types: known_types().version.clone(),
            },
        },
        system,
        target,
        static_only: true,
        ledger,
        uses: inventory.uses,
        sites: inventory.sites,
        constraints: inventory.constraints,
        findings: Vec::new(),
        leads: inventory.leads,
        incidental: inventory.incidental,
        stops: inventory.stops,
        impact_classes,
        coverage: Coverage {
            asset_sources,
            findings_by_status: StatusCounts::default(),
            incidental_count,
            tools: vec![ToolEntry {
                name: TOOL_NAME.to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                blind_spots: blind_spots(&source),
                miss_rate: None,
            }],
            completeness: Completeness {
                estimate: "Not estimated".to_string(),
                basis: "This version inventories dependencies and where source names them; it traces nothing".to_string(),
            },
        },
    })
}

/// Names the system and pins its revision.
///
/// Without a git checkout the revision is a hash over every path and file
/// hash in the ledger, so that it still identifies the exact inputs.
fn describe_system(root: &Path, ledger: &qs_model::Ledger) -> System {
    let name = root
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "unnamed".to_string());
    match git_revision(root) {
        Some(revision) => System {
            name,
            revision_kind: RevisionKind::Git,
            revision,
        },
        None => {
            let mut listing = String::new();
            for file in &ledger.files {
                listing.push_str(&file.sha256);
                listing.push(' ');
                listing.push_str(&file.path);
                listing.push('\n');
            }
            System {
                name,
                revision_kind: RevisionKind::None,
                revision: format!("ledger-sha256:{}", sha256_hex(listing.as_bytes())),
            }
        }
    }
}

/// Writes the record to `out/record.json`.
///
/// Refuses an output directory inside the examined system: the engine's own
/// output would then be counted in the next run's ledger, and the engine
/// must not write into what it examines.
pub fn write_record(record: &Record, root: &Path, out: &Path) -> Result<(), String> {
    let root_abs = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    // Decide before creating anything, so that a refused run leaves the
    // examined system untouched.
    if resolve_existing_part(out)?.starts_with(&root_abs) {
        return Err(format!(
            "the output directory {} is inside the system being examined; choose one outside it with --out",
            out.display()
        ));
    }
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    text.push('\n');
    let path = out.join(RECORD_FILE);
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The absolute path `out` will have once created: its nearest existing
/// ancestor with links resolved, plus the parts that do not exist yet.
fn resolve_existing_part(out: &Path) -> Result<PathBuf, String> {
    let absolute = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(out)
    };
    let mut missing = Vec::new();
    let mut existing = absolute.as_path();
    loop {
        if let Ok(resolved) = existing.canonicalize() {
            return Ok(missing
                .iter()
                .rev()
                .fold(resolved, |path, part| path.join(part)));
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_os_string());
                existing = parent;
            }
            _ => return Err(format!("cannot resolve {}", out.display())),
        }
    }
}

fn source_note(source: &SourceSummary) -> String {
    format!(
        "{} Rust files parsed and searched for names from directly used cryptographic packages: {} places found; {} files could not be parsed. Nothing else was read from them",
        source.files_searched, source.references, source.files_not_parsed
    )
}

/// What this version cannot see, with the counts that this run produced.
fn blind_spots(source: &SourceSummary) -> Vec<String> {
    let mut spots = vec![
        "Reads the manifest and lock file at the root only; other manifests, and dependencies of other languages, are not read".to_string(),
        "What a package does comes from a built-in table; the package's own source is not read".to_string(),
        "Finds names, not values: a method called on a value whose type came from a cryptographic package is not seen".to_string(),
        "A local name that shadows an import is taken for the import".to_string(),
        "Packages renamed in the manifest, and cryptography reached through another package's re-export, are not recognised in source".to_string(),
        "Only Rust source is searched; SQL, configuration and documentation are not".to_string(),
    ];
    if source.opaque_macros > 0 {
        spots.push(format!(
            "{} macro calls in {} files could not be read; code inside them was not examined",
            source.opaque_macros, source.files_with_opaque_macros
        ));
    }
    if source.glob_imports > 0 {
        spots.push(format!(
            "{} glob imports from cryptographic packages: names they bring in are not recognised",
            source.glob_imports
        ));
    }
    spots
}
