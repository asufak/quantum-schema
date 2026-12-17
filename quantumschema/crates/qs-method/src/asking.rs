//! What to put to the person next.
//!
//! An assessment of a real system collects many questions. Put all at
//! once they are not answered, so the status gives a few at a time, in
//! the order of the stages they hold up. A question the person has been
//! asked and cannot answer yet waits behind the others.

use crate::gate::{opens, owes, uses_in_order, From};
use crate::method::{self, Scope};
use crate::state::{Entry, Work};
use serde_json::{json, Value};

/// How many questions go to the person in one message.
pub const AT_A_TIME: usize = 3;

/// Whether what the question asks for has been recorded.
fn answered(work: &Work, question: &Entry) -> bool {
    let state = &work.state;
    let about = question.text("about");
    // Either one settles what the assessment plans against.
    if matches!(about, "planning_horizon" | "reduced_path") {
        return state.has("planning_horizon", None) || state.has("reduced_path", None);
    }
    let of_a_use = method::kind(about).is_some_and(|kind| kind.scope == Scope::Use);
    match question.use_id.as_deref() {
        // Asked once for every use: each has to have its answer.
        None if of_a_use => {
            let mut uses = state
                .uses()
                .filter(|entry| state.is_traced(&entry.id))
                .peekable();
            uses.peek().is_some() && uses.all(|entry| state.has(about, Some(&entry.id)))
        }
        use_id => state.has(about, use_id),
    }
}

/// Questions recorded for a person and not yet answered by an entry of
/// the kind they ask about.
pub fn open_questions(work: &Work) -> Vec<&Entry> {
    work.state
        .of_kind("question")
        .filter(|question| !answered(work, question))
        .collect()
}

/// What stages owe from a person, in words, with the use they are for.
fn owed_by_a_person(work: &Work) -> Vec<(u8, Option<String>, String)> {
    let state = &work.state;
    let mut out = Vec::new();
    let mut take = |stage: u8, use_id: Option<&str>| {
        for owed in owes(work, stage, use_id, None) {
            if owed.from == From::Person {
                out.push((stage, use_id.map(str::to_string), owed.what));
            }
        }
    };
    take(1, None);
    for stage in [2u8, 4, 5, 7] {
        for entry in uses_in_order(work) {
            if state.is_traced(&entry.id) && opens(work, stage, Some(&entry.id), None).is_ok() {
                take(stage, Some(&entry.id));
            }
        }
    }
    // Stage 10 keeps a migrated system: it is asked for once there is a plan.
    if state.of_kind("plan_step").next().is_some() {
        take(10, None);
    }
    out
}

/// The next few things to ask, and how many come after them.
pub fn ask_the_user(work: &Work) -> Value {
    let open = open_questions(work);
    let put = |question: &Entry| question.is("asked", "yes");
    let asked_about = |use_id: Option<&str>, what: &str| {
        open.iter().any(|question| {
            let same_use = question.use_id.is_none() || question.use_id.as_deref() == use_id;
            let kinds = what.rsplit("(kind ").next().unwrap_or("");
            same_use
                && kinds
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .any(|word| word == question.text("about"))
        })
    };
    // (been put already, stage, order within it)
    let mut queue: Vec<(bool, u8, Value)> = open
        .iter()
        .map(|question| {
            let mut said = json!({
                "question_id": question.id,
                "about": question.text("about"),
                "question": question.text("question"),
                "found": question.text("found"),
            });
            if let Some(use_id) = &question.use_id {
                said["use"] = json!(use_id);
            }
            if !question.text("proposal").is_empty() {
                said["you_propose"] = json!(question.text("proposal"));
            }
            if put(question) {
                said["asked_before"] = json!(true);
            }
            (put(question), question.stage, said)
        })
        .collect();
    for (stage, use_id, what) in owed_by_a_person(work) {
        if asked_about(use_id.as_deref(), &what) {
            continue;
        }
        let mut said = json!({ "needed": what });
        if let Some(use_id) = use_id {
            said["use"] = json!(use_id);
        }
        queue.push((false, stage, said));
    }
    queue.sort_by_key(|(put, stage, _)| (*put, *stage));
    let after = queue.len().saturating_sub(AT_A_TIME);
    let mut said = json!({
        "ask_now": queue.into_iter().take(AT_A_TIME).map(|(_, _, said)| said).collect::<Vec<_>>(),
        "still_to_come": after,
    });
    if said["ask_now"]
        .as_array()
        .is_some_and(|now| !now.is_empty())
    {
        said["how"] = json!("Put only these to the user now, in plain words and with your proposal where you have one, and wait. Record what they say, then call method_status for the next. If they cannot answer a question, record it again with replaces and asked: yes; it then waits behind the others.");
    }
    said
}
