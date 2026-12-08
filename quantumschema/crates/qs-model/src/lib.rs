//! Data types of the QuantumSchema record.
//!
//! The record is the engine's single output. Its shape is fixed by
//! `spec/record.schema.json`; the vocabulary comes from PQ-Trace v0.4.
//! This crate holds types and validation only.

/// Version of the record format these types read and write.
pub const SCHEMA_VERSION: &str = "0.1";

mod common;
pub use common::*;

mod ledger;
pub use ledger::*;

mod uses;
pub use uses::*;

mod site;
pub use site::*;

mod constraint;
pub use constraint::*;

mod finding;
pub use finding::*;

mod misc;
pub use misc::*;

mod coverage;
pub use coverage::*;

mod record;
pub use record::*;

mod validate;
pub use validate::validate;
