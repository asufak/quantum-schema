//! The status a finding is shown with, after what people decided.
//!
//! The record is not changed: it keeps what the engine found. A document
//! shows a finding as established only when a named person read the lines
//! it lists and agreed.

use crate::Decisions;
use qs_model::{Finding, Status, StatusCounts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// As the engine recorded it.
    Recorded(Status),
    /// Conditional in the record; every assumption has since been confirmed.
    ProvisionalAfterConfirmation,
    /// A person read the lines and agreed.
    Established,
    /// A person read the lines and disagreed.
    Withdrawn,
}

impl Shown {
    pub fn word(self) -> String {
        match self {
            Shown::Recorded(status) => crate::word(&status),
            Shown::ProvisionalAfterConfirmation => "provisional".to_string(),
            Shown::Established => "established".to_string(),
            Shown::Withdrawn => "withdrawn".to_string(),
        }
    }
}

/// The status to show for a finding.
///
/// A check moves a provisional finding only. A conditional finding becomes
/// provisional when each of its assumptions is confirmed with a source and
/// a name; until then a check of it changes nothing.
pub fn shown_status(finding: &Finding, decisions: &Decisions) -> Shown {
    let provisional = match finding.status {
        Status::Provisional => Some(Shown::Recorded(Status::Provisional)),
        Status::Conditional
            if !finding.assumptions.is_empty()
                && finding
                    .assumptions
                    .iter()
                    .all(|a| decisions.is_confirmed(&finding.id, a)) =>
        {
            Some(Shown::ProvisionalAfterConfirmation)
        }
        _ => None,
    };
    let Some(provisional) = provisional else {
        return Shown::Recorded(finding.status);
    };
    match decisions.check_of(&finding.id) {
        Some(check) if check.agrees => Shown::Established,
        Some(_) => Shown::Withdrawn,
        None => provisional,
    }
}

/// Counts by shown status, and the number withdrawn.
pub fn shown_counts(findings: &[Finding], decisions: &Decisions) -> (StatusCounts, u64) {
    let mut counts = StatusCounts::default();
    let mut withdrawn = 0;
    for finding in findings {
        match shown_status(finding, decisions) {
            Shown::Established => counts.established += 1,
            Shown::Withdrawn => withdrawn += 1,
            Shown::ProvisionalAfterConfirmation | Shown::Recorded(Status::Provisional) => {
                counts.provisional += 1
            }
            Shown::Recorded(Status::Conditional) => counts.conditional += 1,
            Shown::Recorded(Status::Unresolved) => counts.unresolved += 1,
            Shown::Recorded(Status::Contradictory) => counts.contradictory += 1,
            Shown::Recorded(Status::NoImpactFoundProvisional) => counts.no_impact_found += 1,
        }
    }
    (counts, withdrawn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssumptionDecision, Check};
    use qs_model::RemediatingParty;

    fn finding(status: Status, assumptions: &[&str]) -> Finding {
        Finding {
            id: "F-1".into(),
            use_id: None,
            site: "S-1".into(),
            constraints: vec!["C-1".into()],
            impact_class: "I1".into(),
            summary: None,
            sizes: Vec::new(),
            arithmetic: String::new(),
            status,
            lines_to_read: Vec::new(),
            assumptions: assumptions.iter().map(|a| a.to_string()).collect(),
            remediating_party: RemediatingParty::OwnSystem,
        }
    }

    fn check(agrees: bool) -> Check {
        Check {
            finding: "F-1".into(),
            reader: "A. Reader".into(),
            date: "2026-12-08".into(),
            agrees,
            note: String::new(),
        }
    }

    fn confirmed(text: &str) -> AssumptionDecision {
        AssumptionDecision {
            finding: "F-1".into(),
            text: text.into(),
            confirmed: true,
            source: "FIPS 204".into(),
            by: "A. Reader".into(),
            date: String::new(),
        }
    }

    #[test]
    fn with_no_decisions_the_recorded_status_is_shown() {
        let d = Decisions::default();
        for status in [
            Status::Provisional,
            Status::Conditional,
            Status::Contradictory,
        ] {
            assert_eq!(
                shown_status(&finding(status, &["a"]), &d),
                Shown::Recorded(status)
            );
        }
    }

    #[test]
    fn a_check_establishes_or_withdraws_a_provisional_finding() {
        let f = finding(Status::Provisional, &[]);
        let agree = Decisions {
            checks: vec![check(true)],
            ..Decisions::default()
        };
        assert_eq!(shown_status(&f, &agree), Shown::Established);
        let disagree = Decisions {
            checks: vec![check(false)],
            ..Decisions::default()
        };
        assert_eq!(shown_status(&f, &disagree), Shown::Withdrawn);
    }

    #[test]
    fn a_check_does_not_move_a_conditional_finding() {
        let f = finding(Status::Conditional, &["a", "b"]);
        let d = Decisions {
            checks: vec![check(true)],
            assumptions: vec![confirmed("a")],
            ..Decisions::default()
        };
        assert_eq!(shown_status(&f, &d), Shown::Recorded(Status::Conditional));
    }

    #[test]
    fn confirming_every_assumption_makes_it_provisional_and_then_checkable() {
        let f = finding(Status::Conditional, &["a", "b"]);
        let mut d = Decisions {
            assumptions: vec![confirmed("a"), confirmed("b")],
            ..Decisions::default()
        };
        assert_eq!(shown_status(&f, &d), Shown::ProvisionalAfterConfirmation);
        d.checks.push(check(true));
        assert_eq!(shown_status(&f, &d), Shown::Established);
    }

    #[test]
    fn a_check_never_moves_other_statuses() {
        let d = Decisions {
            checks: vec![check(true)],
            ..Decisions::default()
        };
        for status in [Status::Unresolved, Status::Contradictory] {
            assert_eq!(
                shown_status(&finding(status, &[]), &d),
                Shown::Recorded(status)
            );
        }
    }

    #[test]
    fn counts_follow_the_shown_status() {
        let d = Decisions {
            checks: vec![check(true)],
            ..Decisions::default()
        };
        let (counts, withdrawn) = shown_counts(&[finding(Status::Provisional, &[])], &d);
        assert_eq!(
            (counts.established, counts.provisional, withdrawn),
            (1, 0, 0)
        );
    }
}
