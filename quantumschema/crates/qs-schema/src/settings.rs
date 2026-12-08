//! Integer settings in configuration files, including commented-out ones.
//!
//! A sample configuration often documents a default as a commented line:
//! `#max_event_bytes = 131072`. That line is not in effect, but it is a
//! statement of what the default is, and can be compared with the code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub key: String,
    /// The `[section]` the line is under, if any.
    pub section: Option<String>,
    pub value: i128,
    /// Counted from 1.
    pub line: u32,
    /// True when the line is commented out: it documents a value and does
    /// not set one.
    pub commented: bool,
}

fn integer(text: &str) -> Option<i128> {
    // A trailing comment is allowed: `key = 1 # note`.
    let text = text.split('#').next()?.trim();
    let digits: String = text.chars().filter(|c| *c != '_').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn is_key(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
        && text
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
}

/// Reads lines of the form `key = integer` from TOML, INI or `.env` style
/// text. Other lines are ignored: this is not a TOML parser, and it does not
/// need to be one to find sizes.
pub fn read_settings(text: &str) -> Vec<Setting> {
    let mut section = None;
    let mut found = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let mut line = raw.trim();
        let mut commented = false;
        while let Some(rest) = line.strip_prefix('#').or_else(|| line.strip_prefix(';')) {
            commented = true;
            line = rest.trim_start();
        }
        if !commented && line.starts_with('[') {
            section = line
                .trim_start_matches('[')
                .split(']')
                .next()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if let (true, Some(value)) = (is_key(key), integer(value)) {
            found.push(Setting {
                key: key.to_string(),
                section: section.clone(),
                value,
                line: index as u32 + 1,
                commented,
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[limits]\n# Limit the maximum size of an EVENT message.  Defaults to 128 KB.\n# Set to 0 for unlimited.\n#max_event_bytes = 131072\n\nmessages_per_sec = 5\n\n[network]\nport = 8080 # default\naddress = \"0.0.0.0\"\nratio = 0.5\n";

    #[test]
    fn a_commented_default_is_read_and_marked() {
        let settings = read_settings(SAMPLE);
        let s = settings
            .iter()
            .find(|s| s.key == "max_event_bytes")
            .unwrap();
        assert_eq!((s.value, s.line, s.commented), (131_072, 4, true));
        assert_eq!(s.section.as_deref(), Some("limits"));
    }

    #[test]
    fn active_settings_sections_and_trailing_comments() {
        let settings = read_settings(SAMPLE);
        let port = settings.iter().find(|s| s.key == "port").unwrap();
        assert_eq!((port.value, port.commented), (8080, false));
        assert_eq!(port.section.as_deref(), Some("network"));
    }

    #[test]
    fn prose_strings_and_fractions_are_not_settings() {
        let keys: Vec<String> = read_settings(SAMPLE).into_iter().map(|s| s.key).collect();
        assert_eq!(keys, ["max_event_bytes", "messages_per_sec", "port"]);
    }

    #[test]
    fn underscores_in_numbers_and_env_style() {
        let settings = read_settings("MAX_BODY_BYTES=1_048_576\n; old = 3\n");
        assert_eq!(settings[0].value, 1_048_576);
        assert_eq!(settings[0].section, None);
        assert!(settings[1].commented);
    }
}
