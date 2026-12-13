//! Reading the arguments of a tool. Every refusal says what was given.

use serde_json::{Map, Value};

/// Refuses names the tool does not have, and the absence of one it needs.
pub(super) fn check_names(
    tool: &str,
    properties: &Value,
    required: &[&str],
    arguments: &Map<String, Value>,
) -> Result<(), String> {
    let known = properties.as_object().cloned().unwrap_or_default();
    for name in arguments.keys() {
        if !known.contains_key(name) {
            let mut names: Vec<&str> = known.keys().map(String::as_str).collect();
            names.sort_unstable();
            return Err(if names.is_empty() {
                format!("{tool} takes no arguments; got {name}")
            } else {
                format!(
                    "{tool} has no argument {name}; it takes: {}",
                    names.join(", ")
                )
            });
        }
    }
    for name in required {
        if matches!(arguments.get(*name), None | Some(Value::Null)) {
            return Err(format!("{tool} needs the argument {name}"));
        }
    }
    Ok(())
}

/// A text argument, if given.
pub(super) fn text<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
) -> Result<Option<&'a str>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(format!("{name} must be text; got {other}")),
    }
}

/// A whole number from `low` to `high`, if given.
pub(super) fn number(
    arguments: &Map<String, Value>,
    name: &str,
    low: u64,
    high: u64,
) -> Result<Option<u64>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(given) => match given.as_u64() {
            Some(n) if (low..=high).contains(&n) => Ok(Some(n)),
            _ => Err(format!(
                "{name} must be a whole number from {low} to {high}; got {given}"
            )),
        },
    }
}

/// True or false, if given.
pub(super) fn flag(arguments: &Map<String, Value>, name: &str) -> Result<Option<bool>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(other) => Err(format!("{name} must be true or false; got {other}")),
    }
}
