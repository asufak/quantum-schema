//! Built-in tables of QuantumSchema.
//!
//! Each table is a TOML file under `tables/`, compiled into the binary, so
//! that sizes and limits can be reviewed as plain text and are versioned
//! with the tool. Every row carries a `verified` flag. A finding that uses
//! an unverified row is Conditional (PQ-Trace 4.2, stage 6).

mod pq;
pub use pq::*;

mod encoding;
pub use encoding::*;

mod classical;
pub use classical::*;

mod limits;
pub use limits::*;

mod packages;
pub use packages::*;

mod gates;
pub use gates::*;

mod types;
pub use types::*;

mod names;
pub use names::*;

mod protocols;
pub use protocols::*;

mod library_limits;
pub use library_limits::*;

mod sources;
pub use sources::*;
