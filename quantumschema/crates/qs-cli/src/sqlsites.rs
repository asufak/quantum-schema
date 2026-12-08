//! Detector: database columns, keys and indexes that hold cryptographic
//! objects.
//!
//! A key stored in an indexed column must fit in an index entry. On
//! PostgreSQL an entry that is too large makes the insert fail. The engine
//! reads table and index definitions from strings embedded in source and
//! from `.sql` files, and picks out columns by name: it has not traced what
//! is written to them.

use crate::{Inventory, Sources};
use qs_data::{default_limits, object_named};
use qs_ledger::{locate, LedgerBuilder};
use qs_model::{
    Action, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Examined, Location,
    Multiplicity, Object, Operator, Site, StopReason, Unit,
};
use qs_schema::{looks_like_sql, read_sql, KeyKind, Schema, Table};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    PostgreSql,
    Sqlite,
    MySql,
    Unknown,
}

impl Dialect {
    /// Guessed from the path of the file the SQL is in. The SQL itself is
    /// rarely enough to tell.
    pub fn of_path(path: &str) -> Dialect {
        let lower = path.to_ascii_lowercase();
        if lower.contains("postgres") || lower.contains("pgsql") || lower.contains("/pg/") {
            Dialect::PostgreSql
        } else if lower.contains("sqlite") {
            Dialect::Sqlite
        } else if lower.contains("mysql") || lower.contains("maria") {
            Dialect::MySql
        } else {
            Dialect::Unknown
        }
    }

    /// The row of the default-limits table for an index entry, if the
    /// database has such a limit.
    fn index_limit_row(self) -> Option<&'static str> {
        match self {
            Dialect::PostgreSql => Some("postgresql/btree_index_entry"),
            Dialect::MySql => Some("mysql/innodb_index_key"),
            Dialect::Sqlite | Dialect::Unknown => None,
        }
    }
}

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SqlSummary {
    pub literals_read: u64,
    pub files_read: u64,
    pub tables: u64,
    pub indexes: u64,
    pub unread: u64,
    pub unknown_dialect: u64,
}

fn encoding_of(type_name: &str) -> Encoding {
    let binary = ["bytea", "blob", "binary", "varbinary"];
    if binary.iter().any(|b| type_name.starts_with(b)) {
        Encoding::Raw
    } else {
        // Text: hex, Base64 or something else. Not established here.
        Encoding::Unknown
    }
}

/// Whether a column of this type can hold data of any length, and so
/// could hold a key or a signature. Numbers, dates and flags cannot.
fn holds_variable_data(type_name: &str) -> bool {
    let lower = type_name.to_ascii_lowercase();
    [
        "text",
        "varchar",
        "character",
        "char",
        "citext",
        "bytea",
        "blob",
        "binary",
        "varbinary",
        "json",
        "jsonb",
        "string",
        "clob",
    ]
    .iter()
    .any(|t| lower.starts_with(t))
}

fn describe(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "a public key",
        Object::PrivateKey => "a private key",
        Object::Signature => "a signature",
        _ => "a cryptographic object",
    }
}

/// One piece of SQL text with the line its first line is on in the file.
struct Piece {
    schema: Schema,
    first_line: u32,
}

struct FileSql<'a> {
    path: &'a str,
    dialect: Dialect,
    pieces: Vec<Piece>,
    locate: &'a dyn Fn(u32, u32) -> Option<Location>,
}

fn record_file(file: &FileSql, inventory: &mut Inventory, summary: &mut SqlSummary) {
    // The latest definition of each table in the file, for column types.
    let mut tables: BTreeMap<&str, &Table> = BTreeMap::new();
    for piece in &file.pieces {
        for table in &piece.schema.tables {
            tables.insert(table.name.as_str(), table);
        }
    }
    let indexed_site = |inventory: &mut Inventory,
                        table: &str,
                        column: &str,
                        lines: (u32, u32),
                        enclosing: String,
                        limit_applies: bool| {
        let Some(location) = (file.locate)(lines.0, lines.1) else {
            return;
        };
        // From the table's definition, or from a later ALTER TABLE.
        let type_name = tables
            .get(table)
            .and_then(|t| t.column(column))
            .or_else(|| {
                file.pieces
                    .iter()
                    .flat_map(|p| &p.schema.additions)
                    .filter(|a| a.table == table)
                    .filter_map(|a| a.column.as_ref())
                    .find(|c| c.name == column)
            })
            .map(|c| c.type_name.as_str());
        let limit_row = file
            .dialect
            .index_limit_row()
            .and_then(|id| default_limits().get(id))
            .filter(|_| limit_applies);
        let mut remembered = crate::IndexedColumn {
            path: file.path.to_string(),
            table: table.to_string(),
            column: column.to_string(),
            type_name: type_name.map(str::to_string),
            location: location.clone(),
            enclosing: enclosing.clone(),
            limit_row: limit_row.map(|row| row.id.clone()),
            site: None,
        };
        let Some(object) = object_named(column) else {
            inventory.indexed.push(remembered);
            // Not a key by its name. If it can hold one and the database
            // limits index entries, say that it was passed over: silence
            // here would read as "no impact".
            if let (Some(row), true) = (limit_row, type_name.is_none_or(holds_variable_data)) {
                let kind = match type_name {
                    Some(name) => format!("type {name}"),
                    None => "type not found in this file".to_string(),
                };
                inventory.add_stop(
                    StopReason::NotAttempted,
                    Some(location),
                    format!(
                        "{enclosing}: column {column} ({kind}) is indexed and can hold data of any length. Its name does not say it holds a key or signature, and what is stored in it was not traced. If it does hold one, the entry must fit {} bytes (row {})",
                        row.value, row.id
                    ),
                );
            }
            return;
        };
        let site = inventory.add_site(Site {
            id: String::new(),
            use_id: None,
            basis: Some(format!(
                "Column {column} of table {table}: taken to hold {} by its name",
                describe(object)
            )),
            object,
            subject: None,
            location,
            action: Action::Index,
            encoding: type_name.map_or(Encoding::Unknown, encoding_of),
            multiplicity: Multiplicity::single(),
            enclosing: Some(enclosing),
            today: None,
            route: None,
            evidence: Evidence::located(),
        });
        remembered.site = Some(site.clone());
        inventory.indexed.push(remembered);
        if let Some(row) = limit_row {
            inventory.add_constraint(Constraint {
                id: String::new(),
                site,
                basis: None,
                operator: Operator::AtMost,
                value: row.value,
                unit: row.unit,
                kind: ConstraintKind::UpperBound,
                source: ConstraintSource::DefaultLimitsTable,
                location: None,
                table_row: Some(row.id.clone()),
                table_row_verified: Some(row.verified),
                evidence: Evidence::from_table(),
            });
        }
    };

    for piece in &file.pieces {
        let base = piece.first_line;
        summary.tables += piece.schema.tables.len() as u64;
        summary.indexes += piece.schema.indexes.len() as u64;
        for table in &piece.schema.tables {
            for key in &table.keys {
                let kind = match key.kind {
                    KeyKind::PrimaryKey => "primary key",
                    KeyKind::Unique => "unique constraint",
                };
                for column in &key.columns {
                    let column_line = table.column(column).map_or(key.line, |c| c.line);
                    let lines = (
                        base + column_line.min(key.line),
                        base + column_line.max(key.line),
                    );
                    let mut enclosing = format!("{kind} of table {}", table.name);
                    if key.columns.len() > 1 {
                        enclosing.push_str(&format!(" ({})", key.columns.join(", ")));
                    }
                    indexed_site(inventory, &table.name, column, lines, enclosing, true);
                }
            }
            // A declared length limits the column whether or not it is indexed.
            for column in &table.columns {
                let (Some(object), Some(length)) = (object_named(&column.name), column.length)
                else {
                    continue;
                };
                let Some(location) = (file.locate)(base + column.line, base + column.line) else {
                    continue;
                };
                let binary = encoding_of(&column.type_name) == Encoding::Raw;
                let site = inventory.add_site(Site {
                    id: String::new(),
                    use_id: None,
                    basis: Some(format!(
                        "Column {} of table {}: taken to hold {} by its name",
                        column.name,
                        table.name,
                        describe(object)
                    )),
                    object,
                    subject: None,
                    location: location.clone(),
                    action: Action::Store,
                    encoding: encoding_of(&column.type_name),
                    multiplicity: Multiplicity::single(),
                    enclosing: Some(format!(
                        "column of type {}({length}) in table {}",
                        column.type_name, table.name
                    )),
                    today: None,
                    route: None,
                    evidence: Evidence::located(),
                });
                inventory.add_constraint(Constraint {
                    id: String::new(),
                    site,
                    basis: None,
                    operator: Operator::AtMost,
                    value: length,
                    unit: if binary {
                        Unit::Bytes
                    } else {
                        Unit::Characters
                    },
                    kind: ConstraintKind::UpperBound,
                    source: ConstraintSource::Schema,
                    location: Some(location),
                    table_row: None,
                    table_row_verified: None,
                    evidence: Evidence::located(),
                });
            }
        }
        // Keys added to a table after it was created.
        for addition in &piece.schema.additions {
            let Some(key) = &addition.key else { continue };
            let kind = match key.kind {
                KeyKind::PrimaryKey => "primary key",
                KeyKind::Unique => "unique constraint",
            };
            for column in &key.columns {
                let line = base + key.line;
                let mut enclosing =
                    format!("{kind} of table {}, added by ALTER TABLE", addition.table);
                if key.columns.len() > 1 {
                    enclosing.push_str(&format!(" ({})", key.columns.join(", ")));
                }
                indexed_site(
                    inventory,
                    &addition.table,
                    column,
                    (line, line),
                    enclosing,
                    true,
                );
            }
        }
        for index in &piece.schema.indexes {
            // The default limit in the table is for b-tree entries.
            let btree = index.method.as_deref().is_none_or(|m| m == "btree");
            let name = index.name.as_deref().unwrap_or("(unnamed)");
            let kind = if index.unique {
                "unique index"
            } else {
                "index"
            };
            for column in &index.columns {
                let enclosing = format!(
                    "{kind} {name} on table {} ({})",
                    index.table,
                    index.columns.join(", ")
                );
                let line = base + index.line;
                indexed_site(
                    inventory,
                    &index.table,
                    column,
                    (line, line),
                    enclosing,
                    btree,
                );
            }
        }
        for line in &piece.schema.unread {
            summary.unread += 1;
            inventory.add_stop(
                StopReason::UnsupportedForm,
                (file.locate)(base + line, base + line),
                format!(
                    "{}: a table or index definition could not be read; it was not examined",
                    file.path
                ),
            );
        }
    }
    let has_sites = file.pieces.iter().any(|p| {
        !p.schema.tables.is_empty()
            || !p.schema.indexes.is_empty()
            || !p.schema.additions.is_empty()
    });
    if has_sites && file.dialect == Dialect::Unknown {
        summary.unknown_dialect += 1;
    }
}

/// The text between the quotes of a string literal as written.
fn literal_content(source: &str) -> Option<&str> {
    let open = source.find('"')?;
    let close = source.rfind('"')?;
    (close > open).then(|| &source[open + 1..close])
}

/// Reads SQL from string literals in Rust source and from `.sql` files.
pub fn detect_sql_sites(
    sources: &Sources,
    builder: &mut LedgerBuilder,
    inventory: &mut Inventory,
) -> SqlSummary {
    let mut summary = SqlSummary::default();
    for (path, file) in &sources.files {
        let mut pieces = Vec::new();
        for literal in file.parsed.string_literals() {
            let Some(content) = literal_content(&literal.source).filter(|c| looks_like_sql(c))
            else {
                continue;
            };
            summary.literals_read += 1;
            pieces.push(Piece {
                schema: read_sql(content),
                first_line: literal.line,
            });
        }
        if pieces.is_empty() {
            continue;
        }
        let locator = |start: u32, end: u32| sources.locate(path, start, end);
        let sql = FileSql {
            path,
            dialect: Dialect::of_path(path),
            pieces,
            locate: &locator,
        };
        record_file(&sql, inventory, &mut summary);
    }
    for path in builder
        .paths()
        .into_iter()
        .filter(|p| p.to_ascii_lowercase().ends_with(".sql"))
    {
        let Ok(bytes) = builder.read(&path) else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        builder.mark(&path, Examined::Searched, None);
        summary.files_read += 1;
        let locator = |start: u32, end: u32| locate(&path, &bytes, start, end);
        let sql = FileSql {
            path: &path,
            dialect: Dialect::of_path(&path),
            pieces: vec![Piece {
                schema: read_sql(text),
                first_line: 1,
            }],
            locate: &locator,
        };
        record_file(&sql, inventory, &mut summary);
    }
    summary
}
