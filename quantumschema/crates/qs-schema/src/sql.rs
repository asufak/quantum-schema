//! `CREATE TABLE` definitions.

use crate::{tokenize, Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    /// The type as written, lower-cased, without any length: `varchar`,
    /// `character varying`, `bytea`.
    pub type_name: String,
    /// The first number in the type's brackets: 64 in `varchar(64)`.
    pub length: Option<u64>,
    /// Line of the column, counted from 0 at the start of the text.
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    PrimaryKey,
    Unique,
}

/// A primary key or unique constraint, whether written on a column or as a
/// table constraint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub kind: KeyKind,
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    pub keys: Vec<Key>,
    pub line: u32,
    pub line_end: u32,
}

impl Table {
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }
}

/// Words that end a column's type and begin its constraints.
const AFTER_TYPE: &[&str] = &[
    "not",
    "null",
    "primary",
    "unique",
    "default",
    "references",
    "check",
    "constraint",
    "collate",
    "generated",
    "autoincrement",
    "auto_increment",
    "on",
    "as",
];

/// A cursor over tokens.
pub(crate) struct Cursor<'a> {
    pub tokens: &'a [Token],
    pub at: usize,
}

impl<'a> Cursor<'a> {
    pub fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.at)
    }

    pub fn word(&mut self, keyword: &str) -> bool {
        let hit = self.peek().is_some_and(|t| t.is_word(keyword));
        self.at += usize::from(hit);
        hit
    }

    pub fn punct(&mut self, c: char) -> bool {
        let hit = self.peek().is_some_and(|t| t.is_punct(c));
        self.at += usize::from(hit);
        hit
    }

    /// `IF NOT EXISTS`, if present.
    pub fn if_not_exists(&mut self) {
        if self.word("if") {
            self.word("not");
            self.word("exists");
        }
    }

    /// A name, possibly qualified by a schema: `public.event` gives `event`.
    pub fn name(&mut self) -> Option<String> {
        let mut name = self.peek()?.name()?;
        self.at += 1;
        while self.punct('.') {
            name = self.peek()?.name()?;
            self.at += 1;
        }
        Some(name)
    }

    /// The tokens between the bracket at the cursor and its partner. The
    /// cursor ends after the closing bracket. `None` if they do not balance.
    pub fn bracketed(&mut self) -> Option<&'a [Token]> {
        if !self.punct('(') {
            return None;
        }
        let start = self.at;
        let mut depth = 1;
        while let Some(token) = self.peek() {
            self.at += 1;
            if token.is_punct('(') {
                depth += 1;
            } else if token.is_punct(')') {
                depth -= 1;
                if depth == 0 {
                    return Some(&self.tokens[start..self.at - 1]);
                }
            }
        }
        None
    }
}

/// Splits on commas that are not inside brackets.
pub(crate) fn split_top_level(tokens: &[Token]) -> Vec<&[Token]> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, token) in tokens.iter().enumerate() {
        if token.is_punct('(') {
            depth += 1;
        } else if token.is_punct(')') {
            depth -= 1;
        } else if token.is_punct(',') && depth == 0 {
            parts.push(&tokens[start..i]);
            start = i + 1;
        }
    }
    if start < tokens.len() {
        parts.push(&tokens[start..]);
    }
    parts
}

/// The plain column names in a bracketed list such as `(kind, author)`.
/// An entry that is an expression, not a name, is `None`.
pub(crate) fn column_list(tokens: &[Token]) -> Vec<Option<String>> {
    split_top_level(tokens)
        .into_iter()
        .map(|part| {
            let plain =
                part.iter().all(|t| t.name().is_some() && !t.is_punct('(')) && part.len() <= 3;
            // `name`, `name ASC`, `name DESC`, `name text_pattern_ops`.
            if plain {
                part.first().and_then(Token::name)
            } else {
                None
            }
        })
        .collect()
}

fn key_columns(cursor: &mut Cursor) -> Vec<String> {
    cursor
        .bracketed()
        .map(|inner| column_list(inner).into_iter().flatten().collect())
        .unwrap_or_default()
}

/// A table-level constraint, if `part` is one. `Some(None)` means it is a
/// constraint that is not a key (a foreign key or a check).
fn table_constraint(part: &[Token]) -> Option<Option<Key>> {
    let mut cursor = Cursor {
        tokens: part,
        at: 0,
    };
    let line = part.first()?.line;
    let name = if cursor.word("constraint") {
        cursor.name()
    } else {
        None
    };
    let kind = if cursor.word("primary") {
        cursor.word("key");
        KeyKind::PrimaryKey
    } else if cursor.word("unique") {
        cursor.word("key");
        cursor.word("index");
        KeyKind::Unique
    } else {
        let other = cursor.word("foreign") || cursor.word("check") || cursor.word("exclude");
        // A named constraint of a kind this reader does not know is still a
        // constraint, not a column.
        return (other || name.is_some()).then_some(None);
    };
    // MySQL allows a name here: `UNIQUE KEY name (cols)`.
    if !cursor.peek().is_some_and(|t| t.is_punct('(')) {
        cursor.name();
    }
    Some(Some(Key {
        kind,
        name,
        columns: key_columns(&mut cursor),
        line,
    }))
}

fn column(part: &[Token], keys: &mut Vec<Key>) -> Option<Column> {
    let first = part.first()?;
    let name = first.name()?;
    let mut cursor = Cursor {
        tokens: part,
        at: 1,
    };
    let mut type_words = Vec::new();
    let mut length = None;
    while let Some(token) = cursor.peek() {
        match &token.kind {
            TokenKind::Word(w) if !AFTER_TYPE.contains(&w.to_ascii_lowercase().as_str()) => {
                type_words.push(w.to_ascii_lowercase());
                cursor.at += 1;
            }
            TokenKind::Punct('(') => {
                let inner = cursor.bracketed()?;
                if length.is_none() {
                    if let Some(TokenKind::Number(n)) = inner.first().map(|t| &t.kind) {
                        length = n.parse().ok();
                    }
                }
            }
            _ => break,
        }
    }
    while let Some(token) = cursor.peek() {
        let kind = if token.is_word("primary") {
            Some(KeyKind::PrimaryKey)
        } else if token.is_word("unique") {
            Some(KeyKind::Unique)
        } else {
            None
        };
        if let Some(kind) = kind {
            keys.push(Key {
                kind,
                name: None,
                columns: vec![name.clone()],
                line: token.line,
            });
        }
        cursor.at += 1;
    }
    Some(Column {
        name,
        type_name: type_words.join(" "),
        length,
        line: first.line,
    })
}

/// True for `CREATE TABLE name AS SELECT …`: a table made from a query.
/// It lists no columns and can declare no key, so the statement defines
/// nothing that this reader keeps. An index made on it afterwards is a
/// statement of its own.
pub(crate) fn table_from_query(statement: &[Token]) -> bool {
    let mut cursor = Cursor {
        tokens: statement,
        at: 0,
    };
    if !cursor.word("create") {
        return false;
    }
    while cursor.word("temp") || cursor.word("temporary") || cursor.word("unlogged") {}
    if !cursor.word("table") {
        return false;
    }
    cursor.if_not_exists();
    cursor.name().is_some() && cursor.word("as")
}

/// Reads one statement as `CREATE TABLE`, if it is one.
pub(crate) fn create_table(statement: &[Token]) -> Option<Table> {
    let mut cursor = Cursor {
        tokens: statement,
        at: 0,
    };
    let line = statement.first()?.line;
    if !cursor.word("create") {
        return None;
    }
    while cursor.word("temp") || cursor.word("temporary") || cursor.word("unlogged") {}
    if !cursor.word("table") {
        return None;
    }
    cursor.if_not_exists();
    let name = cursor.name()?;
    let body = cursor.bracketed()?;
    let mut columns = Vec::new();
    let mut keys = Vec::new();
    for part in split_top_level(body) {
        match table_constraint(part) {
            Some(Some(key)) => keys.push(key),
            Some(None) => {}
            None => columns.extend(column(part, &mut keys)),
        }
    }
    let line_end = statement.last().map_or(line, |t| t.line);
    Some(Table {
        name,
        columns,
        keys,
        line,
        line_end,
    })
}

/// A column or a key added to an existing table by `ALTER TABLE … ADD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addition {
    pub table: String,
    pub column: Option<Column>,
    pub key: Option<Key>,
    pub line: u32,
}

/// Reads one statement as `ALTER TABLE … ADD` of a column, a primary key
/// or a unique constraint. `Some(None)` means it is an `ALTER TABLE` that
/// adds something else, or changes or drops something: those are not read.
pub(crate) fn alter_table(statement: &[Token]) -> Option<Option<Addition>> {
    let mut cursor = Cursor {
        tokens: statement,
        at: 0,
    };
    let line = statement.first()?.line;
    if !cursor.word("alter") || !cursor.word("table") {
        return None;
    }
    if cursor.word("if") {
        cursor.word("exists");
    }
    cursor.word("only");
    let table = cursor.name()?;
    if !cursor.word("add") {
        return Some(None);
    }
    let rest = &statement[cursor.at..];
    if let Some(found) = table_constraint(rest) {
        return Some(found.map(|mut key| {
            key.line = line;
            Addition {
                table,
                column: None,
                key: Some(key),
                line,
            }
        }));
    }
    cursor.word("column");
    cursor.if_not_exists();
    let mut keys = Vec::new();
    let column = column(&statement[cursor.at..], &mut keys)?;
    Some(Some(Addition {
        table,
        key: keys.into_iter().next(),
        column: Some(column),
        line,
    }))
}

/// Splits tokens into statements at semicolons.
pub(crate) fn statements(tokens: &[Token]) -> Vec<&[Token]> {
    tokens
        .split(|t| t.is_punct(';'))
        .filter(|s| !s.is_empty())
        .collect()
}

/// Every `CREATE TABLE` in `text`.
pub fn read_tables(text: &str) -> Vec<Table> {
    let tokens = tokenize(text);
    statements(&tokens)
        .into_iter()
        .filter_map(create_table)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNT: &str = r#"
-- Create account table
CREATE TABLE "account" (
    pubkey varchar NOT NULL,
    is_admitted BOOLEAN NOT NULL DEFAULT FALSE,
    balance BIGINT NOT NULL DEFAULT 0,
    tos_accepted_at TIMESTAMP,
    CONSTRAINT account_pkey PRIMARY KEY (pubkey)
);
"#;

    #[test]
    fn the_table_the_pilot_met() {
        let tables = read_tables(ACCOUNT);
        assert_eq!(tables.len(), 1);
        let t = &tables[0];
        assert_eq!((t.name.as_str(), t.line, t.line_end), ("account", 2, 8));
        let names: Vec<&str> = t.columns.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            ["pubkey", "is_admitted", "balance", "tos_accepted_at"]
        );
        let pubkey = t.column("pubkey").unwrap();
        assert_eq!(
            (pubkey.type_name.as_str(), pubkey.length, pubkey.line),
            ("varchar", None, 3)
        );
        assert_eq!(
            t.keys,
            [Key {
                kind: KeyKind::PrimaryKey,
                name: Some("account_pkey".into()),
                columns: vec!["pubkey".into()],
                line: 7
            }]
        );
    }

    #[test]
    fn lengths_and_types_of_several_words() {
        let t = &read_tables("CREATE TABLE t (a varchar(64), b character varying (128) NOT NULL, c numeric(10, 2), d bytea, e double precision);")[0];
        let seen: Vec<(&str, Option<u64>)> = t
            .columns
            .iter()
            .map(|c| (c.type_name.as_str(), c.length))
            .collect();
        assert_eq!(
            seen,
            [
                ("varchar", Some(64)),
                ("character varying", Some(128)),
                ("numeric", Some(10)),
                ("bytea", None),
                ("double precision", None)
            ]
        );
    }

    #[test]
    fn keys_written_on_the_column() {
        let t = &read_tables("CREATE TABLE IF NOT EXISTS event (id INTEGER PRIMARY KEY, event_hash BLOB NOT NULL UNIQUE, author BLOB);")[0];
        assert_eq!(t.keys.len(), 2);
        assert_eq!(
            (t.keys[0].kind, t.keys[0].columns[0].as_str()),
            (KeyKind::PrimaryKey, "id")
        );
        assert_eq!(
            (t.keys[1].kind, t.keys[1].columns[0].as_str()),
            (KeyKind::Unique, "event_hash")
        );
    }

    #[test]
    fn composite_keys_foreign_keys_and_checks() {
        let t = &read_tables("CREATE TABLE tag (event_id int, name text, value text, UNIQUE (event_id, name, value), FOREIGN KEY (event_id) REFERENCES event(id) ON DELETE CASCADE, CHECK (length(name) > 0));")[0];
        assert_eq!(t.columns.len(), 3);
        assert_eq!(t.keys.len(), 1);
        assert_eq!(t.keys[0].columns, ["event_id", "name", "value"]);
    }

    #[test]
    fn schema_qualified_and_temporary_tables() {
        let tables = read_tables("CREATE TEMP TABLE public.scratch (k text PRIMARY KEY);");
        assert_eq!(tables[0].name, "scratch");
    }

    #[test]
    fn other_statements_and_broken_input_give_nothing() {
        assert!(read_tables("SELECT 1; DROP TABLE x; CREATE INDEX i ON t(a);").is_empty());
        assert!(read_tables("CREATE TABLE unfinished (a int").is_empty());
        assert!(read_tables("hello, this is not SQL").is_empty());
    }

    fn added(sql: &str) -> Option<Option<Addition>> {
        let tokens = tokenize(sql);
        alter_table(statements(&tokens)[0])
    }

    #[test]
    fn a_column_and_a_unique_constraint_added_by_a_migration() {
        let column = added("ALTER TABLE tag ADD COLUMN value_hex bytea;")
            .unwrap()
            .unwrap();
        assert_eq!(column.table, "tag");
        let c = column.column.unwrap();
        assert_eq!(
            (c.name.as_str(), c.type_name.as_str()),
            ("value_hex", "bytea")
        );
        assert!(column.key.is_none());

        let key = added("ALTER TABLE tag ADD CONSTRAINT unique_constraint_name UNIQUE (event_id, \"name\", value, value_hex);")
            .unwrap()
            .unwrap();
        let k = key.key.unwrap();
        assert_eq!(k.kind, KeyKind::Unique);
        assert_eq!(k.name.as_deref(), Some("unique_constraint_name"));
        assert_eq!(k.columns, ["event_id", "name", "value", "value_hex"]);
        assert!(key.column.is_none());
    }

    #[test]
    fn other_forms_of_alter_table() {
        // Without the word COLUMN, with a key on the column, and a primary key.
        let a = added("ALTER TABLE IF EXISTS ONLY public.t ADD token varchar(64) UNIQUE")
            .unwrap()
            .unwrap();
        assert_eq!(a.table, "t");
        assert_eq!(a.column.unwrap().length, Some(64));
        assert_eq!(a.key.unwrap().columns, ["token"]);
        let k = added("ALTER TABLE t ADD PRIMARY KEY (a, b)")
            .unwrap()
            .unwrap();
        assert_eq!(k.key.unwrap().kind, KeyKind::PrimaryKey);
        // Changes, drops and other constraints are not read, and are not
        // taken for something else.
        assert_eq!(
            added("ALTER TABLE tag ALTER COLUMN value DROP NOT NULL"),
            Some(None)
        );
        assert_eq!(
            added("ALTER TABLE t ADD CONSTRAINT fk FOREIGN KEY (a) REFERENCES u(id)"),
            Some(None)
        );
        assert_eq!(added("ALTER TABLE t DROP COLUMN a"), Some(None));
        assert_eq!(added("CREATE TABLE t (a int)"), None);
    }
}
