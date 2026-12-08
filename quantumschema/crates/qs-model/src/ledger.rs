//! The file ledger: every file inside the boundary and how it was examined.

use serde::{Deserialize, Serialize};

/// How a file was examined (PQ-Trace 4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Examined {
    ReadFull,
    ReadPart,
    Searched,
    Skipped,
    NotExamined,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerFile {
    pub path: String,
    pub sha256: String,
    pub examined: Examined,
    /// Why the file was skipped or not examined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerTotals {
    pub in_scope: u64,
    pub read_full: u64,
    pub read_part: u64,
    pub searched: u64,
    pub skipped: u64,
    pub not_examined: u64,
}

impl LedgerTotals {
    /// Counts the entries of a file list.
    pub fn count(files: &[LedgerFile]) -> Self {
        let mut t = LedgerTotals {
            in_scope: files.len() as u64,
            ..Default::default()
        };
        for f in files {
            match f.examined {
                Examined::ReadFull => t.read_full += 1,
                Examined::ReadPart => t.read_part += 1,
                Examined::Searched => t.searched += 1,
                Examined::Skipped => t.skipped += 1,
                Examined::NotExamined => t.not_examined += 1,
            }
        }
        t
    }

    /// True when the parts sum to the whole.
    pub fn adds_up(&self) -> bool {
        self.in_scope
            == self.read_full + self.read_part + self.searched + self.skipped + self.not_examined
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    pub files: Vec<LedgerFile>,
    pub totals: LedgerTotals,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(examined: Examined) -> LedgerFile {
        LedgerFile {
            path: "x".into(),
            sha256: "0".repeat(64),
            examined,
            reason: None,
        }
    }

    #[test]
    fn totals_count_each_kind() {
        let files = vec![
            file(Examined::ReadFull),
            file(Examined::ReadFull),
            file(Examined::Skipped),
        ];
        let t = LedgerTotals::count(&files);
        assert_eq!((t.in_scope, t.read_full, t.skipped), (3, 2, 1));
        assert!(t.adds_up());
    }

    #[test]
    fn totals_that_do_not_add_up_are_detected() {
        let t = LedgerTotals {
            in_scope: 5,
            read_full: 4,
            ..Default::default()
        };
        assert!(!t.adds_up());
    }
}
