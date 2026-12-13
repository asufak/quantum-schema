//! The record: everything one run found.

use crate::{
    Constraint, Coverage, Finding, ImpactClassEntry, Incidental, Lead, Ledger, Site, Stop, Use,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Method {
    pub name: String,
    pub version: String,
}

/// Version of each built-in table used, so that a finding can be traced
/// to the exact row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataTables {
    pub pq_sizes: String,
    pub classical_sizes: String,
    pub default_limits: String,
    pub known_types: String,
    /// Absent in records written before the protocol table existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocols: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_limits: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub name: String,
    pub version: String,
    pub data_tables: DataTables,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionKind {
    Git,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct System {
    pub name: String,
    pub revision_kind: RevisionKind,
    /// Commit id, or a hash over the ledger when there is no repository.
    pub revision: String,
    /// Where the system lies inside the repository the commit is of,
    /// when it is not the whole of it: `server`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub algorithm: String,
    pub also: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub schema_version: String,
    pub method: Method,
    pub tool: Tool,
    pub system: System,
    pub target: Target,
    /// True when no observed source was examined. Always true for the engine.
    pub static_only: bool,
    /// True when an assistant stated some of the facts and the engine
    /// checked them only for the text they cite
    /// (`docs/assisted-assessment.md`). Such a record is not the output
    /// of deterministic analysis and must say so wherever it is shown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assisted: bool,
    pub ledger: Ledger,
    pub uses: Vec<Use>,
    pub sites: Vec<Site>,
    pub constraints: Vec<Constraint>,
    pub findings: Vec<Finding>,
    pub leads: Vec<Lead>,
    pub incidental: Vec<Incidental>,
    pub stops: Vec<Stop>,
    pub impact_classes: Vec<ImpactClassEntry>,
    pub coverage: Coverage,
}
