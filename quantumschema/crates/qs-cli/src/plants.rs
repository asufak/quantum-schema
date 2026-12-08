//! Planted cases for the self-test (PQ-Trace 4.7).
//!
//! Each case is a small file, added to a copy of the system, that holds
//! one thing the engine ought to report. Half are written in the form the
//! detectors were built for; half are written another way a real system
//! might write the same thing. The second half is where the misses are
//! expected, and the point of planting them is to count those misses
//! rather than assume there are none.
//!
//! The cases were written by the authors of the detectors. A miss rate
//! measured with them is self-graded and is reported as such.

use qs_data::KnownType;

/// Directory, inside the copy, that holds every planted file.
pub const PLANT_DIR: &str = "qs-planted";

/// What must be in the record for a planted case to count as found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// A site covering the line.
    Site,
    /// A site covering the line, and a finding at that site.
    Finding,
    /// A lead on the line.
    Lead,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plant {
    pub name: &'static str,
    /// What was planted, in words, for the report.
    pub what: &'static str,
    /// Path inside the copy.
    pub file: String,
    pub content: String,
    /// Text that occurs on exactly one line of `content`: the planted line.
    needle: String,
    pub expect: Expect,
}

impl Plant {
    fn new(
        name: &'static str,
        what: &'static str,
        file: &str,
        content: String,
        needle: &str,
        expect: Expect,
    ) -> Plant {
        Plant {
            name,
            what,
            file: format!("{PLANT_DIR}/{file}"),
            content,
            needle: needle.to_string(),
            expect,
        }
    }

    /// The 1-based line the planted thing is on.
    pub fn line(&self) -> u32 {
        let index = self.content.lines().position(|l| l.contains(&self.needle));
        index.map_or(0, |i| i as u32 + 1)
    }
}

/// The planted cases. `parse` is a row of the known-types table for a
/// library the system uses; without one, the six cases that need a library
/// call are left out, and the caller reports that.
pub fn plants(parse: Option<&KnownType>) -> Vec<Plant> {
    let mut out = Vec::new();

    if let Some(row) = parse {
        let call = format!("{}::{}::{}", row.krate, row.types[0], row.function);
        out.push(Plant::new(
            "parse-full-path",
            "A parse into a fixed-size library type, written with its full path",
            "parse.rs",
            format!("pub fn planted(text: &str) -> bool {{\n    {call}(text).is_ok()\n}}\n"),
            &call,
            Expect::Finding,
        ));
        out.push(Plant::new(
            "parse-type-alias",
            "The same parse, reached through a type alias",
            "parse_alias.rs",
            format!(
                "type PlantedAlias = {}::{};\n\npub fn planted(text: &str) -> bool {{\n    PlantedAlias::{}(text).is_ok()\n}}\n",
                row.krate, row.types[0], row.function
            ),
            &format!("PlantedAlias::{}", row.function),
            Expect::Finding,
        ));

        // Tracing. Each case has its own types, so that one cannot be
        // found through another.
        let traced = |letter: &str, filter: &str| {
            format!(
                "pub struct PlantedNote{letter} {{\n    pub signer: String,\n}}\n\nimpl PlantedNote{letter} {{\n    pub fn check(&self) -> bool {{\n        {call}(&self.signer).is_ok()\n    }}\n}}\n\n{filter}"
            )
        };
        out.push(Plant::new(
            "field-parsed",
            "A field that a library parse reads",
            "traced_field.rs",
            format!(
                "pub struct PlantedSigned {{\n    pub planted_key_text: String,\n}}\n\nimpl PlantedSigned {{\n    pub fn check(&self) -> bool {{\n        {call}(&self.planted_key_text).is_ok()\n    }}\n}}\n"
            ),
            "pub planted_key_text",
            Expect::Site,
        ));
        // A key written to a column whose name does not say so. Unlike
        // key-column-other-name below, code here writes to the column.
        let stored = |letter: &str, column: &str, save: &str| {
            format!(
                "pub struct PlantedAuthor{letter} {{\n    pub planted_author: String,\n}}\n\nimpl PlantedAuthor{letter} {{\n    pub fn check(&self) -> bool {{\n        {call}(&self.planted_author).is_ok()\n    }}\n}}\n\npub const SCHEMA: &str = r#\"\nCREATE TABLE qs_planted_story_{column} (\n    {column} TEXT PRIMARY KEY,\n    body TEXT\n);\n\"#;\n\npub async fn save(author: &PlantedAuthor{letter}, db: &Db) {{\n{save}}}\n"
            )
        };
        out.push(Plant::new(
            "column-other-name-written",
            "A PostgreSQL primary key under another name, with code that writes a parsed field to it",
            "written_postgres.rs",
            stored(
                "W",
                "writer",
                "    sqlx::query(\"INSERT INTO qs_planted_story_writer (writer, body) VALUES ($1, $2)\")\n        .bind(&author.planted_author)\n        .bind(\"text\")\n        .execute(db)\n        .await;\n",
            ),
            "writer TEXT PRIMARY KEY",
            Expect::Finding,
        ));
        out.push(Plant::new(
            "column-other-name-query-in-a-variable",
            "The same, with the text of the query held in a variable",
            "written_variable_postgres.rs",
            stored(
                "V",
                "scribe",
                "    let text = \"INSERT INTO qs_planted_story_scribe (scribe, body) VALUES ($1, $2)\";\n    sqlx::query(text)\n        .bind(&author.planted_author)\n        .bind(\"text\")\n        .execute(db)\n        .await;\n",
            ),
            "scribe TEXT PRIMARY KEY",
            Expect::Finding,
        ));
        out.push(Plant::new(
            "column-other-name-params-list",
            "The same, with the value passed in a params! list",
            "written_params_postgres.rs",
            stored(
                "X",
                "penman",
                "    db.execute(\n        \"INSERT INTO qs_planted_story_penman (penman, body) VALUES (?1, ?2)\",\n        params![&author.planted_author, \"text\"],\n    );\n",
            ),
            "penman TEXT PRIMARY KEY",
            Expect::Finding,
        ));
        out.push(Plant::new(
            "list-compared-through-a-call",
            "A list matched against a parsed field through a helper function",
            "traced_list.rs",
            traced(
                "A",
                "pub struct PlantedFilterA {\n    pub planted_signers: Vec<String>,\n}\n\nfn planted_any(list: &[String], wanted: &str) -> bool {\n    list.iter().any(|entry| entry == wanted)\n}\n\nimpl PlantedFilterA {\n    pub fn matches(&self, note: &PlantedNoteA) -> bool {\n        planted_any(&self.planted_signers, &note.signer)\n    }\n}\n",
            ),
            "pub planted_signers",
            Expect::Site,
        ));
        out.push(Plant::new(
            "list-compared-after-destructuring",
            "The same list, matched after the parsed field is taken out with a pattern",
            "traced_pattern.rs",
            traced(
                "B",
                "pub struct PlantedFilterB {\n    pub planted_owners: Vec<String>,\n}\n\nimpl PlantedFilterB {\n    pub fn matches(&self, note: &PlantedNoteB) -> bool {\n        let PlantedNoteB { signer } = note;\n        self.planted_owners.contains(signer)\n    }\n}\n",
            ),
            "pub planted_owners",
            Expect::Site,
        ));
        out.push(Plant::new(
            "list-compared-through-a-getter",
            "The same list, matched against the parsed field read through a method",
            "traced_getter.rs",
            traced(
                "C",
                "impl PlantedNoteC {\n    pub fn signer(&self) -> &str {\n        &self.signer\n    }\n}\n\npub struct PlantedFilterC {\n    pub planted_readers: Vec<String>,\n}\n\nimpl PlantedFilterC {\n    pub fn matches(&self, note: &PlantedNoteC) -> bool {\n        self.planted_readers.iter().any(|reader| reader == note.signer())\n    }\n}\n",
            ),
            "pub planted_readers",
            Expect::Site,
        ));
    }

    // A protocol message recognised by its fields, and its list tied to a
    // limit. Each case has its own type and its own limit.
    let event = |letter: &str, rest: &str| {
        format!(
            "pub struct PlantedEvent{letter} {{\n    pub id: String,\n    pub pubkey: String,\n    pub created_at: u64,\n    pub kind: u64,\n    pub tags: Vec<Vec<String>>, // planted {letter}\n    pub content: String,\n    pub sig: String,\n}}\n\n{rest}"
        )
    };
    out.push(Plant::new(
        "protocol-list",
        "A struct with the fields of a Nostr event: its tags hold keys",
        "protocol_event.rs",
        event("P", ""),
        "// planted P",
        Expect::Site,
    ));
    out.push(Plant::new(
        "protocol-list-limited",
        "The same, with the text it is parsed from checked against a limit",
        "protocol_limited.rs",
        event(
            "Q",
            "pub const MAX_PLANTED_EVENT_Q_BYTES: usize = 65536;\n\npub fn read(text: &str) -> Result<PlantedEventQ, ()> {\n    if text.len() > MAX_PLANTED_EVENT_Q_BYTES {\n        return Err(());\n    }\n    let parsed: Result<PlantedEventQ, ()> = serde_json::from_str(text).map_err(|_| ());\n    parsed\n}\n",
        ),
        "// planted Q",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "protocol-list-limited-turbofish",
        "The same, with the type named on the parse call",
        "protocol_turbofish.rs",
        event(
            "R",
            "pub const MAX_PLANTED_EVENT_R_BYTES: usize = 65536;\n\npub fn read(text: &str) -> Option<PlantedEventR> {\n    if text.len() > MAX_PLANTED_EVENT_R_BYTES {\n        return None;\n    }\n    serde_json::from_str::<PlantedEventR>(text).ok()\n}\n",
        ),
        "// planted R",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "protocol-list-limited-returned",
        "The same, with the type given only by what the function returns, and the check written the other way round",
        "protocol_returned.rs",
        event(
            "S",
            "pub const MAX_PLANTED_EVENT_S_BYTES: usize = 65536;\n\npub fn read(text: &str) -> Result<PlantedEventS, serde_json::Error> {\n    assert!(MAX_PLANTED_EVENT_S_BYTES >= text.len());\n    serde_json::from_str(text)\n}\n",
        ),
        "// planted S",
        Expect::Finding,
    ));

    // A document known from the protocol table by its URL.
    out.push(Plant::new(
        "document-names",
        "A NIP-05 names document fetched in a function that defines a limit for the response",
        "names_document.rs",
        "pub async fn planted(domain: &str, client: &Client) -> bool {\n    const MAX_PLANTED_NAMES_BYTES: u64 = 65536;\n    let url = format!(\"https://{}/.well-known/nostr.json?name=planted-a\", domain);\n    client.get(url).await.len() <= MAX_PLANTED_NAMES_BYTES\n}\n"
            .to_string(),
        "name=planted-a",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "document-names-limit-outside",
        "The same, with the limit defined as a constant outside the function",
        "names_document_outside.rs",
        "pub const MAX_PLANTED_DOCUMENT_BYTES: u64 = 65536;\n\npub async fn planted(domain: &str, client: &Client) -> bool {\n    let url = format!(\"https://{}/.well-known/nostr.json?name=planted-b\", domain);\n    client.get(url).await.len() <= MAX_PLANTED_DOCUMENT_BYTES\n}\n"
            .to_string(),
        "name=planted-b",
        Expect::Finding,
    ));

    // A signed token under a length limit: nothing at the check says a
    // signature is inside; the protocol table's row for the form does.
    out.push(Plant::new(
        "token-length-limit",
        "A token whose length is checked against a limit and which is then split on '.' as a JWS in compact form",
        "token_limit.rs",
        "pub const MAX_PLANTED_TOKEN_LEN: usize = 8192;\n\npub fn planted_jwt(token: &str) -> bool {\n    if token.len() > MAX_PLANTED_TOKEN_LEN {\n        return false;\n    }\n    token.split('.').count() == 3\n}\n"
            .to_string(),
        "token.len() > MAX_PLANTED_TOKEN_LEN",
        Expect::Finding,
    ));

    out.push(Plant::new(
        "limit-constant",
        "A size limit as a named constant",
        "limits.rs",
        "pub const MAX_PLANTED_SIGNATURE_BYTES: usize = 4096;\n".to_string(),
        "MAX_PLANTED_SIGNATURE_BYTES",
        Expect::Site,
    ));
    out.push(Plant::new(
        "limit-toml",
        "A size limit in a TOML configuration file",
        "settings.toml",
        "[limits]\nmax_planted_event_bytes = 2048\n".to_string(),
        "max_planted_event_bytes",
        Expect::Site,
    ));
    out.push(Plant::new(
        "limit-yaml",
        "The same limit in a YAML configuration file",
        "settings.yaml",
        "limits:\n  max_planted_event_bytes: 2048\n".to_string(),
        "max_planted_event_bytes",
        Expect::Site,
    ));

    out.push(Plant::new(
        "key-column-by-name",
        "A PostgreSQL primary key on a column named pubkey",
        "store_postgres.rs",
        "pub const SCHEMA: &str = r#\"\nCREATE TABLE qs_planted_account (\n    pubkey TEXT PRIMARY KEY,\n    balance BIGINT\n);\n\"#;\n"
            .to_string(),
        "pubkey TEXT PRIMARY KEY",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "key-column-other-name",
        "A PostgreSQL primary key holding a key in a column named author",
        "authors_postgres.rs",
        "pub const SCHEMA: &str = r#\"\nCREATE TABLE qs_planted_post (\n    author TEXT PRIMARY KEY,\n    body TEXT\n);\n\"#;\n"
            .to_string(),
        "author TEXT PRIMARY KEY",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "key-index-sql-file",
        "An index on a pubkey column in a .sql file",
        "schema.sql",
        "CREATE TABLE qs_planted_invoice (id INTEGER, pubkey TEXT);\nCREATE INDEX qs_planted_invoice_pubkey ON qs_planted_invoice (pubkey);\n"
            .to_string(),
        "CREATE INDEX qs_planted_invoice_pubkey",
        Expect::Site,
    ));

    out.push(Plant::new(
        "url-placeholder",
        "A key placed in a URL query string through a format placeholder",
        "pages.rs",
        "pub fn planted(key: &str) -> String {\n    format!(\"/qs-planted/account?pubkey={}\", key)\n}\n"
            .to_string(),
        "/qs-planted/account?pubkey=",
        Expect::Finding,
    ));
    out.push(Plant::new(
        "url-concatenation",
        "The same URL built by joining strings",
        "pages_joined.rs",
        "pub fn planted(key: &str) -> String {\n    String::from(\"/qs-planted/joined?pubkey=\") + key\n}\n"
            .to_string(),
        "/qs-planted/joined?pubkey=",
        Expect::Finding,
    ));

    out.push(Plant::new(
        "length-literal",
        "A length compared with the literal 64",
        "lengths.rs",
        "pub fn planted(key: &str) -> bool {\n    key.len() == 64\n}\n".to_string(),
        "key.len() == 64",
        Expect::Lead,
    ));
    out.push(Plant::new(
        "length-constant",
        "A length compared with a constant equal to 64",
        "lengths_named.rs",
        "const PLANTED_HEX_LEN: usize = 64;\n\npub fn planted(key: &str) -> bool {\n    key.len() == PLANTED_HEX_LEN\n}\n"
            .to_string(),
        "key.len() == PLANTED_HEX_LEN",
        Expect::Lead,
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qs_data::known_types;

    fn row() -> &'static KnownType {
        known_types()
            .by_row_id("secp256k1/schnorr::Signature/from_str")
            .unwrap()
    }

    #[test]
    fn every_plant_has_one_planted_line_and_a_unique_name_and_file() {
        let all = plants(Some(row()));
        assert_eq!(all.len(), 26);
        for (index, plant) in all.iter().enumerate() {
            let hits = plant
                .content
                .lines()
                .filter(|l| l.contains(&plant.needle))
                .count();
            assert_eq!(hits, 1, "{}", plant.name);
            assert!(plant.line() >= 1, "{}", plant.name);
            assert!(plant.file.starts_with("qs-planted/"));
            assert!(all[..index]
                .iter()
                .all(|p| p.name != plant.name && p.file != plant.file));
        }
    }

    #[test]
    fn without_a_library_row_the_cases_that_need_a_parse_are_left_out() {
        let all = plants(None);
        assert_eq!(all.len(), 17);
        assert!(all.iter().all(|p| !p.name.starts_with("parse-")
            && !p.name.starts_with("field-")
            && !p.name.starts_with("list-")
            && !p.name.starts_with("column-other-name-")));
    }

    #[test]
    fn the_parse_case_names_the_library_call() {
        let all = plants(Some(row()));
        assert!(all[0]
            .content
            .contains("secp256k1::schnorr::Signature::from_str(text)"));
        assert_eq!(all[0].line(), 2);
    }

    #[test]
    fn no_plant_is_in_a_place_the_engine_treats_as_test_code() {
        for plant in plants(Some(row())) {
            assert!(!crate::is_test_path(&plant.file), "{}", plant.file);
        }
    }
}
