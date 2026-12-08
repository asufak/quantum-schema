//! A signed token under a length limit, in a made-up system.

use qs_cli::{assess, resolve_target};
use qs_model::{validate, Action, Encoding, Object, Record, Status, StopReason};
use std::fs;
use std::path::PathBuf;

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n";
const MANIFEST: &str = "[package]\nname = \"demo\"\n";

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assess_source(name: &str, source: &str) -> Record {
    let dir = std::env::temp_dir().join(format!("qs-token-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let scratch = Scratch(dir);
    fs::create_dir_all(scratch.0.join("src")).unwrap();
    fs::write(scratch.0.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(scratch.0.join("Cargo.lock"), LOCK).unwrap();
    fs::write(scratch.0.join("src/token.rs"), source).unwrap();
    let target = resolve_target("ML-DSA-44", &["ML-DSA-65".to_string()]).unwrap();
    let record = assess(&scratch.0, target).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    record
}

const CHECKED: &str = "pub struct Config {\n    pub token_len_limit: u32,\n}\n\nimpl Default for Config {\n    fn default() -> Self {\n        Config { token_len_limit: 4096 }\n    }\n}\n\npub fn validate(token: &str, config: &Config) -> bool {\n    if token.len() > config.token_len_limit as usize {\n        return false;\n    }\n    let mut parts = token.split('.');\n    parts.next().is_some()\n}\n";

#[test]
fn the_limit_is_tied_to_the_signature_inside_the_token() {
    let record = assess_source("tied", CHECKED);
    let site = record
        .sites
        .iter()
        .find(|s| s.object == Object::Signature)
        .expect("a site for the signature in the token");
    assert_eq!(
        (site.location.file.as_str(), site.location.line_start),
        ("src/token.rs", 12)
    );
    assert_eq!(
        (site.action, site.encoding),
        (Action::Validate, Encoding::Base64Url)
    );
    assert_eq!(site.multiplicity.overhead_per_entry, Some(2));
    let basis = site.basis.as_deref().unwrap();
    assert!(
        basis.contains("row jose/jws-compact, read in its source"),
        "{basis}"
    );
    assert!(
        basis.contains("compared with token_len_limit at line 12"),
        "{basis}"
    );
    assert!(
        basis.contains("split on '.' at line 15; the value is named token"),
        "{basis}"
    );

    let finding = record.findings.iter().find(|f| f.site == site.id).unwrap();
    assert_eq!(finding.status, Status::Conditional);
    let rows: Vec<_> = finding
        .sizes
        .iter()
        .map(|r| (r.target.as_str(), r.before, r.after, r.margin, r.violated))
        .collect();
    // 3,227 and 4,412 characters, and two separators, under 4,096.
    assert_eq!(
        rows,
        [
            ("ML-DSA-44", None, 3_229, 867, Some(false)),
            ("ML-DSA-65", None, 4_414, -318, Some(true)),
        ]
    );
    // Both the check and the place the limit is defined are to be read.
    let lines: Vec<u32> = finding.lines_to_read.iter().map(|l| l.line_start).collect();
    assert_eq!(lines, [12, 7]);
    // The limit is no longer one whose contents are unknown.
    assert!(!record
        .stops
        .iter()
        .any(|s| s.reason == StopReason::GenericContainer));
}

/// Dots are split on everywhere. Without a name that says what the value
/// is, nothing is concluded.
#[test]
fn a_value_split_on_dots_that_no_name_calls_a_token_is_left_alone() {
    let source = CHECKED
        .replace("token_len_limit", "host_len_limit")
        .replace("token: &str", "host: &str")
        .replace("token.", "host.");
    let record = assess_source("host", &source);
    assert!(!record.sites.iter().any(|s| s.object == Object::Signature));
    assert!(record.findings.is_empty());
}

#[test]
fn the_function_s_name_is_enough() {
    let source = CHECKED
        .replace("token_len_limit", "input_len_limit")
        .replace(
            "pub fn validate(token: &str",
            "pub fn validate_jwt(token: &str",
        )
        .replace("token: &str", "input: &str")
        .replace("token.", "input.");
    let record = assess_source("fn-name", &source);
    let site = record
        .sites
        .iter()
        .find(|s| s.object == Object::Signature)
        .unwrap();
    assert!(site
        .basis
        .as_deref()
        .unwrap()
        .contains("the function is named validate_jwt"));
}

/// A limit handed in as a parameter is not followed: a stop, no finding.
#[test]
fn a_limit_that_is_a_parameter_is_a_stop() {
    let source = "pub fn validate(token: &str, max: usize) -> bool {\n    if token.len() > max {\n        return false;\n    }\n    token.split('.').count() == 3\n}\n";
    let record = assess_source("param", source);
    assert!(record.findings.is_empty());
    let stop = record
        .stops
        .iter()
        .find(|s| s.reason == StopReason::NotAttempted)
        .expect("a stop at the check");
    assert!(
        stop.note.contains("the limit is not named in the check"),
        "{}",
        stop.note
    );
    assert_eq!(stop.location.as_ref().unwrap().line_start, 2);
}
