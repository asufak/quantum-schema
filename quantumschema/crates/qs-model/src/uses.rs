//! Inventory entries (PQ-Trace stage 2): one per operation and per side.

use crate::{Evidence, Location};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Producer,
    Consumer,
    Client,
    Server,
    Both,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    KeyEstablishment,
    Signature,
    Encryption,
    Hashing,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Negotiated {
    Yes,
    No,
    Unknown,
}

/// Whether a package listed in the lock file is part of the built system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Built {
    Built,
    NotBuilt,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// Chain of dependencies that bring the package in, nearest first.
    pub parents: Vec<String>,
    pub built: Built,
    /// Why, in words a reader can check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Use {
    pub id: String,
    pub operation: String,
    pub side: Side,
    pub algorithm: String,
    pub role: Role,
    pub negotiated: Negotiated,
    pub package: Package,
    pub locations: Vec<Location>,
    pub evidence: Evidence,
}
