//! Types shared by several parts of the record.

use serde::{Deserialize, Serialize};

/// A place in a pinned file.
///
/// `text_sha256` covers exactly the cited lines, so that anyone can
/// recompute the citation (PQ-Trace 4.1, rule 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub file: String,
    pub line_start: u32,
    pub line_end: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_sha256: Option<String>,
}

impl Location {
    /// `file:line` or `file:start-end`, as the documents print it.
    pub fn display(&self) -> String {
        if self.line_start == self.line_end {
            format!("{}:{}", self.file, self.line_start)
        } else {
            format!("{}:{}-{}", self.file, self.line_start, self.line_end)
        }
    }
}

/// PQ-Trace evidence class (section 4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EvidenceClass {
    /// Unknown.
    E0,
    /// Asserted.
    E3,
    /// Documented and checked by a person.
    E2,
    /// Verified: reproducible from pinned inputs.
    E1,
}

/// Whether a fact shows that a system can use an algorithm, or that it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapableOrObserved {
    Capable,
    Observed,
}

/// The grade of a fact, with text and meaning graded apart.
///
/// `text` is the claim that the cited text is there. `meaning` is what it
/// is taken to mean. `located` says whether the meaning rests only on the
/// cited lines, so that a person can check it by reading them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub text: EvidenceClass,
    pub meaning: EvidenceClass,
    pub located: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capable_or_observed: Option<CapableOrObserved>,
}

impl Evidence {
    /// A fact read from cited lines of the pinned revision.
    pub fn located() -> Self {
        Evidence {
            text: EvidenceClass::E1,
            meaning: EvidenceClass::E3,
            located: true,
            capable_or_observed: Some(CapableOrObserved::Capable),
        }
    }

    /// A fact taken from a built-in table that nobody has verified.
    pub fn from_table() -> Self {
        Evidence {
            text: EvidenceClass::E3,
            meaning: EvidenceClass::E3,
            located: false,
            capable_or_observed: None,
        }
    }
}

/// Unit of a size or a limit. Always explicit (PQ-Trace stage 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Bytes,
    Characters,
    Bits,
    Items,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_display_single_and_range() {
        let mut l = Location {
            file: "a.rs".into(),
            line_start: 3,
            line_end: 3,
            text_sha256: None,
        };
        assert_eq!(l.display(), "a.rs:3");
        l.line_end = 5;
        assert_eq!(l.display(), "a.rs:3-5");
    }

    #[test]
    fn evidence_classes_order_weakest_first() {
        assert!(EvidenceClass::E0 < EvidenceClass::E3);
        assert!(EvidenceClass::E3 < EvidenceClass::E2);
        assert!(EvidenceClass::E2 < EvidenceClass::E1);
    }
}
