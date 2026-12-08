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

/// Who put a fact in the record.
///
/// The engine finds facts by fixed rules. An assistant states them, and
/// the engine then checks only that the text it cites is there
/// (`docs/assisted-assessment.md`). A reader must be able to tell the
/// two apart, so every fact carries this. Absent means the engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    #[default]
    Engine,
    Assistant,
}

impl Origin {
    pub fn is_engine(&self) -> bool {
        *self == Origin::Engine
    }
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
    #[serde(default, skip_serializing_if = "Origin::is_engine")]
    pub origin: Origin,
}

impl Evidence {
    /// A fact read from cited lines of the pinned revision.
    pub fn located() -> Self {
        Evidence {
            text: EvidenceClass::E1,
            meaning: EvidenceClass::E3,
            located: true,
            capable_or_observed: Some(CapableOrObserved::Capable),
            origin: Origin::Engine,
        }
    }

    /// A fact an assistant stated about cited lines. The engine checked
    /// that the text is there, which is why `text` is E1; what it means
    /// is the assistant's assertion, and it cannot raise it.
    pub fn stated() -> Self {
        Evidence {
            origin: Origin::Assistant,
            ..Evidence::located()
        }
    }

    /// A fact taken from a built-in table that nobody has verified.
    pub fn from_table() -> Self {
        Evidence {
            text: EvidenceClass::E3,
            meaning: EvidenceClass::E3,
            located: false,
            capable_or_observed: None,
            origin: Origin::Engine,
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
    fn the_engine_as_origin_is_not_written_and_an_assistant_is() {
        let found = serde_json::to_value(Evidence::located()).unwrap();
        assert!(found.get("origin").is_none());
        let stated = serde_json::to_value(Evidence::stated()).unwrap();
        assert_eq!(stated["origin"], "assistant");
        assert_eq!(
            (stated["text"].as_str(), stated["meaning"].as_str()),
            (Some("E1"), Some("E3"))
        );
        // A record written before origins existed reads as the engine's.
        let old: Evidence =
            serde_json::from_str(r#"{"text":"E1","meaning":"E3","located":true}"#).unwrap();
        assert_eq!(old.origin, Origin::Engine);
    }

    #[test]
    fn evidence_classes_order_weakest_first() {
        assert!(EvidenceClass::E0 < EvidenceClass::E3);
        assert!(EvidenceClass::E3 < EvidenceClass::E2);
        assert!(EvidenceClass::E2 < EvidenceClass::E1);
    }
}
