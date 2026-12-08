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
/// library the system uses; without one, the two cases that need a library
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
    }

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
        assert_eq!(all.len(), 12);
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
    fn without_a_library_row_the_two_parse_cases_are_left_out() {
        let all = plants(None);
        assert_eq!(all.len(), 10);
        assert!(all.iter().all(|p| !p.name.starts_with("parse-")));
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
