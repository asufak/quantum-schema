//! A record written in formats other tools read.
//!
//! Both formats are JSON and are written here by hand, from the record
//! alone. An export holds less than the record, never more: where the
//! record has no value for a field of the format, the field is left out.
//! Nothing is filled in to make a document look complete.

mod cyclonedx;
pub use cyclonedx::*;

mod sarif;
pub use sarif::*;
