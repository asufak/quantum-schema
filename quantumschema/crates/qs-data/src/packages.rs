//! Rust packages known to perform cryptography.

use qs_model::Role;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageClass {
    PublicKey,
    Tls,
    Pki,
    Pq,
    Hash,
    Symmetric,
    MacKdf,
    Rng,
    ProtocolAuth,
    TlsAdapter,
    Support,
}

impl PackageClass {
    /// True when the package is a use of cryptography in its own right,
    /// and so gets an inventory entry.
    pub fn is_use(self) -> bool {
        !matches!(self, PackageClass::Support | PackageClass::TlsAdapter)
    }

    /// True when the package's main operations are broken by a quantum
    /// computer (PQ-Trace priority classes A to C).
    pub fn quantum_vulnerable(self) -> bool {
        matches!(
            self,
            PackageClass::PublicKey | PackageClass::Tls | PackageClass::Pki
        )
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CryptoPackage {
    pub name: String,
    pub class: PackageClass,
    pub role: Role,
    pub algorithm: String,
    pub note: String,
}

impl CryptoPackage {
    /// The name as it appears in Rust source: hyphens become underscores.
    pub fn rust_ident(&self) -> String {
        self.name.replace('-', "_")
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageTable {
    pub version: String,
    #[serde(rename = "package")]
    pub packages: Vec<CryptoPackage>,
}

impl PackageTable {
    pub fn get(&self, name: &str) -> Option<&CryptoPackage> {
        self.packages.iter().find(|p| p.name == name)
    }

    /// Looks a package up by the identifier used in source code.
    pub fn by_rust_ident(&self, ident: &str) -> Option<&CryptoPackage> {
        self.packages.iter().find(|p| p.rust_ident() == ident)
    }
}

pub fn crypto_packages() -> &'static PackageTable {
    static TABLE: OnceLock<PackageTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/crypto_packages.toml"))
            .expect("crypto_packages.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique() {
        let mut names: Vec<&str> = crypto_packages()
            .packages
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(before, names.len());
    }

    #[test]
    fn every_use_names_an_algorithm() {
        for p in &crypto_packages().packages {
            assert!(
                !p.class.is_use() || !p.algorithm.is_empty(),
                "{} has no algorithm",
                p.name
            );
        }
    }

    #[test]
    fn lookup_by_source_identifier() {
        let t = crypto_packages();
        assert_eq!(
            t.by_rust_ident("hyper_rustls").unwrap().name,
            "hyper-rustls"
        );
        assert_eq!(
            t.by_rust_ident("bitcoin_hashes").unwrap().name,
            "bitcoin_hashes"
        );
        assert!(t.by_rust_ident("serde").is_none());
    }

    #[test]
    fn classes_separate_vulnerable_from_class_d() {
        let t = crypto_packages();
        assert!(t.get("secp256k1").unwrap().class.quantum_vulnerable());
        assert!(t.get("rustls").unwrap().class.quantum_vulnerable());
        assert!(!t.get("sha2").unwrap().class.quantum_vulnerable());
        assert!(!t.get("pkcs8").unwrap().class.is_use());
    }

    /// Packages the second system uses, which the table first lacked.
    #[test]
    fn packages_met_on_the_second_system_have_rows() {
        let table = crypto_packages();
        for name in [
            "ed25519-compact",
            "webauthn-rs",
            "webauthn-rs-core",
            "cryptr",
        ] {
            let row = table.get(name).unwrap_or_else(|| panic!("{name}"));
            assert!(row.class.is_use(), "{name}");
            assert!(!row.algorithm.is_empty(), "{name}");
        }
        assert!(table
            .get("ed25519-compact")
            .unwrap()
            .class
            .quantum_vulnerable());
        // Structures and traits are recognised and are not uses.
        for name in ["jose-jwk", "jose-jwa", "password-hash"] {
            assert!(!table.get(name).unwrap().class.is_use(), "{name}");
        }
        // A name is matched in source by its Rust spelling.
        assert!(table.by_rust_ident("ed25519_compact").is_some());
    }
}
