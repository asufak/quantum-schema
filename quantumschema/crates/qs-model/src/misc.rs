//! Leads, incidental findings, stops and impact-class states.

use crate::{Evidence, Location, Unit};
use serde::{Deserialize, Serialize};

/// A size match from PQ-Trace Annex B that is not tied to a cryptographic
/// object. A lead to investigate, not a finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lead {
    pub id: String,
    pub location: Location,
    pub value: u64,
    pub unit: Unit,
    pub note: String,
}

/// A defect unrelated to migration (PQ-Trace stage 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incidental {
    pub id: String,
    pub location: Location,
    pub description: String,
    pub evidence: Evidence,
}

/// Why tracing stopped (PQ-Trace stage 3). A fixed list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Boundary,
    ExternalParty,
    OpaqueComponent,
    RunTimeChoice,
    UnsupportedForm,
    GenericContainer,
    EffortLimit,
    NotAttempted,
}

/// A place the engine could not continue. Never a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    pub id: String,
    #[serde(rename = "use", default, skip_serializing_if = "Option::is_none")]
    pub use_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    pub reason: StopReason,
    pub note: String,
    /// Who recorded the stop. Absent means the engine.
    #[serde(default, skip_serializing_if = "crate::Origin::is_engine")]
    pub origin: crate::Origin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassState {
    Checked,
    NotApplicable,
    Deferred,
}

/// One of the fourteen impact classes and what was done about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactClassEntry {
    pub class: String,
    pub state: ClassState,
    pub reason: String,
}

/// The names of the fourteen impact classes, `I1` to `I14`.
pub fn impact_class_names() -> Vec<String> {
    (1..=14).map(|i| format!("I{i}")).collect()
}
