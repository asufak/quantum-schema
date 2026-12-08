//! Findings (PQ-Trace stage 6): one site and one constraint each.

use crate::{Location, Unit};
use serde::{Deserialize, Serialize};

/// Status the engine can give a finding (PQ-Trace 4.2).
///
/// `Established` is deliberately absent: only a person's recorded check,
/// in the decisions file, can establish a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Provisional,
    Conditional,
    Unresolved,
    Contradictory,
    NoImpactFoundProvisional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemediatingParty {
    OwnSystem,
    PeerOrSupplier,
    ThirdPartyNetwork,
}

/// The size before and after for one target against one constraint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SizeRow {
    pub target: String,
    pub constraint: String,
    /// Size today. `None`, written `null`, when it is not known: the
    /// algorithm in use is chosen at run time, or nothing in the system
    /// shows what it accepts. Not known is not zero.
    pub before: Option<i64>,
    pub after: i64,
    pub unit: Unit,
    /// Limit minus new size; negative when violated. For capacity
    /// findings, the number of items that fit.
    pub margin: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub violated: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub id: String,
    #[serde(rename = "use", default, skip_serializing_if = "Option::is_none")]
    pub use_id: Option<String>,
    pub site: String,
    /// One constraint, or the two sides of a contradiction.
    pub constraints: Vec<String>,
    pub impact_class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub sizes: Vec<SizeRow>,
    /// The calculation written out so that a reader can redo it.
    pub arithmetic: String,
    pub status: Status,
    /// What a person must read to check the finding.
    pub lines_to_read: Vec<Location>,
    /// Each thing the finding rests on that is not in the pinned inputs.
    pub assumptions: Vec<String>,
    pub remediating_party: RemediatingParty,
}
