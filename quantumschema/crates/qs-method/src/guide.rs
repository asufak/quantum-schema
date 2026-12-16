//! One stage of the method in full, from the table.

use crate::args::{self, Answer};
use crate::gate::RULES;
use crate::method::{self, Cites, Kind, Scope, Type, Who, METHOD, QUESTION, STAGES};
use serde_json::{json, Map, Value};

fn kind_row(kind: &Kind) -> Value {
    let fields: Vec<Value> = kind
        .fields
        .iter()
        .map(|field| {
            let mut row = json!({
                "name": field.name,
                "required": field.required,
                "what": field.what,
            });
            match field.is {
                Type::Text => row["is"] = json!("text"),
                Type::Number => row["is"] = json!("whole number"),
                Type::Date => row["is"] = json!("day, YYYY-MM-DD"),
                Type::Choice(words) => row["one_of"] = json!(words),
                Type::Entry(kinds) => {
                    row["is"] = json!(format!("the id of a {} of this use", kinds.join(" or ")));
                }
            }
            row
        })
        .collect();
    json!({
        "kind": kind.name,
        "what": kind.what,
        "belongs_to": match kind.scope {
            Scope::System => "the system: leave `use` out",
            Scope::Use => "one use: name it in `use`",
            Scope::NewUse => "creates a use: name it with the field `id`",
        },
        "whose": match kind.who {
            Who::Analysis => "yours to record",
            Who::Decision => "a person's decision: give decided_by, or record a question",
            Who::Assumption => "your working assumption, never a decision",
            Who::World => "happened or holds outside the files: give reported_by, or cite the file that shows it",
        },
        "cite": match kind.cites {
            Cites::Must => "required",
            Cites::May => "where the files show it",
        },
        "fields": fields,
    })
}

/// The guide to one stage, or the list of stages.
pub fn stage_guide(arguments: &Map<String, Value>) -> Answer {
    args::check_names("stage_guide", &["stage"], &[], arguments)?;
    let Some(number) = args::number(arguments, "stage")? else {
        let stages: Vec<Value> = STAGES
            .iter()
            .map(|s| json!({ "stage": s.number, "name": s.name, "purpose": s.purpose, "artefact": s.artefact }))
            .collect();
        return Ok(json!({ "method": METHOD, "stages": stages, "rules": RULES }));
    };
    let Some(stage) = u8::try_from(number).ok().and_then(method::stage) else {
        return Err(format!(
            "there is no stage {number}; the stages are 1 to 10"
        ));
    };
    let kinds: Vec<Value> = method::kinds_of(stage.number).map(kind_row).collect();
    let signs: Vec<&str> = stage.signs.iter().map(|role| role.title()).collect();
    let mut guide = json!({
        "method": METHOD,
        "stage": stage.number,
        "name": stage.name,
        "purpose": stage.purpose,
        "activities": stage.activities,
        "artefact": stage.artefact,
        "records": kinds,
        "instead_of_a_decision": kind_row(&QUESTION),
        "exit_criteria": { "for_each_use": stage.exit_use, "for_the_system": stage.exit_system },
        "signed_by": signs,
    });
    if stage.number == 6 {
        let classes: Map<String, Value> = method::IMPACT_CLASSES
            .iter()
            .zip(method::IMPACT_QUESTIONS)
            .map(|(class, question)| (class.to_string(), json!(question)))
            .collect();
        guide["impact_classes"] = Value::Object(classes);
    }
    Ok(guide)
}
