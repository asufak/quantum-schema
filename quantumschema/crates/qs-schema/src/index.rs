//! `CREATE INDEX`, and everything SQL text defines taken together.

use crate::sql::{alter_table, column_list, create_table, statements, Cursor};
use crate::{tokenize, Addition, Table, Token};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    pub name: Option<String>,
    pub table: String,
    pub unique: bool,
    /// The access method after `USING`, lower-cased, if stated.
    pub method: Option<String>,
    /// Columns indexed by name. An entry that is an expression is left out
    /// and counted in `expressions`.
    pub columns: Vec<String>,
    pub expressions: u32,
    pub line: u32,
}

/// What one piece of SQL text defines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Schema {
    pub tables: Vec<Table>,
    pub indexes: Vec<Index>,
    /// Columns and keys added to tables by `ALTER TABLE … ADD`.
    pub additions: Vec<Addition>,
    /// Lines of statements that begin with `CREATE TABLE` or `CREATE INDEX`
    /// but could not be read. They were not examined.
    pub unread: Vec<u32>,
}

fn create_index(statement: &[Token]) -> Option<Index> {
    let mut cursor = Cursor {
        tokens: statement,
        at: 0,
    };
    let line = statement.first()?.line;
    if !cursor.word("create") {
        return None;
    }
    let unique = cursor.word("unique");
    if !cursor.word("index") {
        return None;
    }
    cursor.word("concurrently");
    cursor.if_not_exists();
    // PostgreSQL allows the name to be left out.
    let name = if cursor.peek().is_some_and(|t| t.is_word("on")) {
        None
    } else {
        cursor.name()
    };
    if !cursor.word("on") {
        return None;
    }
    cursor.word("only");
    let table = cursor.name()?;
    let method = if cursor.word("using") {
        cursor.name()
    } else {
        None
    };
    let entries = column_list(cursor.bracketed()?);
    let expressions = entries.iter().filter(|e| e.is_none()).count() as u32;
    Some(Index {
        name,
        table,
        unique,
        method,
        columns: entries.into_iter().flatten().collect(),
        expressions,
        line,
    })
}

/// True when the statement sets out to define a table or an index.
fn is_definition(statement: &[Token]) -> bool {
    statement.first().is_some_and(|t| t.is_word("create"))
        && statement
            .iter()
            .take(4)
            .any(|t| t.is_word("table") || t.is_word("index"))
}

/// Reads every table and index definition in `text`.
pub fn read_sql(text: &str) -> Schema {
    let tokens = tokenize(text);
    let mut schema = Schema::default();
    for statement in statements(&tokens) {
        if let Some(table) = create_table(statement) {
            schema.tables.push(table);
        } else if let Some(index) = create_index(statement) {
            schema.indexes.push(index);
        } else if let Some(altered) = alter_table(statement) {
            // Changes and drops are passed over: this reader keeps the
            // columns and keys a table is given, not its history.
            schema.additions.extend(altered);
        } else if crate::sql::table_from_query(statement) {
            // Nothing in it to keep, and nothing left unread.
        } else if is_definition(statement) {
            schema.unread.push(statement[0].line);
        }
    }
    schema
}

/// A cheap test for whether a string is worth reading as SQL.
pub fn looks_like_sql(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    (upper.contains("CREATE") && (upper.contains("TABLE") || upper.contains("INDEX")))
        || (upper.contains("ALTER TABLE") && upper.contains(" ADD "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_unique_and_composite_indexes() {
        let schema = read_sql(
            "CREATE UNIQUE INDEX IF NOT EXISTS event_hash_index ON event(event_hash);\nCREATE INDEX IF NOT EXISTS author_index ON event(author);\nCREATE INDEX kind_author_index ON event(kind,author);\n",
        );
        assert_eq!(schema.indexes.len(), 3);
        assert!(schema.indexes[0].unique);
        assert_eq!(schema.indexes[1].columns, ["author"]);
        assert_eq!(schema.indexes[1].line, 1);
        assert_eq!(schema.indexes[2].columns, ["kind", "author"]);
    }

    #[test]
    fn the_access_method_and_quoted_tables() {
        let schema = read_sql(
            "CREATE INDEX tag_value_idx ON tag USING btree (value);\nCREATE INDEX event_pub_key_idx ON \"event\" (pub_key);",
        );
        assert_eq!(schema.indexes[0].method.as_deref(), Some("btree"));
        assert_eq!(schema.indexes[1].table, "event");
        assert_eq!(schema.indexes[1].method, None);
    }

    #[test]
    fn expressions_are_counted_and_not_taken_for_columns() {
        let schema = read_sql("CREATE INDEX i ON t (lower(name), kind DESC);");
        assert_eq!(schema.indexes[0].columns, ["kind"]);
        assert_eq!(schema.indexes[0].expressions, 1);
    }

    #[test]
    fn tables_and_indexes_together_with_lines() {
        let schema = read_sql("\nCREATE TABLE account (pubkey varchar PRIMARY KEY);\nCREATE INDEX a ON account(pubkey);\nINSERT INTO account VALUES ('x');\n");
        assert_eq!(schema.tables.len(), 1);
        assert_eq!(schema.indexes.len(), 1);
        assert_eq!(schema.indexes[0].line, 2);
        assert!(schema.unread.is_empty());
    }

    #[test]
    fn a_definition_that_cannot_be_read_is_reported() {
        let schema = read_sql("SELECT 1;\nCREATE TABLE broken (a int;\n");
        assert!(schema.tables.is_empty());
        assert_eq!(schema.unread, [1]);
    }

    #[test]
    fn the_cheap_test() {
        assert!(looks_like_sql("create index if not exists x on y(z)"));
        assert!(!looks_like_sql(
            "SELECT max(serial_number) FROM migrations;"
        ));
        assert!(!looks_like_sql("Create your account"));
    }

    #[test]
    fn additions_are_read_with_the_definitions_around_them() {
        let schema = read_sql("-- Add tag value column\nALTER TABLE tag ADD COLUMN value_hex bytea;\nALTER TABLE tag ALTER COLUMN value DROP NOT NULL;\nCREATE INDEX tag_value_hex_idx ON tag USING btree (value_hex);\n");
        assert_eq!(schema.additions.len(), 1);
        assert_eq!(schema.additions[0].line, 1);
        assert_eq!(schema.indexes.len(), 1);
        assert!(schema.unread.is_empty());
        assert!(looks_like_sql(
            "ALTER TABLE tag ADD CONSTRAINT u UNIQUE (a, b);"
        ));
        assert!(!looks_like_sql("alter the table and add salt"));
    }

    #[test]
    fn a_table_made_from_a_query_defines_nothing_and_is_not_unread() {
        let schema = read_sql(
            "CREATE TEMP TABLE tu AS SELECT * FROM users LIMIT 1;\nCREATE TABLE IF NOT EXISTS copy AS\n  SELECT id FROM account;\nCREATE INDEX copy_id ON copy (id);\nCREATE TABLE broken AS;\nCREATE TABLE worse (a int;\n",
        );
        assert!(schema.tables.is_empty());
        // The index on it is still read.
        assert_eq!(schema.indexes.len(), 1);
        assert_eq!(schema.indexes[0].table, "copy");
        // `AS` with nothing after it is passed over the same way; a
        // column list that does not close is still reported: the sixth
        // line, counted from 0 as the reader counts.
        assert_eq!(schema.unread, [5]);
    }
}
