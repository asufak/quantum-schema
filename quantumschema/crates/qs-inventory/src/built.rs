//! Is a locked package part of the built program?
//!
//! `Cargo.lock` lists the optional dependencies of every package whether or
//! not their feature is enabled, so being locked, or reachable, shows
//! nothing. Without running Cargo only three things can be said:
//!
//! 1. a non-optional entry of the root's `[dependencies]` is built;
//! 2. a package behind a known feature gate is built or not according to
//!    the features the root manifest asks for (from the feature-gate table,
//!    which is unverified, and assuming no other package enables it);
//! 3. a package all of whose parents are not built is not built.
//!
//! Everything else is unknown, and is reported as unknown.

use crate::{LockFile, LockPackage, Manifest, Section};
use qs_data::feature_gates;
use qs_model::Built;
use std::collections::BTreeMap;

/// A decision and the reason for it, in words a reader can check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltStatus {
    pub built: Built,
    pub reason: String,
    /// True when the decision rests on the unverified feature-gate table.
    pub from_table: bool,
}

impl BuiltStatus {
    fn new(built: Built, reason: impl Into<String>, from_table: bool) -> Self {
        BuiltStatus {
            built,
            reason: reason.into(),
            from_table,
        }
    }
}

/// Decides for every package in the lock file. Keys are `name version`.
pub fn built_statuses(lock: &LockFile, manifest: &Manifest) -> BTreeMap<String, BuiltStatus> {
    let mut done = BTreeMap::new();
    for package in &lock.packages {
        decide(lock, manifest, package, &mut done, &mut Vec::new());
    }
    done
}

fn decide(
    lock: &LockFile,
    manifest: &Manifest,
    package: &LockPackage,
    done: &mut BTreeMap<String, BuiltStatus>,
    visiting: &mut Vec<String>,
) -> BuiltStatus {
    let label = package.label();
    if let Some(status) = done.get(&label) {
        return status.clone();
    }
    if visiting.contains(&label) {
        // A cycle (possible through dev-dependencies): no conclusion from it.
        return BuiltStatus::new(Built::Unknown, "Part of a dependency cycle", false);
    }
    visiting.push(label.clone());
    let status = decide_uncached(lock, manifest, package, done, visiting);
    visiting.pop();
    done.insert(label, status.clone());
    status
}

fn decide_uncached(
    lock: &LockFile,
    manifest: &Manifest,
    package: &LockPackage,
    done: &mut BTreeMap<String, BuiltStatus>,
    visiting: &mut Vec<String>,
) -> BuiltStatus {
    if package.source.is_none() {
        return BuiltStatus::new(Built::Built, "The system's own package", false);
    }

    if let Some(gate) = feature_gates().for_package(&package.name) {
        return match manifest.normal(&gate.parent) {
            Some(dep) if dep.inherited => BuiltStatus::new(
                Built::Unknown,
                format!("Features of {} are set in a workspace manifest that was not read", gate.parent),
                false,
            ),
            Some(dep) if dep.features.contains(&gate.feature) => BuiltStatus::new(
                Built::Built,
                format!("Cargo.toml enables feature \"{}\" of {}", gate.feature, gate.parent),
                true,
            ),
            Some(dep) if gate.in_default && dep.default_features => BuiltStatus::new(
                Built::Built,
                format!("Feature \"{}\" of {} is on by default", gate.feature, gate.parent),
                true,
            ),
            Some(_) => BuiltStatus::new(
                Built::NotBuilt,
                format!(
                    "Built only with feature \"{}\" of {}, which Cargo.toml does not enable; assumes no other package enables it. {}",
                    gate.feature,
                    gate.parent,
                    if gate.verified_for(&package.version) {
                        format!("The gate was read in the manifests at {}", package.version)
                    } else {
                        format!("The gate is from a table row not verified for {}", package.version)
                    }
                ),
                true,
            ),
            None => BuiltStatus::new(
                Built::Unknown,
                format!(
                    "Built only with feature \"{}\" of {}, which is not a direct dependency",
                    gate.feature, gate.parent
                ),
                false,
            ),
        };
    }

    let parents = lock.parents_of(package);
    let direct = parents.iter().any(|p| p.source.is_none());
    if direct {
        if let Some(dep) = manifest.any(&package.name) {
            return match (dep.section, dep.optional) {
                (Section::Normal, false) => {
                    BuiltStatus::new(
                        Built::Built,
                        format!("Listed in [dependencies] of {}", dep.file()),
                        false,
                    )
                }
                (Section::Normal, true) => BuiltStatus::new(
                    Built::Unknown,
                    "An optional dependency; depends on the features chosen at build time",
                    false,
                ),
                (Section::Dev, _) => BuiltStatus::new(
                    Built::Unknown,
                    "Listed in [dev-dependencies]: built for tests, not known to be in the program",
                    false,
                ),
                (Section::Build, _) => BuiltStatus::new(
                    Built::Unknown,
                    "Listed in [build-dependencies]: runs at build time, not known to be in the program",
                    false,
                ),
                (Section::Target, _) => BuiltStatus::new(
                    Built::Unknown,
                    "Listed for some platforms only",
                    false,
                ),
            };
        }
    }

    if parents.is_empty() {
        return BuiltStatus::new(
            Built::Unknown,
            "Nothing in the lock file depends on it",
            false,
        );
    }
    let mut all_not_built = true;
    let mut any_from_table = false;
    for parent in &parents {
        let status = decide(lock, manifest, parent, done, visiting);
        all_not_built &= status.built == Built::NotBuilt;
        any_from_table |= status.from_table;
    }
    if all_not_built {
        let names: Vec<String> = parents.iter().map(|p| p.label()).collect();
        return BuiltStatus::new(
            Built::NotBuilt,
            format!("Needed only by {}, which is not built", names.join(", ")),
            any_from_table,
        );
    }
    BuiltStatus::new(
        Built::Unknown,
        "The lock file does not show whether the dependency on it is optional",
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_lock, parse_manifest};

    const LOCK: &str = r#"
[[package]]
name = "app"
version = "0.1.0"
dependencies = [
 "anyhow",
 "hex",
 "sqlx",
]

[[package]]
name = "anyhow"
version = "1.0.0"
source = "registry"

[[package]]
name = "hex"
version = "0.4.0"
source = "registry"

[[package]]
name = "sqlx"
version = "0.8.6"
source = "registry"
dependencies = [
 "sqlx-mysql",
 "sqlx-postgres",
]

[[package]]
name = "sqlx-mysql"
version = "0.8.6"
source = "registry"
dependencies = [
 "rsa",
 "sha1",
]

[[package]]
name = "sqlx-postgres"
version = "0.8.6"
source = "registry"
dependencies = [
 "sha1",
]

[[package]]
name = "rsa"
version = "0.9.0"
source = "registry"

[[package]]
name = "sha1"
version = "0.10.0"
source = "registry"
"#;

    fn statuses(features: &str) -> BTreeMap<String, BuiltStatus> {
        let manifest = parse_manifest(&format!(
            "[package]\nname = \"app\"\n[dependencies]\nhex = \"0.4\"\nsqlx = {{ version = \"0.8\", features = [{features}] }}\n[dev-dependencies]\nanyhow = \"1\"\n"
        ))
        .unwrap();
        built_statuses(&parse_lock(LOCK).unwrap(), &manifest)
    }

    #[test]
    fn direct_dependencies_are_built_and_dev_dependencies_unknown() {
        let s = statuses("\"postgres\"");
        assert_eq!(s["app 0.1.0"].built, Built::Built);
        assert_eq!(s["hex 0.4.0"].built, Built::Built);
        assert_eq!(s["anyhow 1.0.0"].built, Built::Unknown);
    }

    #[test]
    fn a_gated_package_follows_the_manifest_features() {
        let s = statuses("\"postgres\"");
        assert_eq!(s["sqlx-postgres 0.8.6"].built, Built::Built);
        assert_eq!(s["sqlx-mysql 0.8.6"].built, Built::NotBuilt);
        assert!(s["sqlx-mysql 0.8.6"].from_table);
        assert!(s["sqlx-mysql 0.8.6"]
            .reason
            .contains("read in the manifests at 0.8.6"));
        let s = statuses("\"postgres\", \"mysql\"");
        assert_eq!(s["sqlx-mysql 0.8.6"].built, Built::Built);
    }

    #[test]
    fn not_built_passes_down_only_when_every_parent_is_not_built() {
        let s = statuses("\"postgres\"");
        assert_eq!(s["rsa 0.9.0"].built, Built::NotBuilt);
        assert!(s["rsa 0.9.0"].from_table);
        assert!(s["rsa 0.9.0"].reason.contains("sqlx-mysql 0.8.6"));
        // sha1 is also needed by the postgres driver.
        assert_eq!(s["sha1 0.10.0"].built, Built::Unknown);
    }

    #[test]
    fn every_package_gets_a_reason() {
        for (label, status) in statuses("") {
            assert!(!status.reason.is_empty(), "{label}");
        }
    }
}
