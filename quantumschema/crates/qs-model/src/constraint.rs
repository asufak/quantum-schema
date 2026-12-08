//! Constraints: the limits an object meets at a site.

use crate::{Evidence, Location, Unit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operator {
    Exactly,
    AtMost,
    AtLeast,
}

/// A fixed-length requirement and an upper bound are never confused
/// (PQ-Trace stage 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    Fixed,
    UpperBound,
    LowerBound,
}

/// Where the limit comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintSource {
    Code,
    Schema,
    Config,
    Documentation,
    KnownTypesTable,
    DefaultLimitsTable,
}

impl ConstraintSource {
    /// True when the limit is not in the pinned inputs but in a built-in table.
    pub fn is_table(self) -> bool {
        matches!(
            self,
            ConstraintSource::KnownTypesTable | ConstraintSource::DefaultLimitsTable
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraint {
    pub id: String,
    pub site: String,
    /// How the limit was tied to the site, when it was found somewhere
    /// else: the check, the call it was reached by, the types in between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    pub operator: Operator,
    pub value: u64,
    pub unit: Unit,
    pub kind: ConstraintKind,
    pub source: ConstraintSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Row id in a built-in table, when the source is a table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_row: Option<String>,
    /// Whether a person has checked that row against its primary source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_row_verified: Option<bool>,
    pub evidence: Evidence,
}
