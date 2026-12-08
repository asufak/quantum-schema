//! The coverage statement (PQ-Trace 4.4).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceState {
    Examined,
    PartlyExamined,
    NotExamined,
}

/// One of the asset sources of PQ-Trace stage 2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetSource {
    pub source: String,
    pub state: SourceState,
    pub note: String,
}

/// Findings counted by status. `established` is always zero in a record:
/// the engine cannot establish anything.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusCounts {
    pub established: u64,
    pub provisional: u64,
    pub conditional: u64,
    pub unresolved: u64,
    pub contradictory: u64,
    pub no_impact_found: u64,
}

/// A miss rate measured with planted controls (PQ-Trace 4.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissRate {
    pub planted: u32,
    pub missed: u32,
    /// True when the cases were written by whoever wrote the search.
    pub self_graded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolEntry {
    pub name: String,
    pub version: String,
    pub blind_spots: Vec<String>,
    /// `None` means not measured, and is written as `null`.
    pub miss_rate: Option<MissRate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Completeness {
    pub estimate: String,
    pub basis: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub asset_sources: Vec<AssetSource>,
    pub findings_by_status: StatusCounts,
    pub incidental_count: u64,
    pub tools: Vec<ToolEntry>,
    pub completeness: Completeness,
}
