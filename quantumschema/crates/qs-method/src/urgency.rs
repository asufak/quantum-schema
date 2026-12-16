//! The two tests of stage 4.
//!
//! Risk test: X + Y against the time to the planning horizon Z.
//! Deadline test: Y against the time to each mandated deadline D. A use
//! is urgent if either says so. X and Y are a person's; the sums are
//! done here.

use crate::args::days;
use crate::state::Work;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Urgency {
    /// `None` when no test could be applied.
    pub urgent: Option<bool>,
    /// Each test, with its figures or why it was not applied.
    pub tests: Vec<String>,
}

/// Applies the tests to a use on a given day. `None` until a person has
/// given the use a priority.
pub fn urgency(work: &Work, use_id: &str, on: &str) -> Option<Urgency> {
    let state = &work.state;
    let priority = state.of("priority", Some(use_id)).next()?;
    let today = days(on)?;
    let this_year: u64 = on.get(0..4)?.parse().ok()?;
    let mut tests = Vec::new();
    let mut results = Vec::new();
    let years = (priority.number("x_years"), priority.number("y_years"));
    let horizon = state
        .of("planning_horizon", None)
        .next()
        .and_then(|entry| entry.number("year"));
    match (years, horizon) {
        ((Some(x), Some(y)), Some(z)) => {
            // Whole years to the start of Z: the shorter reading.
            let left = z.saturating_sub(this_year);
            let urgent = x.saturating_add(y) >= left;
            results.push(urgent);
            tests.push(format!(
                "Risk test: X {x} + Y {y} = {} years, {} the {left} years to {z}",
                x.saturating_add(y),
                if urgent { "not less than" } else { "less than" }
            ));
        }
        ((Some(_), Some(_)), None) => {
            tests.push("Risk test: not applied, no planning horizon is recorded".to_string());
        }
        _ => tests.push(format!(
            "Risk test: replaced by ordinal ranking on the reduced path, X {} and Y {}",
            priority.text("x_level"),
            priority.text("y_level")
        )),
    }
    for deadline in state
        .of("deadline", None)
        .filter(|entry| entry.is("applies", "yes"))
    {
        let (date, covers) = (deadline.text("date"), deadline.text("covers"));
        match (years.1, days(date)) {
            (Some(y), Some(day)) => {
                let left = (day - today).max(0);
                // 1,461 days are four years.
                let urgent = i128::from(y) * 1461 >= i128::from(left) * 4;
                results.push(urgent);
                tests.push(format!(
                    "Deadline test: Y {y} years, {} the {left} days to {date} (covers: {covers})",
                    if urgent { "not less than" } else { "less than" }
                ));
            }
            _ => tests.push(format!(
                "Deadline test: not applied against {date} (covers: {covers}), Y is not given in years"
            )),
        }
    }
    Some(Urgency {
        urgent: (!results.is_empty()).then(|| results.contains(&true)),
        tests,
    })
}
