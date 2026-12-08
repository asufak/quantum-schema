//! `decisions.toml`: everything PQ-Trace reserves for people.
//!
//! The engine writes this file once with the ids filled in and the values
//! blank. People fill it in. It is read here and never rewritten.

use serde::Deserialize;

pub const DECISIONS_FILE: &str = "decisions.toml";
pub const DECISIONS_FORMAT: &str = "0.1";

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Scope {
    pub boundary_notes: String,
    pub external_parties: Vec<String>,
    pub planning_year: String,
    pub deadline: String,
    pub read_all_threshold_files: Option<u64>,
    pub miss_rate_threshold: Option<f64>,
}

/// Stages 4 and 5 for one use.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct UseDecision {
    pub id: String,
    pub x: String,
    pub x_basis: String,
    pub y: String,
    pub y_basis: String,
    pub exposure: String,
    pub class: String,
    pub disposition: String,
    pub target: String,
    pub candidate_target: String,
    pub hybrid: String,
    pub hybrid_exit: String,
    pub fallback: String,
    pub awaited: String,
    pub watcher: String,
    pub preparatory_steps: Vec<String>,
    pub review_date: String,
    pub reason: String,
    pub approved_by: String,
}

/// A person's reading of the lines a finding lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Check {
    pub finding: String,
    pub reader: String,
    pub date: String,
    pub agrees: bool,
    pub note: String,
}

impl Check {
    /// A check counts only when a named person made it on a stated date.
    pub fn is_made(&self) -> bool {
        !self.reader.trim().is_empty() && !self.date.trim().is_empty()
    }
}

/// An assumption of a finding, confirmed against a named source.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AssumptionDecision {
    pub finding: String,
    pub text: String,
    pub confirmed: bool,
    pub source: String,
    pub by: String,
    pub date: String,
}

impl AssumptionDecision {
    /// Confirmed, with who confirmed it and where.
    pub fn is_confirmed(&self) -> bool {
        self.confirmed && !self.source.trim().is_empty() && !self.by.trim().is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Signoff {
    pub name: String,
    pub role: String,
    pub date: String,
}

impl Signoff {
    pub fn is_signed(&self) -> bool {
        !self.name.trim().is_empty() && !self.date.trim().is_empty()
    }

    /// The sign-off as a document shows it.
    pub fn line(&self) -> String {
        if !self.is_signed() {
            return "not yet signed".to_string();
        }
        let role = if self.role.trim().is_empty() {
            String::new()
        } else {
            format!(", {}", self.role.trim())
        };
        format!("{}{role}, {}", self.name.trim(), self.date.trim())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Signoffs {
    pub stage_1: Signoff,
    pub stage_2: Signoff,
    pub stage_3: Signoff,
    pub stage_4: Signoff,
    pub stage_5: Signoff,
    pub stage_6: Signoff,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decisions {
    pub format_version: String,
    /// The revision of the record these decisions were made about.
    pub record_revision: String,
    #[serde(default)]
    pub scope: Scope,
    #[serde(default, rename = "use")]
    pub uses: Vec<UseDecision>,
    #[serde(default, rename = "check")]
    pub checks: Vec<Check>,
    #[serde(default, rename = "assumption")]
    pub assumptions: Vec<AssumptionDecision>,
    #[serde(default)]
    pub signoff: Signoffs,
}

impl Decisions {
    /// Reads a decisions file. A key the format does not have is an error,
    /// so that a mistyped decision is not silently dropped.
    pub fn parse(text: &str) -> Result<Decisions, String> {
        let decisions: Decisions =
            toml::from_str(text).map_err(|e| format!("{DECISIONS_FILE}: {}", e.message()))?;
        if decisions.format_version != DECISIONS_FORMAT {
            return Err(format!(
                "{DECISIONS_FILE}: format_version is {:?}; this version reads {DECISIONS_FORMAT:?}",
                decisions.format_version
            ));
        }
        Ok(decisions)
    }

    pub fn for_use(&self, id: &str) -> Option<&UseDecision> {
        self.uses.iter().find(|u| u.id == id)
    }

    /// The check a person made of a finding, if one was made.
    pub fn check_of(&self, finding: &str) -> Option<&Check> {
        self.checks
            .iter()
            .find(|c| c.finding == finding && c.is_made())
    }

    pub fn is_confirmed(&self, finding: &str, assumption: &str) -> bool {
        self.assumptions
            .iter()
            .any(|a| a.finding == finding && a.text == assumption && a.is_confirmed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../spec/decisions.example.toml");

    #[test]
    fn the_example_file_is_read() {
        let d = Decisions::parse(EXAMPLE).unwrap();
        assert_eq!(
            d.record_revision,
            "dbf922f5c13b44e96b8509e111a96db37784b9e1"
        );
        assert_eq!(d.scope.read_all_threshold_files, Some(300));
        assert_eq!(d.scope.external_parties.len(), 5);
        let u = d.for_use("U-1").unwrap();
        assert_eq!((u.class.as_str(), u.disposition.as_str()), ("B", "await"));
        assert_eq!(u.preparatory_steps, ["R1", "R2"]);
        assert_eq!(d.signoff.stage_6.role, "reviewer");
        assert!(!d.signoff.stage_6.is_signed());
    }

    #[test]
    fn a_sign_off_needs_a_name_and_a_date() {
        let mut s = Signoff {
            name: "A. Owner".into(),
            role: "system owner".into(),
            date: String::new(),
        };
        assert_eq!(s.line(), "not yet signed");
        s.date = "2026-12-08".into();
        assert_eq!(s.line(), "A. Owner, system owner, 2026-12-08");
    }

    #[test]
    fn a_check_without_a_reader_is_not_a_check() {
        let d = Decisions::parse(EXAMPLE).unwrap();
        assert_eq!(d.checks.len(), 1);
        assert!(d.check_of("F-2").is_none());
    }

    #[test]
    fn an_assumption_needs_a_source_and_a_name_to_count() {
        let text = r#"
format_version = "0.1"
record_revision = "r"
[[assumption]]
finding = "F-1"
text = "a"
confirmed = true
[[assumption]]
finding = "F-1"
text = "b"
confirmed = true
source = "FIPS 204, table 2"
by = "A. Reader"
"#;
        let d = Decisions::parse(text).unwrap();
        assert!(!d.is_confirmed("F-1", "a"));
        assert!(d.is_confirmed("F-1", "b"));
        assert!(!d.is_confirmed("F-2", "b"));
    }

    #[test]
    fn a_mistyped_key_is_an_error() {
        let text = "format_version = \"0.1\"\nrecord_revision = \"r\"\n[[use]]\nid = \"U-1\"\nclas = \"A\"\n";
        let error = Decisions::parse(text).unwrap_err();
        assert!(error.contains("clas"), "{error}");
    }

    #[test]
    fn another_format_version_is_refused() {
        let error =
            Decisions::parse("format_version = \"9\"\nrecord_revision = \"r\"\n").unwrap_err();
        assert!(error.contains("format_version"), "{error}");
    }

    #[test]
    fn a_file_with_only_the_header_is_all_blank() {
        let d = Decisions::parse("format_version = \"0.1\"\nrecord_revision = \"r\"\n").unwrap();
        assert!(d.uses.is_empty() && d.checks.is_empty());
        assert_eq!(d.scope, Scope::default());
    }
}
