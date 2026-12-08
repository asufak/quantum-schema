//! Common default limits (PQ-Trace Annex A).

use qs_model::Unit;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefaultLimit {
    /// Stable row id, recorded in every constraint that uses the row.
    pub id: String,
    pub place: String,
    pub value: u64,
    pub unit: Unit,
    /// True when exceeding the limit is an error and not only a cost.
    pub hard: bool,
    pub note: String,
    pub verified: bool,
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitTable {
    pub version: String,
    #[serde(rename = "limit")]
    pub limits: Vec<DefaultLimit>,
}

impl LimitTable {
    pub fn get(&self, id: &str) -> Option<&DefaultLimit> {
        self.limits.iter().find(|l| l.id == id)
    }
}

pub fn default_limits() -> &'static LimitTable {
    static TABLE: OnceLock<LimitTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../tables/default_limits.toml"))
            .expect("default_limits.toml is malformed")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<&str> = default_limits()
            .limits
            .iter()
            .map(|l| l.id.as_str())
            .collect();
        let before = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    #[test]
    fn the_row_the_pilot_needed_is_present_and_hard() {
        let row = default_limits()
            .get("postgresql/btree_index_entry")
            .unwrap();
        assert_eq!(row.value, 2704);
        assert!(row.hard);
        assert!(row.verified && row.source.as_deref().unwrap().contains("PostgreSQL 17.0"));
    }

    #[test]
    fn the_strict_url_figure_has_no_primary_source_and_stays_unverified() {
        assert!(!default_limits().get("http/url-low").unwrap().verified);
        let high = default_limits().get("http/url-high").unwrap();
        assert!(
            high.verified && !high.hard,
            "RFC 9110 gives a floor, not a ceiling"
        );
    }

    #[test]
    fn unknown_row_is_none() {
        assert!(default_limits().get("no/such").is_none());
    }
}
