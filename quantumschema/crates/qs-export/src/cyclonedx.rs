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

use qs_model::{Built, Object, Record, Role, Site, Use};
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

/// The reference of what a package provides.
fn algorithm_ref(u: &Use) -> String {
    format!("algorithm:{}", u.algorithm)
}

/// The format's word for a primitive, where the role names one. The
/// inventory's other roles cover several primitives (key establishment
/// is a key agreement or an encapsulation; encryption is a cipher of
/// one of several kinds), and for those the format's "other" is given
/// with the role as a property.
fn primitive(role: Role) -> &'static str {
    match role {
        Role::Signature => "signature",
        Role::Hashing => "hash",
        Role::KeyEstablishment | Role::Encryption | Role::Other => "other",
    }
}

/// One cryptographic asset per thing the inventory says a package
/// provides, with the places it was read.
///
/// The inventory names what a package provides as a whole, which may be
/// several algorithms in one entry ("ECDSA, Schnorr, ECDH"). Such an
/// entry is one asset under that name: it is not split here into
/// algorithms the record does not list one by one.
fn algorithms(record: &Record) -> Vec<Value> {
    let mut assets: BTreeMap<String, Vec<&Use>> = BTreeMap::new();
    for u in &record.uses {
        assets.entry(algorithm_ref(u)).or_default().push(u);
    }
    assets
        .into_iter()
        .map(|(reference, uses)| {
            let first = uses[0];
            let occurrences: Vec<Value> = uses
                .iter()
                .flat_map(|u| {
                    u.locations.iter().map(|l| {
                        json!({
                            "location": l.file,
                            "line": l.line_start,
                            "additionalContext": format!("{}: {}", u.id, u.operation),
                        })
                    })
                })
                .collect();
            let mut properties = vec![property("role", word(&first.role))];
            for u in &uses {
                properties.push(property("use", u.id.as_str()));
            }
            // Whether the system was seen to use it, or only holds a
            // package that can.
            let mut seen: Vec<String> = uses
                .iter()
                .filter_map(|u| u.evidence.capable_or_observed.as_ref().map(word))
                .collect();
            seen.sort();
            seen.dedup();
            // Left out where the record does not say.
            if !seen.is_empty() {
                properties.push(property("capable-or-observed", seen.join(", ")));
            }
            let mut asset = json!({
                "type": "cryptographic-asset",
                "bom-ref": reference,
                "name": first.algorithm,
                "cryptoProperties": {
                    "assetType": "algorithm",
                    "algorithmProperties": { "primitive": primitive(first.role) },
                },
                "properties": properties,
            });
            if !occurrences.is_empty() {
                asset["evidence"] = json!({ "occurrences": occurrences });
            }
            asset
        })
        .collect()
}

/// Which package provides which asset. "Provides" in the format's own
/// sense: the package implements it, which does not show it is in use.
fn provides(record: &Record) -> Vec<Value> {
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for u in &record.uses {
        let provided = edges.entry(package_ref(u)).or_default();
        let asset = algorithm_ref(u);
        if !provided.contains(&asset) {
            provided.push(asset);
        }
    }
    edges
        .into_iter()
        .map(|(package, mut assets)| {
            assets.sort();
            json!({ "ref": package, "provides": assets })
        })
        .collect()
}

/// The format's word for a kind of object. `None` for a container: a
/// message or record that may carry keys is not itself cryptographic
/// material, and is left to the record.
fn material(object: Object) -> Option<(&'static str, &'static str)> {
    Some(match object {
        Object::PublicKey => ("related-crypto-material", "public-key"),
        Object::PrivateKey => ("related-crypto-material", "private-key"),
        Object::Signature => ("related-crypto-material", "signature"),
        Object::Ciphertext => ("related-crypto-material", "ciphertext"),
        Object::SharedSecret => ("related-crypto-material", "shared-secret"),
        // The format has no word for a key share.
        Object::KeyShare => ("related-crypto-material", "other"),
        Object::Certificate => ("certificate", ""),
        Object::Container => return None,
    })
}

/// Keys, signatures and the like, one asset per kind of object and per
/// field or column that holds it, with every place the record has a
/// site for it. A site says where the object is parsed, stored, indexed
/// or sent; the limits and findings stay in the record.
fn materials(record: &Record) -> Vec<Value> {
    let mut groups: BTreeMap<(String, String), Vec<&Site>> = BTreeMap::new();
    for site in &record.sites {
        if material(site.object).is_some() {
            let subject = site.subject.clone().unwrap_or_default();
            groups
                .entry((word(&site.object), subject))
                .or_default()
                .push(site);
        }
    }
    groups
        .into_iter()
        .filter_map(|((object, subject), sites)| {
            let (asset_type, kind) = material(sites[0].object)?;
            let named = !subject.is_empty();
            let occurrences: Vec<Value> = sites
                .iter()
                .map(|site| {
                    json!({
                        "location": site.location.file,
                        "line": site.location.line_start,
                        "additionalContext": format!(
                            "{}: {}, {}",
                            site.id,
                            word(&site.action),
                            word(&site.encoding)
                        ),
                    })
                })
                .collect();
            let mut properties = vec![property("object", object.as_str())];
            if named {
                properties.push(property("subject", subject.as_str()));
            }
            let mut crypto = json!({ "assetType": asset_type });
            if asset_type == "related-crypto-material" {
                crypto["relatedCryptoMaterialProperties"] = json!({ "type": kind });
            }
            Some(json!({
                "type": "cryptographic-asset",
                "bom-ref": if named {
                    format!("material:{object}:{subject}")
                } else {
                    format!("material:{object}")
                },
                "name": if named {
                    format!("{} {subject}", object.replace('_', " "))
                } else {
                    object.replace('_', " ")
                },
                "cryptoProperties": crypto,
                "evidence": { "occurrences": occurrences },
                "properties": properties,
            }))
        })
        .collect()
}

/// The record's inventory as a CycloneDX document.
pub fn cyclonedx(record: &Record) -> Value {
    let mut components = libraries(record);
    components.extend(algorithms(record));
    components.extend(materials(record));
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
                // What the document leaves in the record.
                property("sites", record.sites.len().to_string()),
                property("findings", record.findings.len().to_string()),
                property("stops", record.stops.len().to_string()),
            ],
        },
        "components": components,
        "dependencies": provides(record),
    })
}
