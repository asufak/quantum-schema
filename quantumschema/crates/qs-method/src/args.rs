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

/// Days from 1970-01-01 to a day written `YYYY-MM-DD`.
pub(crate) fn days(date: &str) -> Option<i64> {
    if !is_date(date) {
        return None;
    }
    let year: i64 = date[0..4].parse().ok()?;
    let month: i64 = date[5..7].parse().ok()?;
    let day: i64 = date[8..10].parse().ok()?;
    // Count years from March, so that the leap day is the last of one.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

/// The day that is `days` after 1970-01-01, written `YYYY-MM-DD`.
pub(crate) fn day(days: i64) -> String {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Today by the machine's clock, in universal time.
pub fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    day((seconds / 86_400) as i64)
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

    #[test]
    fn a_day_is_counted_from_1970() {
        assert_eq!(day(0), "1970-01-01");
        assert_eq!(day(11_016), "2000-02-29");
        assert_eq!(day(20_803), "2026-12-16");
        assert_eq!(day(47_541), "2100-03-01");
        for date in ["1970-01-01", "2000-02-29", "2026-12-16", "2028-12-31"] {
            assert_eq!(days(date).map(day).as_deref(), Some(date));
        }
        assert_eq!(days("2027-02-29"), None);
    }
}
