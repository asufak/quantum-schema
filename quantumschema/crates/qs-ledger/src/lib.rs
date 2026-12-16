//! The file ledger.
//!
//! PQ-Trace 4.4 requires an account that adds up: every file inside the
//! boundary is examined, skipped with a reason, or not examined. This crate
//! walks the boundary, hashes each file and records how each was treated.
//! It reads files and never executes anything.

mod hash;
pub use hash::*;

mod walk;
pub use walk::{walk, Entry, ALWAYS_IGNORED};

mod revision;
pub use revision::{git_revision, git_revision_above};

mod builder;
pub use builder::*;

mod reading;
pub use reading::*;
