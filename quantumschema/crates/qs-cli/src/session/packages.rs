//! Step 1, inventory (`docs/assisted-assessment.md`, section 5).
//!
//! The engine knows a package performs cryptography only if its table
//! has a row for it. Every direct dependency without a row is put to
//! the assistant, which says whether it performs cryptography and, if
//! so, declares a use with a citation. A package set aside as not
//! cryptographic stays on record with the reason given.

use super::{args, citation, Answer, Session, SessionTool};
use qs_data::crypto_packages;
use qs_inventory::parse_lock;
use qs_model::{Built, Evidence, Negotiated, Package, Role, Side, Use};
use serde_json::{json, Map, Value};

/// A package the system depends on directly.
#[derive(Debug, Clone)]
pub(super) struct Direct {
    pub name: String,
    pub version: String,
    /// True when the package table has a row for it.
    pub known: bool,
}

/// What the assistant said of a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Classified {
    pub cryptography: Performs,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Performs {
    Yes,
    No,
    NotDetermined,
}

const PERFORMS: &[&str] = &["yes", "no", "not_determined"];
const ROLES: &[&str] = &[
    "signature",
    "key_establishment",
    "encryption",
    "hashing",
    "other",
];
const SIDES: &[&str] = &[
    "producer", "consumer", "client", "server", "both", "unknown",
];

/// The packages the workspace's own packages depend on, in name order.
/// Empty when there is no lock file to read: the engine's pass has then
/// already recorded a stop saying so.
pub(super) fn direct_packages(session: &Session) -> Vec<Direct> {
    let Ok(text) = session.text_of(crate::LOCK_FILE) else {
        return Vec::new();
    };
    let Ok(lock) = parse_lock(&text) else {
        return Vec::new();
    };
    let mut direct: Vec<Direct> = Vec::new();
    for root in lock.roots() {
        for dependency in &root.dependencies {
            let Some(package) = lock.resolve(dependency) else {
                continue;
            };
            // Another package of the workspace is the system itself.
            if package.source.is_none() {
                continue;
            }
            if !direct
                .iter()
                .any(|d| d.name == package.name && d.version == package.version)
            {
                direct.push(Direct {
                    name: package.name.clone(),
                    version: package.version.clone(),
                    known: crypto_packages().get(&package.name).is_some(),
                });
            }
        }
    }
    direct.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    direct
}

fn one_of<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
    allowed: &[&str],
) -> Result<Option<&'a str>, String> {
    match args::text(arguments, name)? {
        Some(given) if !allowed.contains(&given) => Err(format!(
            "{name} must be one of: {}; got {given}",
            allowed.join(", ")
        )),
        other => Ok(other),
    }
}

/// A sentence the assistant must give: long enough to say something.
pub(super) fn sentence<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
) -> Result<&'a str, String> {
    let given = args::text(arguments, name)?.unwrap_or_default().trim();
    if given.chars().count() < 10 {
        return Err(format!(
            "{name} must say something a reader can check, in at least 10 characters"
        ));
    }
    Ok(given)
}

impl Session {
    /// Ids of the uses that name a package, the engine's and the stated.
    fn uses_of(&self, package: &str) -> Vec<String> {
        self.gathered
            .inventory
            .uses
            .iter()
            .chain(&self.added.uses)
            .filter(|u| u.package.name == package)
            .map(|u| u.id.clone())
            .collect()
    }

    /// The locked version of a package: the one given, or the only one.
    fn locked_version(&self, name: &str, version: Option<&str>) -> Result<String, String> {
        let versions: Vec<&str> = self
            .gathered
            .inventory
            .locked
            .iter()
            .filter(|(locked, _)| locked == name)
            .map(|(_, version)| version.as_str())
            .collect();
        match (versions.as_slice(), version) {
            ([], _) => Err(format!(
                "{name} is not in the lock file; list_packages gives the packages the system depends on"
            )),
            (_, Some(wanted)) if versions.contains(&wanted) => Ok(wanted.to_string()),
            (_, Some(wanted)) => Err(format!(
                "{name} {wanted} is not locked; locked: {}",
                versions.join(", ")
            )),
            ([only], None) => Ok(only.to_string()),
            (several, None) => Err(format!(
                "{name} is locked in several versions ({}); give version",
                several.join(", ")
            )),
        }
    }

    /// For the coverage statement: how the packages the table does not
    /// know were dealt with.
    pub(super) fn packages_note(&self) -> Option<String> {
        let unknown: Vec<&Direct> = self.direct.iter().filter(|p| !p.known).collect();
        if unknown.is_empty() {
            return None;
        }
        let said = |wanted: Performs| -> Vec<&str> {
            unknown
                .iter()
                .filter(|p| {
                    self.classified
                        .get(&p.name)
                        .is_some_and(|c| c.cryptography == wanted)
                })
                .map(|p| p.name.as_str())
                .collect()
        };
        let with_use = unknown
            .iter()
            .filter(|p| !self.uses_of(&p.name).is_empty())
            .count();
        let set_aside: Vec<&str> = said(Performs::No)
            .into_iter()
            .filter(|name| self.uses_of(name).is_empty())
            .collect();
        let open = unknown
            .iter()
            .filter(|p| !self.classified.contains_key(&p.name) && self.uses_of(&p.name).is_empty())
            .count();
        Some(format!(
            "{} direct dependencies have no row in the package table and were put to an assistant: a use was declared for {with_use}; {} were set aside as not performing cryptography on the assistant's reason alone{}; for {} it was not determined; {open} were not classified. Packages brought in by other packages were not put to it",
            unknown.len(),
            set_aside.len(),
            if set_aside.is_empty() {
                String::new()
            } else {
                format!(" ({})", set_aside.join(", "))
            },
            said(Performs::NotDetermined).len(),
        ))
    }

    /// What step 1 still owes.
    pub(super) fn inventory_owed(&self) -> Vec<String> {
        let mut owed = Vec::new();
        for package in self.direct.iter().filter(|p| !p.known) {
            let has_use = !self.uses_of(&package.name).is_empty();
            match self.classified.get(&package.name) {
                None if !has_use => owed.push(format!(
                    "classify_package: {} {} is a direct dependency the package table does not know",
                    package.name, package.version
                )),
                Some(c) if c.cryptography == Performs::Yes && !has_use => owed.push(format!(
                    "declare_use: {} was classified as performing cryptography and has no use",
                    package.name
                )),
                _ => {}
            }
        }
        owed
    }
}

fn list_packages(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let only_unknown = args::flag(arguments, "only_unknown")?.unwrap_or(false);
    let packages: Vec<Value> = session
        .direct
        .iter()
        .filter(|p| !(only_unknown && p.known))
        .map(|p| {
            let said = session.classified.get(&p.name);
            json!({
                "name": p.name,
                "version": p.version,
                "known_to_the_package_table": p.known,
                "uses": session.uses_of(&p.name),
                "classified": said.map(|c| match c.cryptography {
                    Performs::Yes => "yes",
                    Performs::No => "no",
                    Performs::NotDetermined => "not_determined",
                }),
                "reason": said.map(|c| c.reason.as_str()),
            })
        })
        .collect();
    Ok(json!({
        "direct_dependencies": session.direct.len(),
        "not_known_to_the_package_table": session.direct.iter().filter(|p| !p.known).count(),
        "locked_in_all": session.gathered.inventory.locked.len(),
        "note": "Only packages the system's own packages depend on directly are listed. Packages brought in by other packages are not put to you; the coverage statement says so.",
        "owed": session.inventory_owed(),
        "packages": packages,
    }))
}

/// The packages a classification names: one, or several that share
/// the answer and the reason.
fn named(arguments: &Map<String, Value>) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Some(name) = args::text(arguments, "name")? {
        names.push(name.to_string());
    }
    match arguments.get("names") {
        None | Some(Value::Null) => {}
        Some(Value::Array(given)) => {
            for name in given {
                match name.as_str() {
                    Some(name) => names.push(name.to_string()),
                    None => return Err(format!("names must be a list of text; got {name}")),
                }
            }
        }
        Some(other) => return Err(format!("names must be a list of text; got {other}")),
    }
    names.dedup();
    if names.is_empty() {
        return Err("classify_package needs name, or names for several packages that share the answer and the reason".to_string());
    }
    Ok(names)
}

fn classify_package(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let names = named(arguments)?;
    let performs = match one_of(arguments, "cryptography", PERFORMS)?.unwrap_or_default() {
        "yes" => Performs::Yes,
        "no" => Performs::No,
        _ => Performs::NotDetermined,
    };
    let reason = sentence(arguments, "reason")?.to_string();
    // All are checked before any is recorded: a refusal changes nothing.
    for name in &names {
        session.locked_version(name, None).or_else(|refusal| {
            // Several versions: the classification is of the package by name.
            if refusal.contains("several versions") {
                Ok(String::new())
            } else {
                Err(refusal)
            }
        })?;
        if crypto_packages().get(name).is_some() {
            return Err(format!(
                "{name} has a row in the package table and needs no classification; its uses are in inventory"
            ));
        }
        if let Some(earlier) = session.classified.get(name) {
            return Err(format!(
                "{name} was already classified ({}); a classification is not withdrawn in a session. If it does perform cryptography, declare_use records that",
                earlier.reason
            ));
        }
    }
    // One stop for the call: the packages share the reason.
    let mut stops = Vec::new();
    if performs == Performs::NotDetermined {
        let what = match names.as_slice() {
            [one] => format!("Package {one}"),
            many => format!("Packages {}", many.join(", ")),
        };
        stops.push(session.add_stop(
            qs_model::StopReason::NotAttempted,
            None,
            None,
            format!("{what}: whether it performs cryptography was not determined. {reason}"),
        ));
    }
    for name in &names {
        session.classified.insert(
            name.clone(),
            Classified {
                cryptography: performs,
                reason: reason.clone(),
            },
        );
    }
    Ok(json!({
        "recorded": names,
        "stops": stops,
        "next": match performs {
            Performs::Yes => "Declare a use for each with declare_use: the inventory step owes one.",
            Performs::No => "Recorded with your reason, and counted in the coverage statement as set aside on that reason alone.",
            Performs::NotDetermined => "Recorded as a stop: the record says this was not looked into.",
        },
    }))
}

fn declare_use(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let name = args::text(arguments, "package")?
        .unwrap_or_default()
        .to_string();
    let version = session.locked_version(&name, args::text(arguments, "version")?)?;
    let algorithm = args::text(arguments, "algorithm")?
        .unwrap_or_default()
        .trim();
    if algorithm.is_empty() {
        return Err("algorithm must name the algorithm, for example Ed25519".to_string());
    }
    let role = match one_of(arguments, "role", ROLES)?.unwrap_or_default() {
        "signature" => Role::Signature,
        "key_establishment" => Role::KeyEstablishment,
        "encryption" => Role::Encryption,
        "hashing" => Role::Hashing,
        _ => Role::Other,
    };
    let side = match one_of(arguments, "side", SIDES)?.unwrap_or("unknown") {
        "producer" => Side::Producer,
        "consumer" => Side::Consumer,
        "client" => Side::Client,
        "server" => Side::Server,
        "both" => Side::Both,
        _ => Side::Unknown,
    };
    let operation = sentence(arguments, "operation")?.to_string();
    let location = session.cite(&arguments["cite"], "cite")?;
    let id = format!(
        "U-{}",
        session.gathered.inventory.uses.len() + session.added.uses.len() + 1
    );
    session.added.uses.push(Use {
        id: id.clone(),
        operation,
        side,
        algorithm: algorithm.to_string(),
        role,
        negotiated: Negotiated::Unknown,
        package: Package {
            name,
            version,
            parents: Vec::new(),
            built: Built::Unknown,
            built_reason: Some("Not worked out for a use stated by an assistant".to_string()),
        },
        locations: vec![location.clone()],
        evidence: Evidence::stated(),
    });
    Ok(json!({
        "recorded": id,
        "cited": location.display(),
        "graded": "That the cited text is there: E1, checked by the engine. That the package does this: E3, your assertion, for a person to check.",
        "next": if matches!(role, Role::Signature | Role::KeyEstablishment) {
            "The sources step owes this use a site where its keys or signatures are made, parsed or verified, or a stop that names the use."
        } else {
            "Recorded in the inventory. The sources step owes nothing for a use of this role."
        },
    }))
}

pub(super) fn tools() -> Vec<SessionTool> {
    vec![
        SessionTool {
            name: "list_packages",
            description: "Step 1, inventory. The packages the system depends on directly, and for each whether the engine's package table knows it, the uses recorded for it, and how you classified it. The engine sees cryptography only in packages its table knows: every other direct dependency is yours to classify, and the assessment cannot finish until each is.",
            properties: || {
                json!({
                    "only_unknown": { "type": "boolean", "description": "Only packages the table does not know. Default false." },
                })
            },
            required: &[],
            reads_only: true,
            kept: false,
            run: list_packages,
        },
        SessionTool {
            name: "classify_package",
            description: "Step 1, inventory. Says whether a package the table does not know performs cryptography: yes, no, or not_determined, with the reason. Look at how the system uses it before answering (search_text for its name). `yes` owes a use (declare_use). `no` is recorded with your reason and counted as set aside on that reason alone. `not_determined` becomes a stop. Several packages that share the answer and the reason can be given at once in `names`; do that only where one reason truly covers them all. A classification is not withdrawn.",
            properties: || {
                json!({
                    "name": { "type": "string", "description": "The package, as the lock file names it." },
                    "names": { "type": "array", "items": { "type": "string" }, "description": "Several packages, in place of `name`." },
                    "cryptography": { "type": "string", "enum": PERFORMS },
                    "reason": { "type": "string", "description": "Why, in a sentence a reviewer can check." },
                })
            },
            required: &["cryptography", "reason"],
            reads_only: false,
            kept: true,
            run: classify_package,
        },
        SessionTool {
            name: "declare_use",
            description: "Step 1, inventory. Records that the system uses a package for a cryptographic operation: the algorithm, its role, the operation in a sentence, and a citation of a place where the system names or calls the package. One use per operation and side (signing and verifying are two). The package must be in the lock file.",
            properties: || {
                json!({
                    "package": { "type": "string", "description": "The package, as the lock file names it." },
                    "version": { "type": "string", "description": "Needed only when several versions are locked." },
                    "algorithm": { "type": "string", "description": "The classical algorithm in use, for example Ed25519, ECDSA P-256, X25519, RSA-2048." },
                    "role": { "type": "string", "enum": ROLES },
                    "operation": { "type": "string", "description": "What the system does with it, for example `Signs outgoing webhook messages`." },
                    "side": { "type": "string", "enum": SIDES, "description": "Default unknown." },
                    "cite": citation::schema("Where the system names or calls the package."),
                })
            },
            required: &["package", "algorithm", "role", "operation", "cite"],
            reads_only: false,
            kept: true,
            run: declare_use,
        },
    ]
}
