//! Renders the PQ-Trace documents.
//!
//! Input is the record the engine wrote and the decisions file people
//! filled in. Nothing appears in a document that is not in one of the two.
//! The record is never changed here.

mod text;
pub use text::*;

mod decisions;
pub use decisions::*;

mod blank;
pub use blank::*;

mod status;
pub use status::*;

mod impact;
pub use impact::*;

mod scope;
pub use scope::*;

mod inventory;
pub use inventory::*;

mod flow;
pub use flow::*;

mod priority;
pub use priority::*;

mod render;
pub use render::*;
