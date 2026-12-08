//! Says which column each placeholder of a statement goes to.
//!
//! `INSERT INTO tag (event_id, name, value) VALUES ($1, $2, $3)` puts the
//! third bound value in column `value`. `WHERE pub_key = $2` compares the
//! second with column `pub_key`. Only these two forms are read: a
//! placeholder standing alone as an inserted value, and a placeholder
//! directly after `column =`. A placeholder inside an expression or a
//! function call is passed over, and so is a statement that names more
//! than one table outside an INSERT.

use crate::{tokenize, Token, TokenKind};

/// How a placeholder meets its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placed {
    /// The value is written to the column.
    Inserted,
    /// The value is compared with, or assigned to, the column by `=`.
    Equals,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The placeholder's number, counted from 1: `$3` is 3, and the third
    /// `?` of a statement is 3.
    pub position: u32,
    pub table: String,
    pub column: String,
    pub placed: Placed,
}

/// The placeholder starting at `at`, if there is one: its number, when
/// written, and how many tokens it takes.
fn placeholder(tokens: &[Token], at: usize) -> Option<(Option<u32>, usize)> {
    let token = tokens.get(at)?;
    if !token.is_punct('$') && !token.is_punct('?') {
        return None;
    }
    match tokens.get(at + 1).map(|t| &t.kind) {
        Some(TokenKind::Number(n)) => Some((n.parse().ok(), 2)),
        _ if token.is_punct('?') => Some((None, 1)),
        _ => None,
    }
}

/// Every placeholder in the statement by the index of its first token,
/// with its number. Unnumbered ones are counted in the order written.
fn numbered(tokens: &[Token]) -> Vec<(usize, usize, u32)> {
    let mut found = Vec::new();
    let mut unnumbered = 0;
    let mut at = 0;
    while at < tokens.len() {
        match placeholder(tokens, at) {
            Some((number, length)) => {
                let position = number.unwrap_or_else(|| {
                    unnumbered += 1;
                    unnumbered
                });
                found.push((at, length, position));
                at += length;
            }
            None => at += 1,
        }
    }
    found
}

/// The index after the `)` that closes the `(` at `open`.
fn closing(tokens: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        if token.is_punct('(') {
            depth += 1;
        } else if token.is_punct(')') {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

/// The parts of a parenthesised list, split at commas outside any inner
/// parentheses, as ranges of token indexes.
fn parts(tokens: &[Token], open: usize, close: usize) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut start = open + 1;
    for (index, token) in tokens.iter().enumerate().take(close).skip(open + 1) {
        if token.is_punct('(') {
            depth += 1;
        } else if token.is_punct(')') {
            depth -= 1;
        } else if token.is_punct(',') && depth == 0 {
            found.push((start, index));
            start = index + 1;
        }
    }
    found.push((start, close));
    found
}

fn insert(tokens: &[Token], places: &[(usize, usize, u32)]) -> Option<Vec<Placement>> {
    let into = tokens.iter().position(|t| t.is_word("into"))?;
    let table = tokens.get(into + 1)?.name()?;
    let open = into + 2;
    if !tokens.get(open)?.is_punct('(') {
        // No column list: the order of the table's columns is not known here.
        return None;
    }
    let close = closing(tokens, open)?;
    let columns: Vec<Option<String>> = parts(tokens, open, close)
        .into_iter()
        .map(|(from, to)| (to == from + 1).then(|| tokens[from].name()).flatten())
        .collect();
    if !tokens.get(close + 1)?.is_word("values") {
        return None;
    }
    let values_open = close + 2;
    if !tokens.get(values_open)?.is_punct('(') {
        return None;
    }
    let values_close = closing(tokens, values_open)?;
    let values = parts(tokens, values_open, values_close);
    if values.len() != columns.len() {
        return None;
    }
    let mut found = Vec::new();
    for (column, (from, to)) in columns.into_iter().zip(values) {
        let Some(column) = column else { continue };
        // The value is the placeholder and nothing else.
        if let Some((_, length, position)) = places.iter().find(|(at, _, _)| *at == from) {
            if from + length == to {
                found.push(Placement {
                    position: *position,
                    table: table.clone(),
                    column,
                    placed: Placed::Inserted,
                });
            }
        }
    }
    Some(found)
}

/// The one table of an UPDATE, DELETE or SELECT; `None` if it names
/// several, or joins.
fn only_table(tokens: &[Token]) -> Option<String> {
    if tokens.iter().any(|t| t.is_word("join")) {
        return None;
    }
    let first = tokens.first()?;
    let after = if first.is_word("update") {
        0
    } else {
        let froms: Vec<usize> = tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| t.is_word("from"))
            .map(|(i, _)| i)
            .collect();
        let mut names = Vec::new();
        for from in &froms {
            names.push(tokens.get(from + 1)?.name()?);
            // `FROM a, b` names two.
            if tokens.get(from + 2).is_some_and(|t| t.is_punct(',')) {
                return None;
            }
        }
        names.dedup();
        if names.len() != 1 {
            return None;
        }
        return names.pop();
    };
    tokens.get(after + 1)?.name()
}

/// Which column each placeholder of one SQL statement goes to. Empty when
/// the statement is not in a form this reader knows.
pub fn placements(sql: &str) -> Vec<Placement> {
    let tokens = tokenize(sql);
    let places = numbered(&tokens);
    let Some(first) = tokens.first() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    if first.is_word("insert") {
        found.extend(insert(&tokens, &places).unwrap_or_default());
    }
    // `column = $n` anywhere: a WHERE, a SET, or the ON CONFLICT … DO
    // UPDATE of an insert.
    let table = if first.is_word("insert") {
        tokens
            .iter()
            .position(|t| t.is_word("into"))
            .and_then(|into| tokens.get(into + 1))
            .and_then(Token::name)
    } else {
        only_table(&tokens)
    };
    if let Some(table) = table {
        for (at, _, position) in &places {
            if *at < 2 || !tokens[at - 1].is_punct('=') {
                continue;
            }
            // `<=`, `>=`, `!=` and `<>` end in other characters before `=`.
            let Some(column) = tokens[at - 2].name() else {
                continue;
            };
            let exists = found
                .iter()
                .any(|p: &Placement| p.position == *position && p.column == column);
            if !exists {
                found.push(Placement {
                    position: *position,
                    table: table.clone(),
                    column,
                    placed: Placed::Equals,
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn got(sql: &str) -> Vec<(u32, String, String, Placed)> {
        placements(sql)
            .into_iter()
            .map(|p| (p.position, p.table, p.column, p.placed))
            .collect()
    }

    fn placed(
        position: u32,
        table: &str,
        column: &str,
        placed: Placed,
    ) -> (u32, String, String, Placed) {
        (position, table.to_string(), column.to_string(), placed)
    }

    #[test]
    fn an_insert_with_a_null_among_its_values() {
        let sql =
            "INSERT INTO tag (event_id, \"name\", value, value_hex) VALUES($1, $2, NULL, $3) \
                   ON CONFLICT (event_id, \"name\", value, value_hex) DO NOTHING";
        assert_eq!(
            got(sql),
            [
                placed(1, "tag", "event_id", Placed::Inserted),
                placed(2, "tag", "name", Placed::Inserted),
                placed(3, "tag", "value_hex", Placed::Inserted),
            ]
        );
    }

    #[test]
    fn question_marks_are_counted_in_order_and_may_be_numbered() {
        assert_eq!(
            got("INSERT OR IGNORE INTO event (event_hash, author, kind) VALUES (?, ?, 7)"),
            [
                placed(1, "event", "event_hash", Placed::Inserted),
                placed(2, "event", "author", Placed::Inserted),
            ]
        );
        assert_eq!(
            got("UPDATE account SET balance = balance - ?1 WHERE pubkey = ?2"),
            [placed(2, "account", "pubkey", Placed::Equals)]
        );
    }

    #[test]
    fn a_comparison_in_a_where_and_a_placeholder_used_twice() {
        let sql = "DELETE FROM \"event\" WHERE kind=$1 and pub_key = $2 and id not in \
                   (select id from \"event\" where kind=$1 and pub_key=$2 order by created_at desc limit 1);";
        assert_eq!(
            got(sql),
            [
                placed(1, "event", "kind", Placed::Equals),
                placed(2, "event", "pub_key", Placed::Equals),
            ]
        );
    }

    #[test]
    fn a_placeholder_inside_an_expression_is_passed_over() {
        assert!(got("INSERT INTO t (a) VALUES (lower($1))").is_empty());
        assert!(got("SELECT 1 FROM t WHERE a = lower($1)").is_empty());
        assert!(got("SELECT 1 FROM t WHERE a >= $1").is_empty());
    }

    #[test]
    fn statements_this_reader_does_not_know() {
        // No column list; two tables; a join; not SQL.
        assert!(got("INSERT INTO t VALUES ($1, $2)").is_empty());
        assert!(got("SELECT 1 FROM a, b WHERE a.x = $1").is_empty());
        assert!(got("SELECT 1 FROM a JOIN b ON a.id = b.id WHERE x = $1").is_empty());
        assert!(got("hello $1").is_empty());
        assert!(got("").is_empty());
    }
}
