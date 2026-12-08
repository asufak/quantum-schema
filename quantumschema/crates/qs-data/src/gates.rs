//! Packages that are only built behind another package's feature.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureGate {
    /// The package that may not be built.
    pub package: String,
    /// The package whose feature decides.
    pub parent: String,
    pub feature: String,
    /// Whether that feature is on by default.
    pub in_default: bool,
    /// Versions at which the manifests were read to confirm this row.
    #[serde(default)]
    pub verified_versions: Vec<String>,
    #[serde(default)]
    pub source: Option<String>,
}

impl FeatureGate {
    /// Whether the row was confirmed for this version of the gated package.
    pub fn verified_for(&self, version: &str) -> bool {
        self.verified_versions.iter().any(|v| v == version)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateTable {
    pub version: String,
    #[serde(rename = "gate")]
    pub gates: Vec<FeatureGate>,
}

impl GateTable {
    pub fn for_package(&self, package: &str) -> Option<&FeatureGate> {
        self.gates.iter().find(|g| g.package == package)
    }
}

pub fn feature_gates() -> &'static GateTable {
    static TABLE: OnceLock<GateTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/feature_gates.toml"))
            .expect("feature_gates.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mysql_driver_is_gated_by_the_sqlx_feature() {
        let gate = feature_gates().for_package("sqlx-mysql").unwrap();
        assert_eq!(
            (gate.parent.as_str(), gate.feature.as_str()),
            ("sqlx", "mysql")
        );
        assert!(!gate.in_default);
        assert!(gate.verified_for("0.8.6") && gate.source.is_some());
        assert!(!gate.verified_for("0.7.4"));
    }

    #[test]
    fn the_sqlite_row_is_known_to_be_incomplete_and_is_not_verified() {
        assert!(feature_gates()
            .for_package("sqlx-sqlite")
            .unwrap()
            .verified_versions
            .is_empty());
    }

    #[test]
    fn ungated_package_has_no_row() {
        assert!(feature_gates().for_package("rustls").is_none());
    }
}
