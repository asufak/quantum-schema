//! Reading what a tool was given. Every refusal says what was given.

use serde_json::{Map, Value};

/// What a tool answers: a result, or a refusal in words for the
/// assistant. A refusal changes nothing.
pub type Answer = Result<Value, String>;

/// A text argument, if given. Empty text is refused: it says nothing.
pub(crate) fn text<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
) -> Result<Option<&'a str>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.trim().is_empty() => {
            Err(format!("{name} is empty; say something or leave it out"))
        }
        Some(Value::String(text)) => Ok(Some(text.trim())),
        Some(other) => Err(format!("{name} must be text; got {other}")),
    }
}

/// A whole number, if given.
pub(crate) fn number(arguments: &Map<String, Value>, name: &str) -> Result<Option<u64>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(given) => given
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("{name} must be a whole number; got {given}")),
    }
}

/// Refuses names the tool does not take, and the absence of one it needs.
pub(crate) fn check_names(
    tool: &str,
    known: &[&str],
    required: &[&str],
    arguments: &Map<String, Value>,
) -> Result<(), String> {
    for name in arguments.keys() {
        if !known.contains(&name.as_str()) {
            return Err(if known.is_empty() {
                format!("{tool} takes no arguments; got {name}")
            } else {
                format!(
                    "{tool} has no argument {name}; it takes: {}",
                    known.join(", ")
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

/// True for a day written `YYYY-MM-DD` that exists.
pub(crate) fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    let number = |part: &str| part.parse::<u32>().ok();
    let (Some(year), Some(month), Some(day)) =
        (number(parts[0]), number(parts[1]), number(parts[2]))
    else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_must_exist() {
        assert!(is_date("2028-02-29"));
        assert!(!is_date("2027-02-29"));
        assert!(!is_date("2027-13-01"));
        assert!(!is_date("27-01-01"));
        assert!(!is_date("soon"));
    }
}
