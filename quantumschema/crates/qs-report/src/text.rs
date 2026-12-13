//! Small pieces of Markdown shared by every document.

use qs_model::Record;
use serde::Serialize;

/// What a blank decision is rendered as.
pub const NOT_DECIDED: &str = "**not decided**";

/// The word for an enum value, as the record spells it, with spaces:
/// `not_built` becomes `not built`.
pub fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(text)) => text.replace('_', " "),
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

/// Text made safe for one table cell: no line breaks, no bare bars.
pub fn cell(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.replace('|', "\\|")
}

/// A decision, or the not-decided marker when it is blank.
pub fn decided(text: &str) -> String {
    if text.trim().is_empty() {
        NOT_DECIDED.to_string()
    } else {
        cell(text)
    }
}

/// A list in one cell; a dash when it is empty.
pub fn listed(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        cell(&items.join(", "))
    }
}

pub fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

/// A Markdown table. With no rows it says so, so that an empty table is
/// never mistaken for a missing one.
pub fn table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = format!("| {} |\n", headers.join(" | "));
    out.push_str(&format!("|{}\n", "---|".repeat(headers.len())));
    for row in rows {
        out.push_str(&format!("| {} |\n", row.join(" | ")));
    }
    if rows.is_empty() {
        out.push_str("\nNone.\n");
    }
    out
}

/// The line under every title: revision, method, tool, and the fact that
/// nothing was observed.
pub fn header_line(record: &Record) -> String {
    format!(
        "Revision `{}`{} · {} {} · {} {} · **from static sources only**{}",
        record.system.revision,
        record
            .system
            .directory
            .as_ref()
            .map_or(String::new(), |d| format!(", directory `{d}`")),
        record.method.name,
        record.method.version,
        record.tool.name,
        record.tool.version,
        if record.assisted {
            " · **assisted: some facts were stated by an AI assistant and checked by the engine only for the text they cite**"
        } else {
            ""
        }
    )
}

/// The completeness estimate and what it rests on, as two sentences.
pub fn completeness_text(record: &Record) -> String {
    let sentence = |text: &str| {
        let text = text.trim();
        if text.ends_with('.') {
            text.to_string()
        } else {
            format!("{text}.")
        }
    };
    let c = &record.coverage.completeness;
    format!("{} Basis: {}", sentence(&c.estimate), sentence(&c.basis))
}

#[cfg(test)]
mod tests {
    use super::*;
    use qs_model::{Built, StopReason};

    #[test]
    fn enum_values_are_spelled_as_in_the_record() {
        assert_eq!(word(&Built::NotBuilt), "not built");
        assert_eq!(word(&StopReason::GenericContainer), "generic container");
    }

    #[test]
    fn a_cell_cannot_break_its_table() {
        assert_eq!(cell("a | b\nc"), "a \\| b c");
    }

    #[test]
    fn a_blank_decision_is_marked() {
        assert_eq!(decided("  "), NOT_DECIDED);
        assert_eq!(decided("high"), "high");
    }

    #[test]
    fn an_empty_table_says_none() {
        let text = table(&["A", "B"], &[]);
        assert_eq!(text, "| A | B |\n|---|---|\n\nNone.\n");
        let text = table(&["A"], &[vec!["1".into()]]);
        assert_eq!(text, "| A |\n|---|\n| 1 |\n");
    }
}
