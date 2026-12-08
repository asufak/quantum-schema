//! Finds where Rust source refers to a set of watched crates.
//!
//! Source is parsed, never compiled or run. This crate reports references
//! by name only: it does not follow values, so a method called on a value
//! whose type came from a watched crate is not seen.

mod imports;
pub use imports::Import;

mod refs;
pub use refs::*;

mod calls;
pub use calls::*;

mod eval;
pub use eval::evaluate;

mod values;
pub use values::*;

mod lengths;
pub use lengths::*;

mod literals;
pub use literals::*;

mod structs;
pub use structs::*;

mod flow;
pub use flow::*;

mod types;
pub use types::*;

mod graph;
pub use graph::*;

mod testcode;
