//! Detector: keys placed in a URL query string.
//!
//! `format!("/account?pubkey={}", key)` puts the whole key in a URL. URLs
//! are limited in length by servers, proxies and clients, each in its own
//! way, and none of those limits is in the system's own code. The engine
//! records the site and attaches the commonly cited limits from the
//! default-limits table, which are unverified.

use crate::{Inventory, Sources};
use qs_data::{default_limits, object_named};
use qs_model::{
    Action, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Multiplicity,
    Operator, Site,
};

/// A query parameter filled from a placeholder: `?name={}` or `&name={x}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryParameter {
    pub name: String,
    /// Byte offset of the name in the text.
    pub offset: usize,
}

fn is_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

/// Finds query parameters whose value is a format placeholder.
pub fn query_parameters(text: &str) -> Vec<QueryParameter> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    for at in 0..bytes.len().saturating_sub(1) {
        // `={` begins a placeholder; `={{` is an escaped brace, not one.
        if bytes[at] != b'=' || bytes[at + 1] != b'{' || bytes.get(at + 2) == Some(&b'{') {
            continue;
        }
        if !bytes[at + 2..].iter().take(40).any(|b| *b == b'}') {
            continue;
        }
        let mut start = at;
        while start > 0 && is_name_char(bytes[start - 1]) {
            start -= 1;
        }
        if start == at {
            continue;
        }
        let before = &text[..start];
        if before.ends_with('?') || before.ends_with('&') || before.ends_with("&amp;") {
            found.push(QueryParameter {
                name: text[start..at].to_string(),
                offset: start,
            });
        }
    }
    found
}

/// The URL text around a parameter, on one line, and how many characters
/// of it come before the placeholder: `/account?pubkey=` is 16.
fn excerpt(text: &str, offset: usize) -> (String, u64) {
    let line_start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    let from = text[line_start..offset]
        .rfind(|c: char| c.is_whitespace() || c == '"' || c == '=' || c == '\'')
        .map_or(line_start, |i| line_start + i + 1);
    let to = text[offset..line_end]
        .find(|c: char| c.is_whitespace() || c == '>' || c == '"' || c == '\'')
        .map_or(line_end, |i| offset + i);
    let before_value = text[offset..to].find('=').map_or(to, |i| offset + i + 1);
    (
        text[from..to].chars().take(80).collect(),
        text[from..before_value].chars().count() as u64,
    )
}

/// Records a site for every query parameter that is named for a
/// cryptographic object and filled from a placeholder. Returns the count.
pub fn detect_url_sites(sources: &Sources, inventory: &mut Inventory) -> u64 {
    let limits: Vec<_> = ["http/url-low", "http/url-high"]
        .iter()
        .filter_map(|id| default_limits().get(id))
        .collect();
    let mut count = 0;
    for (path, file) in &sources.files {
        for literal in file.parsed.string_literals() {
            for parameter in query_parameters(&literal.source) {
                let Some(object) = object_named(&parameter.name) else {
                    continue;
                };
                let line = literal.line_at(parameter.offset);
                if sources.is_test_code(path, line) {
                    continue;
                }
                let Some(location) = sources.locate(path, line, line) else {
                    continue;
                };
                count += 1;
                let (shown, prefix) = excerpt(&literal.source, parameter.offset);
                let site = inventory.add_site(Site {
                    id: String::new(),
                    use_id: None,
                    basis: Some(format!(
                        "Query parameter {} filled from a placeholder: taken to carry a key or signature by its name",
                        parameter.name
                    )),
                    object,
                    location,
                    action: Action::Embed,
                    encoding: Encoding::Unknown,
                    // The path and query written before the key are added to it.
                    multiplicity: Multiplicity {
                        overhead_per_entry: Some(prefix),
                        ..Multiplicity::single()
                    },
                    enclosing: Some(format!("URL query string: {shown}")),
                    evidence: Evidence::located(),
                });
                for row in &limits {
                    inventory.add_constraint(Constraint {
                        id: String::new(),
                        site: site.clone(),
                        operator: Operator::AtMost,
                        value: row.value,
                        unit: row.unit,
                        kind: ConstraintKind::UpperBound,
                        source: ConstraintSource::DefaultLimitsTable,
                        location: None,
                        table_row: Some(row.id.clone()),
                        table_row_verified: Some(row.verified),
                        evidence: Evidence::from_table(),
                    });
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<String> {
        query_parameters(text).into_iter().map(|p| p.name).collect()
    }

    #[test]
    fn the_link_the_pilot_met() {
        let text = "<p> Verify admission <a href=/account?pubkey={}>here</a></p>";
        assert_eq!(names(text), ["pubkey"]);
        assert_eq!(
            excerpt(text, query_parameters(text)[0].offset),
            ("/account?pubkey={}".to_string(), 16)
        );
    }

    #[test]
    fn several_parameters_and_named_placeholders() {
        assert_eq!(
            names("/v?kind={kind}&sig={sig}&amp;pubkey={0}"),
            ["kind", "sig", "pubkey"]
        );
    }

    #[test]
    fn things_that_are_not_query_parameters() {
        assert!(names("pubkey={}").is_empty());
        assert!(names("style=\"width={}px\"").is_empty());
        assert!(names("UPDATE account SET balance=balance - ?1 WHERE pubkey=?2").is_empty());
        assert!(names("?pubkey={{literal}}").is_empty());
        assert!(names("?pubkey=fixed").is_empty());
    }
}
