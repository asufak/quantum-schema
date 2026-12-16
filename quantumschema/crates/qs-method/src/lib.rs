//! PQ-Trace served stage by stage (`docs/method-server.md`).
//!
//! The method is held as data: its ten stages, what each records and
//! what must hold before a stage is left. Nothing here adds to the
//! method; every row names the section it was taken from.

mod method;
pub use method::*;
