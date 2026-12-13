//! `quantumschema assess`: examine a system and write its record.

use crate::{
    detect_fixed_size_parses, find_source_references, inventory_dependencies, SourceSummary,
    RECORD_FILE,
};
use qs_data::{classical_sizes, default_limits, known_types, pq_sizes};
use qs_ledger::{git_revision_above, sha256_hex, LedgerBuilder};
use qs_model::{
    impact_class_names, AssetSource, ClassState, Completeness, Coverage, DataTables, Finding,
    ImpactClassEntry, Method, Record, RevisionKind, SourceState, Status, StatusCounts, System,
    Target, Tool, ToolEntry, SCHEMA_VERSION,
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
    assess_named(root, target, None)
}

/// As [`assess`], with the name to give the system. Without one it is
/// the name of the package in the root manifest, and failing that the
/// name of the directory. The name is a label for people; the revision
/// is what identifies the system.
pub fn assess_named(root: &Path, target: Target, name: Option<&str>) -> Result<Record, String> {
    Ok(conclude(&gather(root, name)?, target, &Added::default()))
}

/// What the engine read in a system, before any arithmetic: the ledger
/// as it stands and everything the detectors recorded. Kept apart from
/// the record so that facts can be added and the findings computed
/// again, as often as needed.
pub struct Gathered {
    pub root: PathBuf,
    pub name: Option<String>,
    pub builder: LedgerBuilder,
    pub inventory: crate::Inventory,
    source: SourceSummary,
    settings: crate::SettingsSummary,
    detected: Detected,
}

/// Facts that did not come from the engine's own reading, to be set
/// beside it when the record is made. Each already has its id, which
/// continues the engine's numbering.
#[derive(Debug, Default, Clone)]
pub struct Added {
    pub uses: Vec<qs_model::Use>,
    pub sites: Vec<qs_model::Site>,
    pub constraints: Vec<qs_model::Constraint>,
    pub stops: Vec<qs_model::Stop>,
    /// Who added them, for the coverage statement.
    pub tool: Option<ToolEntry>,
    /// What to add to the note of an asset source, by the source's name.
    /// A source with a note here was at least partly examined.
    pub notes: Vec<(String, String)>,
}

/// Reads the system at `root`: the ledger, the dependencies and what
/// every detector finds. Computes nothing.
pub fn gather(root: &Path, name: Option<&str>) -> Result<Gathered, String> {
    let mut builder =
        LedgerBuilder::scan(root).map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    let mut inventory = inventory_dependencies(&mut builder);
    let (source, sources) = find_source_references(&mut builder, &mut inventory);
    let parses = detect_fixed_size_parses(&sources, &mut inventory);
    let leads = crate::detect_length_leads(&sources, &mut inventory);
    let code_limits = crate::detect_code_limits(&sources, &mut inventory);
    let limit_sites = inventory.sites.len() as u64 - parses;
    let settings = crate::detect_config_limits(&mut builder, &mut inventory, &code_limits);
    let sql = crate::detect_sql_sites(&sources, &mut builder, &mut inventory);
    let urls = crate::detect_url_sites(&sources, &mut inventory);
    // Last, so that the sites found without tracing keep their numbers.
    let fields = crate::detect_field_sites(&sources, &mut inventory);
    let protocol_sites = crate::detect_protocol_sites(&sources, &mut inventory);
    let values = crate::detect_protocol_value_uses(&sources, &mut inventory);
    let placed: Vec<crate::PlacedValue> = fields
        .placed
        .iter()
        .chain(&values.placed)
        .cloned()
        .collect();
    let columns = crate::link_values_to_columns(&placed, &mut inventory);
    let limit_links = crate::link_limits_to_lists(&sources, &mut inventory);
    let documents = crate::detect_documents(&sources, &mut inventory);
    let tokens = crate::detect_tokens(&sources, &mut inventory);
    let followed = crate::detect_followed(&sources, &mut inventory);
    let detected = Detected {
        parses,
        leads,
        limit_sites,
        urls,
        sql,
        fields,
        columns,
        values,
        protocol_sites,
        limit_links,
        documents,
        tokens,
        followed,
    };

    Ok(Gathered {
        root: root.to_path_buf(),
        name: name.map(str::to_string),
        builder,
        inventory,
        source,
        settings,
        detected,
    })
}

/// Makes the record from what was gathered and what was added: the
/// arithmetic, the statuses and the coverage statement. What was
/// gathered is left as it was, so this can be done again.
pub fn conclude(gathered: &Gathered, target: Target, added: &Added) -> Record {
    let root = gathered.root.as_path();
    let name = gathered.name.as_deref();
    let (source, settings, detected) = (&gathered.source, &gathered.settings, &gathered.detected);
    let mut inventory = gathered.inventory.clone();
    inventory.uses.extend(added.uses.iter().cloned());
    inventory.sites.extend(added.sites.iter().cloned());
    inventory
        .constraints
        .extend(added.constraints.iter().cloned());
    // Before the stops of the arithmetic, which are worked out anew each
    // time and so must not take numbers that the added ones hold.
    inventory.stops.extend(added.stops.iter().cloned());

    let defined = crate::protocol_references(&inventory.sites);
    let outcome =
        qs_calc::build_findings_given(&inventory.sites, &inventory.constraints, &target, &defined);
    for stop in outcome.stops {
        inventory.add_stop(stop.reason, stop.location, stop.note);
    }
    let findings = outcome.findings;
    let findings_by_status = count_statuses(&findings);

    let ledger = gathered.builder.snapshot();
    let incidental_count = inventory.incidental.len() as u64;
    let system = describe_system(root, &ledger, name);

    let impact_classes = impact_class_states(&findings);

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
                note: source_note(source, detected),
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
        .map(|mut entry: AssetSource| {
            for (_, note) in added.notes.iter().filter(|(to, _)| *to == entry.source) {
                if entry.state == SourceState::NotExamined {
                    entry.state = SourceState::PartlyExamined;
                    entry.note = note.clone();
                } else {
                    entry.note = format!("{}. {note}", entry.note.trim_end_matches('.'));
                }
            }
            entry
        })
        .collect();
    let mut tools = vec![ToolEntry {
        name: TOOL_NAME.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        blind_spots: blind_spots(source, detected),
        miss_rate: None,
    }];
    tools.extend(added.tool.iter().cloned());

    Record {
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
                protocols: Some(qs_data::protocols().version.clone()),
                library_limits: Some(qs_data::library_limits().version.clone()),
            },
        },
        system,
        target,
        static_only: true,
        assisted: added.tool.is_some(),
        ledger,
        uses: inventory.uses,
        sites: inventory.sites,
        constraints: inventory.constraints,
        findings,
        leads: inventory.leads,
        incidental: inventory.incidental,
        stops: inventory.stops,
        impact_classes,
        coverage: Coverage {
            asset_sources,
            findings_by_status,
            incidental_count,
            tools,
            completeness: Completeness {
                estimate: "Not estimated".to_string(),
                basis: "This version inventories dependencies, finds limits that are visible in one place and computes sizes against them; it traces one step from a parse and ties a limit to a list only through the forms named in the blind spots, so a limit an object reaches by another route is not found".to_string(),
            },
        },
    }
}

/// Names the system and pins its revision.
///
/// Without a git checkout the revision is a hash over every path and file
/// hash in the ledger, so that it still identifies the exact inputs.
fn describe_system(root: &Path, ledger: &qs_model::Ledger, given: Option<&str>) -> System {
    let from_manifest = || {
        let text = std::fs::read_to_string(root.join(crate::MANIFEST_FILE)).ok()?;
        qs_inventory::parse_manifest(&text).ok()?.package_name
    };
    let from_directory = || {
        root.canonicalize()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
    };
    let name = given
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .or_else(from_manifest)
        .or_else(from_directory)
        .unwrap_or_else(|| "unnamed".to_string());
    match git_revision_above(root) {
        Some((revision, directory)) => System {
            name,
            revision_kind: RevisionKind::Git,
            revision,
            directory: (!directory.is_empty()).then_some(directory),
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
                directory: None,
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
    // Decide before creating anything, so that a refused run leaves the
    // examined system untouched.
    refuse_inside(root, out)?;
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    text.push('\n');
    let path = out.join(RECORD_FILE);
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Refuses an output directory that is, or would be, inside the system.
pub fn refuse_inside(root: &Path, out: &Path) -> Result<(), String> {
    let root_abs = root
        .canonicalize()
        .map_err(|e| format!("{}: {e}", root.display()))?;
    if resolve_existing_part(out)?.starts_with(&root_abs) {
        return Err(format!(
            "the output directory {} is inside the system being examined; choose one outside it with --out",
            out.display()
        ));
    }
    Ok(())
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

/// What the detectors recorded, for the coverage statement.
struct Detected {
    parses: u64,
    leads: u64,
    limit_sites: u64,
    urls: u64,
    sql: crate::SqlSummary,
    fields: crate::FieldSummary,
    columns: crate::ColumnSummary,
    values: crate::ValueSummary,
    protocol_sites: u64,
    limit_links: u64,
    documents: crate::DocumentSummary,
    tokens: crate::TokenSummary,
    followed: crate::FollowSummary,
}

fn source_note(source: &SourceSummary, detected: &Detected) -> String {
    format!(
        "{} Rust files parsed; {} could not be parsed. Searched for: names from directly used cryptographic packages ({} places); parses into fixed-size library types ({}); length checks equal to a classical size ({} leads); constants and defaults named as size limits ({}); table and index definitions in {} string literals and {} .sql files ({} tables, {} indexes, {} unreadable); keys in URL query strings ({}); fields a library parse reads ({}) and fields compared with one of those ({}; {} calls not followed because two functions share the name); places where those fields are bound to a query, logged or formatted ({}; {} of them go to a column the query's text names, which tied {} indexed columns not named for a key and confirmed {} that are); structs with the fields of a message in the protocol table ({} lists taken to hold keys by the protocol's rule; {} places where the value of an entry is put to use, {} more passed over because a value of that form cannot be decoded as the code does); length checks tied to a limit and to a list inside the checked message ({} limits tied); documents of the protocol table recognised by text in a string literal ({}; {} limits tied to them by being defined where the document is requested); values whose length is checked and which are split as a signed token of the protocol table ({}; {} limits tied to the signature inside); calls of the sources table that make a key or a signature ({}) and parses into a fixed-size library type ({} of them seen only here), each followed forward through the system's functions ({} places reached: a header, a query or a log; lost at {} places, each a stop; {} calls that may make one left undecided between the library's method and the system's own). Nothing else was read from them",
        source.files_searched,
        source.files_not_parsed,
        source.references,
        detected.parses,
        detected.leads,
        detected.limit_sites,
        detected.sql.literals_read,
        detected.sql.files_read,
        detected.sql.tables,
        detected.sql.indexes,
        detected.sql.unread,
        detected.urls,
        detected.fields.parsed,
        detected.fields.compared,
        detected.fields.ambiguous_calls,
        detected.fields.used,
        detected.fields.placed.len(),
        detected.columns.found,
        detected.columns.confirmed,
        detected.protocol_sites,
        detected.values.used,
        detected.values.cannot_reach,
        detected.limit_links,
        detected.documents.found,
        detected.documents.limits_tied,
        detected.tokens.found,
        detected.tokens.limits_tied,
        detected.followed.made,
        detected.followed.parsed,
        detected.followed.reached,
        detected.followed.lost,
        detected.followed.undecided
    )
}

/// What this version cannot see, with the counts that this run produced.
fn blind_spots(source: &SourceSummary, detected: &Detected) -> Vec<String> {
    let mut spots = vec![
        "Reads the manifest and lock file at the root only; other manifests, and dependencies of other languages, are not read".to_string(),
        format!(
            "What a package does, and the size a library type accepts, come from built-in tables; the package's own source is not read. The package table is a list of {} known packages: a package that performs cryptography and is not in it is not seen at all, and nothing in the record shows that it was missed",
            qs_data::crypto_packages().packages.len()
        ),
        "Tracing goes one step: from a library parse to the field it reads, and from that field to a field it is compared with, through direct calls between the system's own functions. Such a field is followed to query parameters, log lines and formatted text in functions that name its type, and, where the query's text is a literal at the head of the .bind chain and is a plain INSERT or a comparison with =, to the column it is written to; no further: not into other functions, not through a local variable of unwritten type. Query parameters are recognised at .bind, .push_bind and in a params! list given to a method call; a prepared statement's text is not carried to where it is executed, and other ways of passing parameters are not seen. Types are not inferred; calls through traits, closures stored in variables and function pointers are not followed".to_string(),
        "Finds names, not values: a method called on a value whose type came from a cryptographic package is not seen".to_string(),
        "A local name that shadows an import is taken for the import".to_string(),
        "Packages renamed in the manifest, and cryptography reached through another package's re-export, are not recognised in source".to_string(),
        "Columns, settings and query parameters are recognised by name only: a key held under another name is not found, and a name can mislead".to_string(),
        "Size limits are taken from constants, struct-literal fields and configuration lines of the form key = integer or, in YAML, key: integer; limits computed at run time, enforced by a library, or set in JSON are not found".to_string(),
        "SQL is read only from string literals and .sql files, and only table and index definitions; the database is guessed from the file path".to_string(),
        "Test functions, test modules and test directories are not examined for sites, limits or leads".to_string(),
        "Documentation is not read".to_string(),
    ];
    if detected.sql.unknown_dialect > 0 {
        spots.push(format!(
            "{} files define tables or indexes for a database that could not be told from the path: no index limit was applied to them",
            detected.sql.unknown_dialect
        ));
    }
    if source.opaque_macros > 0 {
        spots.push(format!(
            "{} macro calls in {} files could not be read and hold no block of code; what is inside them was not examined. In other macro calls only what is inside braces is read",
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

fn count_statuses(findings: &[Finding]) -> StatusCounts {
    let mut counts = StatusCounts::default();
    for finding in findings {
        match finding.status {
            Status::Provisional => counts.provisional += 1,
            Status::Conditional => counts.conditional += 1,
            Status::Unresolved => counts.unresolved += 1,
            Status::Contradictory => counts.contradictory += 1,
            Status::NoImpactFoundProvisional => counts.no_impact_found += 1,
        }
    }
    counts
}

/// What was done about each of the fourteen impact classes.
///
/// A class is `checked` only for the sites the engine found; the reason
/// says so. Everything the engine does not examine is deferred to the
/// assessor, never marked not applicable.
fn impact_class_states(findings: &[Finding]) -> Vec<ImpactClassEntry> {
    let count = |class: &str| findings.iter().filter(|f| f.impact_class == class).count();
    impact_class_names()
        .into_iter()
        .map(|class| {
            let (state, reason) = match class.as_str() {
                "I1" | "I4" if count(&class) > 0 => (
                    ClassState::Checked,
                    format!(
                        "Checked at the sites the engine found: {} findings. Sites it did not find are not covered",
                        count(&class)
                    ),
                ),
                "I3" if !findings.is_empty() => (
                    ClassState::Checked,
                    "Each size is computed in the encoding of its site, in the unit of its limit. Sites the engine did not find are not covered".to_string(),
                ),
                "I1" | "I3" | "I4" => (
                    ClassState::Deferred,
                    "No site with a limit was found by the engine; for the assessor".to_string(),
                ),
                "I2" => (
                    ClassState::Deferred,
                    "Length prefixes, counters and indexes are not examined by this version; for the assessor".to_string(),
                ),
                "I13" => (
                    ClassState::Deferred,
                    "Needs what each message carries to be traced, which this version does not do; for the assessor".to_string(),
                ),
                _ => (
                    ClassState::Deferred,
                    "Needs design review, measurement or a decision, not arithmetic; for the assessor at stage 6".to_string(),
                ),
            };
            ImpactClassEntry { class, state, reason }
        })
        .collect()
}
