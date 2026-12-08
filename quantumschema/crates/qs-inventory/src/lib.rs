//! The dependency inventory (PQ-Trace stage 2, source "Dependencies").
//!
//! Reads the manifest and the lock file. It never asks Cargo anything and
//! never builds: what the files alone cannot show is recorded as unknown.

mod lock;
pub use lock::*;

mod graph;

mod manifest;
pub use manifest::*;

mod built;
pub use built::*;

mod uses;
pub use uses::*;
