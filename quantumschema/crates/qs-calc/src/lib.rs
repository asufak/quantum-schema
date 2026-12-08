//! The arithmetic of PQ-Trace stage 6.
//!
//! Everything here is a pure function of the record so far and the built-in
//! tables. Each result carries the calculation written out in words, so
//! that a reader can redo it, and the assumptions it rests on.

mod size;
pub use size::*;

mod margin;
pub use margin::*;

mod entry;
pub use entry::*;

mod reference;
pub use reference::*;

mod findings;
pub use findings::*;

mod capacity;
pub use capacity::*;
