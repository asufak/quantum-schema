//! Reads SQL table and index definitions, and configuration settings.
//!
//! Hand-written and small: it understands `CREATE TABLE` and
//! `CREATE INDEX` well enough to say which columns exist, what type and
//! length they have, and which are in a primary key, unique constraint or
//! index, and which column a placeholder of an INSERT or a comparison goes
//! to. Everything else in the SQL is skipped, and counted as skipped.

mod token;
pub use token::*;

mod sql;
pub use sql::{read_tables, Addition, Column, Key, KeyKind, Table};

mod index;
pub use index::*;

mod statement;
pub use statement::*;

mod settings;
pub use settings::*;
