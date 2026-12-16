//! Sign-off.
//!
//! A named person signs a stage (method, section 3). This is reached
//! from the command a person runs and from no tool: an assistant cannot
//! sign, and a signature says that a person has read what is signed.

use crate::gate::{opens, owes, state_of, State};
use crate::method::{self, Role, Scope};
use crate::record::person;
use crate::state::{SignOff, Work};
use serde_json::{json, Map};

/// What is signed: a stage, for the system or one use, and in stages 8
/// and 9 for one rollout step.
pub struct Signing<'a> {
    pub stage: u8,
    pub use_id: Option<&'a str>,
    pub rollout_step: Option<&'a str>,
    pub role: &'a str,
    pub name: &'a str,
    /// The day of signing, `YYYY-MM-DD`.
    pub on: &'a str,
}

/// Records a sign-off. Refused unless the stage is complete, the role
/// is one that signs it, and a Reviewer is not reviewing their own work.
pub fn sign(work: &mut Work, signing: &Signing) -> Result<String, String> {
    let Some(row) = method::stage(signing.stage) else {
        return Err(format!(
            "there is no stage {}; the stages are 1 to 10",
            signing.stage
        ));
    };
    let Some(role) = Role::ALL.iter().find(|role| role.word() == signing.role) else {
        let words: Vec<&str> = Role::ALL.iter().map(|role| role.word()).collect();
        return Err(format!(
            "the roles are: {}; got {}",
            words.join(", "),
            signing.role
        ));
    };
    if !row.signs.contains(role) {
        let signers: Vec<&str> = row.signs.iter().map(|role| role.title()).collect();
        return Err(format!(
            "stage {} ({}) is signed by: {}. The {} does not sign it (method, section 3)",
            row.number,
            row.name,
            signers.join(" and "),
            role.title()
        ));
    }
    let mut given = Map::new();
    given.insert("name".to_string(), json!(signing.name));
    let Some(name) = person(&given, "name")? else {
        return Err("a sign-off names the person signing".to_string());
    };
    if let Some(id) = signing.use_id {
        if work.state.a_use(id).is_none() {
            let known: Vec<&str> = work.state.uses().map(|entry| entry.id.as_str()).collect();
            return Err(format!(
                "no use is called {id}; the uses are: {}",
                known.join(", ")
            ));
        }
    }
    let per_use = method::kinds_of(signing.stage).any(|kind| kind.scope == Scope::Use);
    match (signing.use_id, signing.stage) {
        (Some(_), 1 | 10) => {
            return Err(format!(
                "stage {} belongs to the system; it is signed without a use",
                signing.stage
            ))
        }
        (None, stage) if per_use && !matches!(stage, 2 | 7) => {
            return Err(format!("stage {stage} is signed use by use; name the use"));
        }
        _ => {}
    }
    match (signing.stage, signing.rollout_step) {
        (8 | 9, Some(step)) if method::ROLLOUT_STEPS.contains(&step) => {}
        (8 | 9, _) => {
            return Err(format!(
                "stage {} is signed once per rollout step; name it, R0 to R8",
                signing.stage
            ))
        }
        (_, Some(_)) => return Err("a rollout step belongs to stages 8 and 9".to_string()),
        _ => {}
    }
    if let State::NotApplicable(why) =
        state_of(work, signing.stage, signing.use_id, signing.rollout_step)
    {
        return Err(format!(
            "stage {} does not apply to this use: {why}",
            signing.stage
        ));
    }
    opens(work, signing.stage, signing.use_id, signing.rollout_step)?;
    let owed = owes(work, signing.stage, signing.use_id, signing.rollout_step);
    if !owed.is_empty() {
        let what: Vec<&str> = owed.iter().map(|owed| owed.what.as_str()).collect();
        return Err(format!(
            "stage {} is not complete and cannot be signed. It still owes: {}",
            signing.stage,
            what.join("; ")
        ));
    }
    if *role == Role::Reviewer {
        // The Reviewer must not review their own work.
        let own = work.state.signed.iter().find(|signed| {
            !signed.lapsed
                && matches!(signed.role.as_str(), "assessor" | "implementer")
                && signed.name.eq_ignore_ascii_case(&name)
        });
        if let Some(own) = own {
            return Err(format!(
                "{name} signed stage {} as {}; the Reviewer must not review their own work (method, section 3)",
                own.stage, own.role
            ));
        }
    } else if matches!(role, Role::Assessor | Role::Implementer) {
        let reviewed = work.state.signed.iter().any(|signed| {
            !signed.lapsed && signed.role == "reviewer" && signed.name.eq_ignore_ascii_case(&name)
        });
        if reviewed {
            return Err(format!(
                "{name} has signed as Reviewer in this assessment; the Reviewer must not review their own work (method, section 3)"
            ));
        }
    }
    let same = |signed: &SignOff| {
        signed.stage == signing.stage
            && signed.use_id.as_deref() == signing.use_id
            && signed.rollout_step.as_deref() == signing.rollout_step
            && signed.role == role.word()
    };
    if work
        .state
        .signed
        .iter()
        .any(|signed| same(signed) && !signed.lapsed)
    {
        return Err(format!(
            "stage {} is already signed by the {} and nothing was recorded in it since",
            signing.stage,
            role.title()
        ));
    }
    work.state.signed.retain(|signed| !same(signed));
    work.state.signed.push(SignOff {
        stage: signing.stage,
        use_id: signing.use_id.map(str::to_string),
        rollout_step: signing.rollout_step.map(str::to_string),
        role: role.word().to_string(),
        name: name.clone(),
        on: signing.on.to_string(),
        lapsed: false,
    });
    let state = state_of(work, signing.stage, signing.use_id, signing.rollout_step);
    Ok(format!(
        "Stage {} ({}){}{} signed by {name} as {} on {}. {}",
        row.number,
        row.name,
        signing
            .use_id
            .map_or(String::new(), |id| format!(" for {id}")),
        signing
            .rollout_step
            .map_or(String::new(), |step| format!(", {step},")),
        role.title(),
        signing.on,
        if state == State::Signed {
            "The stage is signed."
        } else {
            "It still needs the other signature."
        }
    ))
}
