//! The risk test and the deadline test of stage 4.

mod common;
use common::*;
use qs_method::{urgency, Work};
use serde_json::json;

fn prioritised(name: &str, x: u64, y: u64) -> (TestDir, Work, String) {
    let dir = system(name);
    let mut work = open(&dir);
    read_all(&mut work);
    let id = signing_use(&mut work);
    assert_eq!(urgency(&work, &id, "2026-12-16"), None);
    add(
        &mut work,
        json!({ "kind": "priority", "use": id, "x_years": x, "y_years": y, "x_basis": "b", "y_basis": "b", "exposure": "public", "class": "C", "decided_by": OWNER }),
    );
    (dir, work, id)
}

#[test]
fn x_and_y_are_held_against_the_horizon() {
    let (_dir, mut work, id) = prioritised("horizon", 4, 5);
    assert_eq!(
        urgency(&work, &id, "2026-12-16").unwrap().urgent,
        None,
        "no horizon, no test"
    );
    add(
        &mut work,
        json!({ "kind": "planning_horizon", "year": 2035, "probability": "as the source gives it", "source": "a report", "decided_by": OWNER }),
    );
    let on = urgency(&work, &id, "2026-12-16").unwrap();
    assert_eq!(on.urgent, Some(true));
    assert_eq!(
        on.tests,
        ["Risk test: X 4 + Y 5 = 9 years, not less than the 9 years to 2035"]
    );
    assert_eq!(
        urgency(&work, &id, "2025-01-01").unwrap().urgent,
        Some(false)
    );
}

#[test]
fn a_deadline_makes_a_use_urgent_whatever_x_is() {
    let (_dir, mut work, id) = prioritised("deadline", 0, 2);
    add(
        &mut work,
        json!({ "kind": "planning_horizon", "year": 2040, "probability": "as the source gives it", "source": "a report", "decided_by": OWNER }),
    );
    add(
        &mut work,
        json!({ "kind": "deadline", "applies": "yes", "covers": "all signatures", "date": "2028-06-30", "source": "a mandate", "reported_by": OWNER }),
    );
    let on = urgency(&work, &id, "2026-12-16").unwrap();
    assert_eq!(on.urgent, Some(true));
    assert!(
        on.tests[0].contains("less than the 14 years"),
        "{:?}",
        on.tests
    );
    assert_eq!(on.tests[1], "Deadline test: Y 2 years, not less than the 562 days to 2028-06-30 (covers: all signatures)");
    assert_eq!(
        urgency(&work, &id, "2026-01-01").unwrap().urgent,
        Some(false)
    );
}
