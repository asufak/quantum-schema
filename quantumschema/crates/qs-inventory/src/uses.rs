//! Locked packages that perform cryptography.

use crate::{built_statuses, BuiltStatus, LockFile, LockPackage, Manifest};
use qs_data::{crypto_packages, CryptoPackage};
use qs_model::Built;

/// A locked package the table knows to perform cryptography.
#[derive(Debug, Clone)]
pub struct CryptoDependency<'a> {
    pub package: &'a LockPackage,
    pub entry: &'static CryptoPackage,
    /// The chain of packages that brings it in, nearest first, without the
    /// system's own package. Empty for a direct dependency.
    pub parents: Vec<String>,
    pub status: BuiltStatus,
}

/// Lists them in lock-file order, which is sorted by name and version.
///
/// Support packages (traits, encodings, adapters) are recognised by the
/// table but are not uses in their own right, and are left out.
pub fn crypto_dependencies<'a>(
    lock: &'a LockFile,
    manifest: &Manifest,
) -> Vec<CryptoDependency<'a>> {
    let statuses = built_statuses(lock, manifest);
    let roots = lock.roots();
    let mut out = Vec::new();
    for package in &lock.packages {
        let Some(entry) = crypto_packages().get(&package.name) else {
            continue;
        };
        if !entry.class.is_use() || package.source.is_none() {
            continue;
        }
        let parents = roots
            .iter()
            .filter_map(|root| {
                // Prefer a chain that does not pass through a package known
                // not to be built: that chain is not why this one is needed.
                lock.path_through(root, package, |p| {
                    statuses[&p.label()].built != Built::NotBuilt
                })
                .or_else(|| lock.path(root, package))
            })
            .min_by_key(Vec::len)
            .map(|chain| {
                // Drop the root and the package itself; nearest parent first.
                let inner = &chain[1..chain.len() - 1];
                inner
                    .iter()
                    .rev()
                    .map(|label| display_name(lock, label))
                    .collect()
            })
            .unwrap_or_default();
        out.push(CryptoDependency {
            package,
            entry,
            parents,
            status: statuses[&package.label()].clone(),
        });
    }
    out
}

/// The bare name, or `name version` when several versions are locked.
fn display_name(lock: &LockFile, label: &str) -> String {
    let name = label.split(' ').next().unwrap_or(label);
    if lock.versions_of(name).len() > 1 {
        label.to_string()
    } else {
        name.to_string()
    }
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
 "hyper-rustls",
 "secp256k1",
 "serde",
 "sqlx",
]

[[package]]
name = "hyper-rustls"
version = "0.24.0"
source = "registry"
dependencies = [
 "rustls 0.21.12",
]

[[package]]
name = "pkcs8"
version = "0.10.0"
source = "registry"

[[package]]
name = "rsa"
version = "0.9.0"
source = "registry"
dependencies = [
 "pkcs8",
]

[[package]]
name = "rustls"
version = "0.21.12"
source = "registry"

[[package]]
name = "rustls"
version = "0.23.46"
source = "registry"

[[package]]
name = "secp256k1"
version = "0.21.3"
source = "registry"

[[package]]
name = "serde"
version = "1.0.0"
source = "registry"

[[package]]
name = "sqlx"
version = "0.8.6"
source = "registry"
dependencies = [
 "sqlx-core",
 "sqlx-mysql",
]

[[package]]
name = "sha2"
version = "0.10.9"
source = "registry"

[[package]]
name = "sqlx-core"
version = "0.8.6"
source = "registry"
dependencies = [
 "rustls 0.23.46",
 "zz-late",
]

[[package]]
name = "zz-late"
version = "1.0.0"
source = "registry"
dependencies = [
 "sha2",
]

[[package]]
name = "sqlx-mysql"
version = "0.8.6"
source = "registry"
dependencies = [
 "rsa",
 "sha2",
]
"#;
    const MANIFEST: &str = "[package]\nname = \"app\"\n[dependencies]\nhyper-rustls = \"0.24\"\nsecp256k1 = \"0.21\"\nserde = \"1\"\nsqlx = { version = \"0.8\", features = [\"postgres\"] }\n";

    fn found() -> Vec<(String, Vec<String>, Built)> {
        let lock = parse_lock(LOCK).unwrap();
        let manifest = parse_manifest(MANIFEST).unwrap();
        crypto_dependencies(&lock, &manifest)
            .into_iter()
            .map(|d| (d.package.label(), d.parents, d.status.built))
            .collect()
    }

    #[test]
    fn only_packages_that_are_uses_are_listed() {
        let labels: Vec<String> = found().into_iter().map(|f| f.0).collect();
        assert_eq!(
            labels,
            [
                "rsa 0.9.0",
                "rustls 0.21.12",
                "rustls 0.23.46",
                "secp256k1 0.21.3",
                "sha2 0.10.9",
                "sqlx-mysql 0.8.6"
            ]
        );
    }

    #[test]
    fn each_version_has_its_own_chain_of_parents() {
        let found = found();
        let parents = |label: &str| found.iter().find(|f| f.0 == label).unwrap().1.clone();
        assert_eq!(parents("rustls 0.21.12"), ["hyper-rustls"]);
        assert_eq!(parents("rustls 0.23.46"), ["sqlx-core", "sqlx"]);
        assert_eq!(parents("rsa 0.9.0"), ["sqlx-mysql", "sqlx"]);
        assert!(parents("secp256k1 0.21.3").is_empty());
    }

    #[test]
    fn the_chain_shown_avoids_packages_that_are_not_built() {
        // sha2 is reached soonest through sqlx-mysql, which is not built;
        // the chain that explains its presence goes through sqlx-core.
        let found = found();
        let sha2 = found.iter().find(|f| f.0 == "sha2 0.10.9").unwrap();
        assert_eq!(sha2.1, ["zz-late", "sqlx-core", "sqlx"]);
        assert_eq!(sha2.2, Built::Unknown);
    }

    #[test]
    fn built_status_is_carried() {
        let found = found();
        let built = |label: &str| found.iter().find(|f| f.0 == label).unwrap().2;
        assert_eq!(built("secp256k1 0.21.3"), Built::Built);
        assert_eq!(built("rsa 0.9.0"), Built::NotBuilt);
        assert_eq!(built("rustls 0.23.46"), Built::Unknown);
    }
}
