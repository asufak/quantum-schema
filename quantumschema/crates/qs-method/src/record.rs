//! Recording an entry.
//!
//! One tool adds every kind of entry. What it accepts comes from the
//! method table; what it refuses comes from three rules of the method:
//!
//! - a judgement is a person's (3.1): a decision is refused unless it
//!   names who made it, and the assistant is told to ask;
//! - a fact about the system cites lines the server served (4.1, rule
//!   6), and the server computes their hash;
//! - nothing is removed: a correction replaces an entry and leaves the
//!   old one in the state, marked.

use crate::args::{self, Answer};
use crate::method::{self, Cites, Kind, Scope, Type, Who};
use crate::state::{stage_of, Entry, Work};
use qs_model::Location;
use serde_json::{json, Map, Value};

/// Read on every entry, beside the kind's own fields.
const COMMON: &[&str] = &[
    "kind",
    "use",
    "cite",
    "decided_by",
    "reported_by",
    "replaces",
];
/// Most places one entry may cite.
const MOST_CITES: usize = 6;

/// The fields that tell one entry of a kind from another, for kinds of
/// which a use (or the system) has one entry per key. A second is
/// refused; a change is made with `replaces`.
pub(crate) fn key_of(kind: &str) -> Option<&'static [&'static str]> {
    Some(match kind {
        "system"
        | "threat_assumption"
        | "planning_horizon"
        | "reduced_path"
        | "reading_threshold"
        | "completeness_estimate"
        | "disorderly_transition"
        | "schedule"
        | "priority"
        | "disposition"
        | "working_assumption"
        | "no_flow_map"
        | "adoption_gate"
        | "downgrade_policy"
        | "stored_data" => &[],
        "programme_input" => &["input"],
        "asset_source" => &["source"],
        "side_path" => &["path"],
        "agility" => &["question"],
        "approval" => &["rollout_step"],
        "check" | "check_accepted" => &["rollout_step", "check"],
        "size_finding" => &["step", "constraint"],
        _ => return None,
    })
}

fn check_value(kind: &Kind, field: &method::Field, given: &Value) -> Result<Value, String> {
    let name = format!("{}.{}", kind.name, field.name);
    match field.is {
        Type::Number => match given.as_u64() {
            Some(n) => Ok(json!(n)),
            None => Err(format!("{name} must be a whole number; got {given}")),
        },
        Type::Text | Type::Entry(_) => match given.as_str() {
            Some(text) if !text.trim().is_empty() => Ok(json!(text.trim())),
            _ => Err(format!(
                "{name} must be text that says something; got {given}"
            )),
        },
        Type::Date => match given.as_str() {
            Some(text) if args::is_date(text.trim()) => Ok(json!(text.trim())),
            _ => Err(format!(
                "{name} must be a day written YYYY-MM-DD; got {given}"
            )),
        },
        Type::Choice(words) => match given.as_str() {
            Some(text) if words.contains(&text) => Ok(json!(text)),
            _ => Err(format!(
                "{name} must be one of: {}; got {given}",
                words.join(", ")
            )),
        },
    }
}

/// The places an entry cites: one citation or a list of them.
fn cites(work: &Work, given: Option<&Value>) -> Result<Vec<Location>, String> {
    let list: Vec<&Value> = match given {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(list)) => list.iter().collect(),
        Some(one) => vec![one],
    };
    if list.len() > MOST_CITES {
        return Err(format!(
            "cite has {} places; an entry cites at most {MOST_CITES}. Record separate entries for separate facts",
            list.len()
        ));
    }
    list.into_iter()
        .map(|one| cite(work, one, "cite"))
        .collect()
}

/// Checks one citation against what was served.
pub(crate) fn cite(work: &Work, citation: &Value, name: &str) -> Result<Location, String> {
    let Some(fields) = citation.as_object() else {
        return Err(format!(
            "{name} must be a citation: an object with file, line_start and quote"
        ));
    };
    args::check_names(
        name,
        &["file", "line_start", "line_end", "quote"],
        &["file", "line_start", "quote"],
        fields,
    )?;
    let file = args::text(fields, "file")?.unwrap_or_default();
    let line = |field: &str| -> Result<Option<u32>, String> {
        match args::number(fields, field)? {
            Some(n) if (1..=u64::from(u32::MAX)).contains(&n) => Ok(Some(n as u32)),
            Some(n) => Err(format!(
                "{field} must be a line number, counted from 1; got {n}"
            )),
            None => Ok(None),
        }
    };
    let start = line("line_start")?.unwrap_or(1);
    let end = line("line_end")?.unwrap_or(start);
    let quote = args::text(fields, "quote")?.unwrap_or_default();
    work.reading
        .cite(&work.builder, file, start, end, quote, name)
}

fn known_use(work: &Work, id: &str) -> Result<String, String> {
    if work.state.a_use(id).is_some() {
        return Ok(id.to_string());
    }
    let known: Vec<&str> = work.state.uses().map(|entry| entry.id.as_str()).collect();
    Err(if known.is_empty() {
        format!("no use is called {id}; none has been recorded yet. A use is recorded in stage 2 with kind use")
    } else {
        format!("no use is called {id}; the uses are: {}", known.join(", "))
    })
}

/// The class the method's table gives a role, where it gives one.
fn class_fits(role: &str, class: &str) -> Result<(), String> {
    let allowed: &[&str] = match role {
        "key_establishment" | "public_key_encryption" => &["A"],
        "signature" => &["B", "C"],
        "symmetric_encryption" | "hashing" => &["D"],
        _ => return Ok(()),
    };
    if allowed.contains(&class) {
        return Ok(());
    }
    Err(format!(
        "class {class} does not fit the role {role}: the method's table (stage 4) sets the class by the kind of use, here {}. X sets the order inside a class, not the class",
        allowed.join(" or ")
    ))
}

/// The fields a disposition needs (method, stage 5, exit criteria).
fn disposition_needs(fields: &Map<String, Value>) -> Vec<&'static str> {
    let word = |name: &str| fields.get(name).and_then(Value::as_str).unwrap_or("");
    let mut needs: Vec<&str> = match word("disposition") {
        "migrate" => vec![
            "target",
            "standard",
            "hybrid",
            "hybrid_reason",
            "assurance_route",
            "peer_support",
            "fallback",
        ],
        "retire" => vec!["date"],
        "accept" => vec!["reason", "review_date"],
        "await" => vec![
            "awaited_from",
            "awaited",
            "watcher",
            "review_date",
            "preparatory_steps",
        ],
        _ => vec!["replaced_by", "provider"],
    };
    if word("hybrid") == "yes" {
        needs.extend(["combination", "both_required", "exit_policy"]);
    }
    needs
}

/// The rules a kind has beyond the types of its fields.
fn rules(
    work: &Work,
    kind: &Kind,
    fields: &Map<String, Value>,
    use_id: Option<&str>,
    cited: bool,
    reported: bool,
) -> Result<(), String> {
    let has = |name: &str| fields.contains_key(name);
    let word = |name: &str| fields.get(name).and_then(Value::as_str).unwrap_or("");
    let name = kind.name;
    match name {
        "component" if word("boundary") == "outside" && !has("reason") => {
            Err("component: an exclusion needs a reason (stage 1, exit criteria)".to_string())
        }
        "external_party" => match (has("name"), has("exchanges"), has("none_because")) {
            (true, true, false) | (false, false, true) => Ok(()),
            _ => Err("external_party needs name and exchanges, or none_because alone".to_string()),
        },
        "programme_input" => match (has("value"), word("missing") == "yes") {
            (true, false) if cited || reported => Ok(()),
            (true, false) => Err("programme_input: a value comes from the programme, not from the assistant. Name who gave it in reported_by, cite the file that states it, or record it as missing: yes".to_string()),
            (false, true) => Ok(()),
            _ => Err("programme_input needs value, or missing: yes".to_string()),
        },
        "deadline" => {
            if word("applies") == "yes" {
                for needed in ["covers", "date", "source"] {
                    if !has(needed) {
                        return Err(format!("deadline: a deadline that applies needs {needed}"));
                    }
                }
            }
            if cited || reported {
                Ok(())
            } else {
                Err("deadline: whether a mandated deadline applies is for the organisation to say. Name who said so in reported_by, or cite the file that states it; if nobody has said, record a question about deadline".to_string())
            }
        }
        "use" => {
            class_fits(word("role"), word("provisional_class"))?;
            if cited || reported {
                Ok(())
            } else {
                Err("use: cite the lines that show the operation, or name in reported_by the person who told you of it".to_string())
            }
        }
        "constraint" => {
            let stated = has("operator") && has("value") && has("unit");
            if has("none_found") {
                let other = ["operator", "value", "unit", "condition", "default_row"];
                return match other.iter().find(|name| has(name)) {
                    Some(name) => Err(format!("constraint: none_found says there is no limit; leave {name} out")),
                    None => Ok(()),
                };
            }
            match (has("default_row"), stated) {
                (true, false) if has("operator") || has("value") || has("unit") => Err("constraint: with default_row, leave operator, value and unit out; the row gives them".to_string()),
                (true, false) => {
                    let row = word("default_row");
                    if qs_data::default_limits().get(row).is_some() {
                        Ok(())
                    } else {
                        Err(format!("constraint: no default limit has the id {row}; the sizes tool lists them"))
                    }
                }
                (false, true) if cited => Ok(()),
                (false, true) => Err("constraint: a limit the system states needs cite, the lines that state it. For a limit the system does not state, name a default_row".to_string()),
                _ => Err("constraint needs operator, value, unit and cite; or default_row; or none_found".to_string()),
            }
        }
        "priority" => {
            let class = work.state.a_use(use_id.unwrap_or("")).map_or("", |entry| entry.text("role"));
            class_fits(class, word("class"))?;
            match (has("x_years") && has("y_years"), has("x_level") && has("y_level")) {
                (true, false) | (false, true) => Ok(()),
                _ => Err("priority needs x_years and y_years, or on the reduced path x_level and y_level".to_string()),
            }
        }
        "disposition" => {
            let missing: Vec<&str> = disposition_needs(fields)
                .into_iter()
                .filter(|needed| !has(needed))
                .collect();
            if !missing.is_empty() {
                return Err(format!(
                    "disposition {} also needs: {} (method, stage 5)",
                    word("disposition"),
                    missing.join(", ")
                ));
            }
            let class = work.state.class_of(use_id.unwrap_or(""));
            if matches!(word("disposition"), "accept" | "await")
                && matches!(class, "A" | "B")
                && !has("owner_approval")
            {
                return Err(format!(
                    "disposition {} for a class {class} use needs owner_approval: the system owner approves each one individually",
                    word("disposition")
                ));
            }
            Ok(())
        }
        "working_assumption" => {
            let table = qs_data::pq_sizes();
            if table.find(word("target")).is_some() {
                Ok(())
            } else {
                Err(format!(
                    "working_assumption: {} is not a target the server has sizes for; it has: {}",
                    word("target"),
                    table.names().join(", ")
                ))
            }
        }
        "impact" => match word("result") {
            "deferred" => match fields.get("deferred_to").and_then(Value::as_u64) {
                Some(7..=10) => Ok(()),
                _ => Err("impact: a deferred class needs deferred_to, the stage from 7 to 10 that will check it".to_string()),
            },
            "finding" if !has("party") => Err("impact: a finding needs party, who can fix it".to_string()),
            _ => Ok(()),
        },
        "challenge" => {
            let (finding, corrected) = (word("finding"), word("corrected_by"));
            if word("outcome") != "changed" {
                return if has("corrected_by") {
                    Err("challenge: corrected_by goes with the outcome changed".to_string())
                } else {
                    Ok(())
                };
            }
            if !has("corrected_by") {
                return Err(format!(
                    "challenge: {finding} changed, so it no longer says what holds. Record the corrected finding first (for a size, a step or limit with the right value and a size_finding on it), then this challenge with corrected_by naming it. If nothing holds in its place, the outcome is withdrawn"
                ));
            }
            let overtaken = work
                .state
                .entry(corrected)
                .is_some_and(|entry| crate::gate::overtaken_by(work, entry).is_some());
            if corrected == finding || overtaken {
                return Err(format!(
                    "challenge: corrected_by must name a finding that holds in place of {finding}; {corrected} does not"
                ));
            }
            Ok(())
        }
        "deployment" if word("outcome") == "rolled_back" && !has("reason") => {
            Err("deployment: a step rolled back needs the reason".to_string())
        }
        "plan_step" => {
            for id in word("covers").split_whitespace() {
                let found = work.state.entry(id).filter(|entry| {
                    entry.live()
                        && entry.use_id.as_deref() == use_id
                        && matches!(entry.kind.as_str(), "size_finding" | "impact")
                });
                if found.is_none() {
                    return Err(format!("plan_step: covers names {id}, which is not a finding of this use"));
                }
            }
            Ok(())
        }
        "question" => match method::kind(word("about")) {
            Some(asked) if matches!(asked.who, Who::Decision | Who::World) => Ok(()),
            Some(asked) => Err(format!("question: {} is analysis, which is yours to do; a question is for what only a person can decide or report", asked.name)),
            None => Err(format!("question: about must name a kind of entry; {} is not one", word("about"))),
        },
        _ => Ok(()),
    }
    .and_then(|()| {
        // What happened in the world is recorded as someone reports it.
        let exempt = matches!(name, "programme_input" | "deadline");
        if kind.who == Who::World && !exempt && !cited && !reported {
            return Err(format!(
                "{name} records something that happened or holds outside the files. Name in reported_by the person who told you, or cite the file that shows it"
            ));
        }
        Ok(())
    })
}

/// Entries of other kinds that rest on this one. A challenge names its
/// finding and does not rest on it: it stays as the record of why the
/// finding was withdrawn or replaced.
fn referring(work: &Work, id: &str) -> Vec<String> {
    work.state
        .live()
        .filter(|entry| entry.kind != "challenge")
        .filter(|entry| {
            let Some(kind) = method::kind(&entry.kind) else {
                return false;
            };
            kind.fields.iter().any(|field| match field.is {
                Type::Entry(_) => entry.text(field.name) == id,
                _ => {
                    field.name == "covers"
                        && entry.text("covers").split_whitespace().any(|c| c == id)
                }
            })
        })
        .map(|entry| entry.id.clone())
        .collect()
}

/// What an entry in this stage opens again: the statement that a later
/// analysis was finished, and the signatures under it.
fn reopen(work: &mut Work, stage: u8, use_id: Option<&str>) -> Vec<String> {
    let stages: &[u8] = match stage {
        2 => &[2, 3, 6, 7],
        3 => &[3, 6, 7],
        5 => &[5, 6, 7],
        6 => &[6, 7],
        4 => &[4],
        7 => &[7],
        8 => &[8],
        9 => &[9],
        10 => &[10],
        _ => &[1],
    };
    let mut said = Vec::new();
    if let Some(use_id) = use_id {
        work.state.declared.retain(|declared| {
            let hit = declared.use_id == use_id && stages.contains(&declared.stage);
            if hit {
                said.push(format!(
                    "stage {} is open again for {use_id}: complete_stage when it is finished",
                    declared.stage
                ));
            }
            !hit
        });
    }
    for signed in &mut work.state.signed {
        // An entry for a use leaves the system's own signatures alone,
        // except in the inventory, which the use is part of.
        let same = signed.use_id.as_deref() == use_id
            || (signed.use_id.is_none() && stage == 2 && signed.stage == 2);
        if same && stages.contains(&signed.stage) && !signed.lapsed {
            signed.lapsed = true;
            said.push(format!(
                "the sign-off of stage {} by {} has lapsed: it was given before this entry",
                signed.stage, signed.name
            ));
        }
    }
    said
}

pub(crate) fn person(arguments: &Map<String, Value>, name: &str) -> Result<Option<String>, String> {
    match args::text(arguments, name)? {
        Some(given) if given.len() < 2 || given.eq_ignore_ascii_case("user") || given.eq_ignore_ascii_case("the user") => Err(format!(
            "{name} must name the person, as they gave their name; got {given}. Ask who they are"
        )),
        Some(given) if ["assistant", "claude", "ai", "model", "agent"].iter().any(|word| given.to_lowercase().split_whitespace().any(|part| part == *word)) => Err(format!(
            "{name} must be a person; an AI agent is not a role and does not decide or report (method, section 3)"
        )),
        given => Ok(given.map(str::to_string)),
    }
}

fn slug(given: &str) -> Result<String, String> {
    let ok = (2..=48).contains(&given.len())
        && given
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && given.starts_with(|c: char| c.is_ascii_lowercase());
    if ok {
        Ok(given.to_string())
    } else {
        Err(format!(
            "use.id must be 2 to 48 lower-case letters, digits and hyphens, starting with a letter; got {given}"
        ))
    }
}

/// Adds one entry. Refused with the reason, and then nothing changes.
pub fn record(work: &mut Work, arguments: &Map<String, Value>) -> Answer {
    let Some(name) = args::text(arguments, "kind")? else {
        return Err(
            "record needs kind; stage_guide lists the kinds of entry of each stage".to_string(),
        );
    };
    let Some(kind) = method::kind(name) else {
        return Err(format!(
            "no kind of entry is called {name}; stage_guide lists the kinds of each stage"
        ));
    };
    for given in arguments.keys() {
        if !COMMON.contains(&given.as_str()) && kind.field(given).is_none() {
            let names: Vec<&str> = kind.fields.iter().map(|field| field.name).collect();
            return Err(format!(
                "{name} has no field {given}; its fields are: {}",
                names.join(", ")
            ));
        }
    }
    let mut fields = Map::new();
    for field in kind.fields {
        match arguments.get(field.name) {
            None | Some(Value::Null) if field.required => {
                return Err(format!("{name} needs {}: {}", field.name, field.what));
            }
            None | Some(Value::Null) => {}
            Some(given) => {
                fields.insert(field.name.to_string(), check_value(kind, field, given)?);
            }
        }
    }
    let decided_by = person(arguments, "decided_by")?;
    let reported_by = person(arguments, "reported_by")?;
    let named = args::text(arguments, "use")?;
    let use_id = match (kind.scope, named) {
        (Scope::Use, None) => {
            return Err(format!("{name} belongs to a use; name it in use"));
        }
        (Scope::Use, Some(id)) => Some(known_use(work, id)?),
        (Scope::NewUse, Some(_)) => {
            return Err("a new use is named with id, not with use".to_string());
        }
        (Scope::NewUse, None) => None,
        (Scope::System, Some(id)) if matches!(name, "question" | "incidental") => {
            Some(known_use(work, id)?)
        }
        (Scope::System, Some(_)) => {
            return Err(format!(
                "{name} belongs to the system, not to a use; leave use out"
            ));
        }
        (Scope::System, None) => None,
    };
    match kind.who {
        Who::Decision if decided_by.is_none() => {
            return Err(format!(
                "{name} is a person's decision and an assistant may not make it (method 3.1). If the user has decided, record it again with decided_by naming them. If not, record a question (kind: question, about: {name}) with what you have found, put it to the user, and go on with work that does not depend on the answer"
            ));
        }
        Who::Decision => {}
        _ if decided_by.is_some() => {
            return Err(format!(
                "{name} is not a decision; leave decided_by out. If a person told you this, name them in reported_by"
            ));
        }
        Who::Assumption if reported_by.is_some() => {
            return Err(format!(
                "{name} is your own working assumption; nobody reports it. A person's choice of target is a disposition"
            ));
        }
        _ => {}
    }
    let cites = cites(work, arguments.get("cite"))?;
    if kind.cites == Cites::Must && cites.is_empty() {
        return Err(format!(
            "{name} needs cite: the lines of the system it rests on, as read_file or search_text served them, with a quotation from them"
        ));
    }
    for field in kind.fields {
        let Type::Entry(kinds) = field.is else {
            continue;
        };
        let Some(id) = fields.get(field.name).and_then(Value::as_str) else {
            continue;
        };
        let fits = work.state.entry(id).filter(|entry| {
            entry.live() && kinds.contains(&entry.kind.as_str()) && entry.use_id == use_id
        });
        if fits.is_none() {
            return Err(format!(
                "{name}.{} must be the identifier of a {} of the same use that still stands; {id} is not. list_entries gives them",
                field.name,
                kinds.join(" or ")
            ));
        }
    }
    rules(
        work,
        kind,
        &fields,
        use_id.as_deref(),
        !cites.is_empty(),
        reported_by.is_some(),
    )?;
    crate::gate::may_record(work, kind, use_id.as_deref(), &fields)?;
    let computed = match (name, use_id.as_deref()) {
        ("size_finding", Some(id)) => Some(crate::sizes::finding(work, id, &fields)?),
        _ => None,
    };

    // A challenge that a finding did not survive takes it away.
    let disproved = (name == "challenge"
        && fields.get("outcome").and_then(Value::as_str) == Some("withdrawn"))
    .then(|| fields.get("finding").and_then(Value::as_str))
    .flatten()
    .map(str::to_string);
    if let Some(finding) = &disproved {
        let held = referring(work, finding);
        if !held.is_empty() {
            return Err(format!(
                "challenge: {finding} does not hold, and {} rest on it. Withdraw them first",
                held.join(", ")
            ));
        }
    }

    // A correction names what it replaces.
    let replaces = args::text(arguments, "replaces")?;
    if let Some(old) = replaces {
        let Some(entry) = work.state.entry(old).filter(|entry| entry.live()) else {
            return Err(format!("replaces: {old} is not an entry that still stands"));
        };
        if entry.kind != name || (kind.scope != Scope::NewUse && entry.use_id != use_id) {
            return Err(format!(
                "replaces: {old} is a {} of {}; an entry replaces one of its own kind and use",
                entry.kind,
                entry.use_id.as_deref().unwrap_or("the system")
            ));
        }
        if entry.decided_by.is_some() && decided_by.is_none() {
            return Err(format!(
                "replaces: {old} was a person's decision; only a decision replaces it"
            ));
        }
        let held: Vec<String> = if name == "use" {
            Vec::new()
        } else {
            referring(work, old)
        };
        if !held.is_empty() {
            return Err(format!(
                "replaces: {old} is what {} rest on. Withdraw them first, replace it, then record them again",
                held.join(", ")
            ));
        }
    }
    if let Some(key) = key_of(name) {
        let same = work.state.of(name, use_id.as_deref()).find(|entry| {
            Some(entry.id.as_str()) != replaces
                && key
                    .iter()
                    .all(|field| entry.fields.get(*field) == fields.get(*field))
        });
        if let Some(same) = same {
            return Err(format!(
                "{name} is already recorded as {}. To change it, record it again with replaces: {}",
                same.id, same.id
            ));
        }
    }

    work.state.counter += 1;
    let serial = work.state.counter;
    let id = if name != "use" {
        format!("e{serial}")
    } else if let Some(old) = replaces {
        // The new entry takes the name, so that what was recorded for
        // the use stays with it.
        old.to_string()
    } else {
        let id = match fields.get("id").and_then(Value::as_str) {
            Some(given) => slug(given)?,
            None => format!("use-{serial}"),
        };
        if work.state.entry(&id).is_some() {
            work.state.counter -= 1;
            return Err(format!("a use is already called {id}; give another id"));
        }
        id
    };
    fields.remove("id");
    if let Some(old) = replaces {
        let renamed = format!("{old}~{serial}");
        for entry in &mut work.state.entries {
            if entry.id == old {
                entry.gone = Some(format!("replaced by {id}"));
                if name == "use" {
                    entry.id = renamed.clone();
                }
            }
        }
    }
    if let Some(finding) = &disproved {
        for entry in &mut work.state.entries {
            if entry.id == *finding {
                entry.gone = Some(format!("withdrawn: it did not survive challenge {id}"));
            }
        }
    }
    let stage = stage_of(name, fields.get("about").and_then(Value::as_str));
    let entry = Entry {
        id: id.clone(),
        kind: name.to_string(),
        stage,
        use_id: use_id.clone(),
        fields,
        cites,
        decided_by,
        reported_by,
        computed: computed.clone(),
        gone: None,
    };
    let evidence = entry.evidence();
    work.state.entries.push(entry);
    let reopened = if name == "question" {
        Vec::new()
    } else {
        let scope = if name == "use" {
            Some(id.as_str())
        } else {
            use_id.as_deref()
        };
        reopen(work, kind.stage, scope)
    };
    Ok(json!({
        "recorded": id,
        "kind": name,
        "stage": stage,
        "use": if name == "use" { Some(id.clone()) } else { use_id },
        "evidence": evidence,
        "computed": computed,
        "withdrew": disproved,
        "reopened": reopened,
    }))
}

/// Marks an entry as withdrawn. It stays in the state.
pub fn withdraw(work: &mut Work, arguments: &Map<String, Value>) -> Answer {
    args::check_names(
        "withdraw_entry",
        &["id", "reason", "decided_by"],
        &["id", "reason"],
        arguments,
    )?;
    let id = args::text(arguments, "id")?.unwrap_or_default();
    let reason = args::text(arguments, "reason")?.unwrap_or_default();
    let by = person(arguments, "decided_by")?;
    let Some(entry) = work.state.entry(id).filter(|entry| entry.live()) else {
        return Err(format!(
            "{id} is not an entry that still stands; list_entries gives them"
        ));
    };
    if entry.decided_by.is_some() && by.is_none() {
        return Err(format!(
            "{id} is a person's decision; it is withdrawn only by a person. Name them in decided_by"
        ));
    }
    let mut held = referring(work, id);
    if entry.kind == "use" {
        held.extend(
            work.state
                .live()
                .filter(|other| other.use_id.as_deref() == Some(id))
                .map(|other| other.id.clone()),
        );
    }
    if !held.is_empty() {
        return Err(format!(
            "{id} is what {} rest on; withdraw them first",
            held.join(", ")
        ));
    }
    let (stage, kind, use_id) = (entry.stage, entry.kind.clone(), entry.use_id.clone());
    let said = match &by {
        Some(name) => format!("withdrawn by {name}: {reason}"),
        None => format!("withdrawn: {reason}"),
    };
    for entry in &mut work.state.entries {
        if entry.id == id {
            entry.gone = Some(said.clone());
        }
    }
    let reopened = if kind == "question" {
        Vec::new()
    } else {
        reopen(work, stage, use_id.as_deref())
    };
    Ok(json!({ "withdrawn": id, "kind": kind, "reopened": reopened }))
}
