//! CycloneDX 1.6: the inventory as a bill of materials.
//!
//! What is written, and what is not:
//!
//! - No serial number and no timestamp. The record has neither, and the
//!   same record must give the same document.
//! - No package URL, licence or hash for a package. The record holds a
//!   name and a version read from a lock file, and not where the package
//!   comes from.
//! - No dependency graph between packages. The record holds the names
//!   of the packages that bring one in, without versions; they are given
//!   as a property, not as edges that would look exact.

use qs_model::{Built, Record, Use};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CYCLONEDX_VERSION: &str = "1.6";

/// Prefix of the properties this tool writes, as the format asks of
/// names that are not its own.
const NS: &str = "quantumschema";

fn property(name: &str, value: impl Into<String>) -> Value {
    json!({ "name": format!("{NS}:{name}"), "value": value.into() })
}

fn word(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}

/// The reference of a package inside the document.
fn package_ref(u: &Use) -> String {
    format!("package:{}@{}", u.package.name, u.package.version)
}

/// One library per package and version, with the uses that name it.
fn libraries(record: &Record) -> Vec<Value> {
    let mut packages: BTreeMap<String, Vec<&Use>> = BTreeMap::new();
    for u in &record.uses {
        packages.entry(package_ref(u)).or_default().push(u);
    }
    packages
        .into_iter()
        .map(|(reference, uses)| {
            let package = &uses[0].package;
            let mut properties = vec![property("built", word(&package.built))];
            if let Some(reason) = &package.built_reason {
                properties.push(property("built-reason", reason.as_str()));
            }
            if !package.parents.is_empty() {
                properties.push(property("brought-in-by", package.parents.join(" < ")));
            }
            for u in &uses {
                properties.push(property("use", u.id.as_str()));
            }
            let mut component = json!({
                "type": "library",
                "bom-ref": reference,
                "name": package.name,
                "version": package.version,
                "properties": properties,
            });
            // Only what the record states: a package it found not to be
            // built is outside the built system. "Built" does not show
            // that the package is needed when the system runs, so no
            // scope is claimed for the others.
            if package.built == Built::NotBuilt {
                component["scope"] = json!("excluded");
            }
            component
        })
        .collect()
}

/// The record's inventory as a CycloneDX document.
pub fn cyclonedx(record: &Record) -> Value {
    json!({
        "bomFormat": "CycloneDX",
        "specVersion": CYCLONEDX_VERSION,
        "version": 1,
        "metadata": {
            "tools": {
                "components": [{
                    "type": "application",
                    "name": record.tool.name,
                    "version": record.tool.version,
                }],
            },
            "component": {
                "type": "application",
                "bom-ref": "system",
                "name": record.system.name,
                "version": record.system.revision,
            },
            "properties": [
                property("method", format!("{} {}", record.method.name, record.method.version)),
                property("revision-kind", word(&record.system.revision_kind)),
                property("static-only", record.static_only.to_string()),
                property("completeness", record.coverage.completeness.estimate.as_str()),
                property("completeness-basis", record.coverage.completeness.basis.as_str()),
            ],
        },
        "components": libraries(record),
    })
}
