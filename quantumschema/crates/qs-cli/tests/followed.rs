//! A signature followed from the call that makes it, in a made-up system
//! run through the whole assessment.

use qs_cli::{assess, resolve_target};
use qs_model::{validate, Action, Encoding, Object, Record, Status, StopReason};
use std::fs;
use std::path::PathBuf;

const LOCK: &str = "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\ndependencies = [\n \"ed25519-compact\",\n]\n\n[[package]]\nname = \"ed25519-compact\"\nversion = \"2.6.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
const MANIFEST: &str = "[package]\nname = \"demo\"\n\n[dependencies]\ned25519-compact = \"2\"\n";

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assess_source(name: &str, source: &str) -> Record {
    let dir = std::env::temp_dir().join(format!("qs-followed-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let scratch = Scratch(dir);
    fs::create_dir_all(scratch.0.join("src")).unwrap();
    fs::write(scratch.0.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(scratch.0.join("Cargo.lock"), LOCK).unwrap();
    fs::write(scratch.0.join("src/worker.rs"), source).unwrap();
    let target = resolve_target("ML-DSA-44", &["ML-DSA-65".to_string()]).unwrap();
    let record = assess(&scratch.0, target).unwrap();
    assert_eq!(validate(&record), Vec::<String>::new());
    record
}

/// One signature, encoded and tagged, set as a header in another function.
const ONE: &str = "use ed25519_compact::*;\n\npub struct Secret(KeyPair);\n\nimpl Secret {\n    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {\n        self.0.sk.sign(bytes, None).to_vec()\n    }\n}\n\nfn headers_for(signature: String) -> HeaderMap {\n    let mut headers = HeaderMap::new();\n    headers.insert(X_SIGNATURE, signature.parse().unwrap());\n    headers\n}\n\npub fn dispatch(body: &str, secret: &Secret) -> HeaderMap {\n    let sig = secret.sign(body.as_bytes());\n    let text = format!(\"v1a,{}\", STANDARD.encode(sig));\n    headers_for(text)\n}\n";

#[test]
fn a_signature_in_a_header_is_measured_against_the_common_header_limit() {
    let record = assess_source("one", ONE);
    let made = record
        .sites
        .iter()
        .find(|s| s.action == Action::Create)
        .expect("the signing call is a site");
    assert_eq!(
        (made.object, made.location.line_start),
        (Object::Signature, 7)
    );
    assert!(made.use_id.is_some());
    let basis = made.basis.as_deref().unwrap();
    assert!(
        basis.contains("the type of the value it is called on was not determined"),
        "{basis}"
    );
    assert!(
        basis.contains("row ed25519_compact/SecretKey/sign of the sources table, read for the version this system locks"),
        "{basis}"
    );

    let header = record
        .sites
        .iter()
        .find(|s| s.action == Action::Transport)
        .expect("the header is a site");
    assert_eq!(header.location.line_start, 13);
    assert_eq!(header.subject.as_deref(), Some("X_SIGNATURE"));
    assert_eq!(header.encoding, Encoding::Base64);
    let finding = record
        .findings
        .iter()
        .find(|f| f.site == header.id)
        .expect("a finding for the header");
    assert_eq!(finding.status, Status::Conditional);
    let rows: Vec<_> = finding
        .sizes
        .iter()
        .map(|r| (r.before, r.after, r.margin, r.violated))
        .collect();
    assert_eq!(
        rows,
        [
            (Some(92), 3232, 4960, Some(false)),
            (Some(92), 4416, 3776, Some(false)),
        ]
    );
    assert!(finding
        .assumptions
        .iter()
        .any(|a| a.starts_with("The limit is not this system's")));
    // The call that makes it is not itself a finding.
    assert!(!record.findings.iter().any(|f| f.site == made.id));
}

/// One signature per key, joined, in one header.
const MANY: &str = "use ed25519_compact::*;\n\npub struct Secret(KeyPair);\n\nimpl Secret {\n    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {\n        self.0.sk.sign(bytes, None).to_vec()\n    }\n}\n\npub fn dispatch(body: &str, keys: &[Secret], request: Request) -> Request {\n    let all = keys\n        .iter()\n        .map(|key| format!(\"v1a,{}\", STANDARD.encode(key.sign(body.as_bytes()))))\n        .collect::<Vec<_>>()\n        .join(\" \");\n    request.header(X_SIGNATURE, all)\n}\n";

#[test]
fn one_signature_for_each_key_is_counted_as_how_many_fit() {
    let record = assess_source("many", MANY);
    let header = record
        .sites
        .iter()
        .find(|s| s.action == Action::Transport)
        .expect("the header is a site");
    assert_eq!(
        header.multiplicity.collection.as_deref(),
        Some("X_SIGNATURE")
    );
    let finding = record
        .findings
        .iter()
        .find(|f| f.site == header.id)
        .expect("a finding for the header");
    // 8,192 / 92 = 89 today; / 3,232 = 2; / 4,416 = 1.
    for part in ["89", "ML-DSA-44", "ML-DSA-65"] {
        assert!(finding.arithmetic.contains(part), "{}", finding.arithmetic);
    }
    assert!(
        finding
            .arithmetic
            .contains("Limit: 8,192 bytes by row http/header of the built-in tables"),
        "{}",
        finding.arithmetic
    );
    assert!(header
        .basis
        .as_deref()
        .unwrap()
        .contains("what separates them is not counted"));
}

/// Logged, bound to a query, and handed to something unknown.
const ELSEWHERE: &str = "use ed25519_compact::KeyPair;\n\npub async fn create(seed: Seed, pool: &Pool) {\n    let pair = KeyPair::from_seed(seed);\n    let public = pair.pk;\n    debug!(\"made {:?}\", hex::encode(public));\n    sqlx::query(\"INSERT INTO keys (public) VALUES ($1)\")\n        .bind(public.to_vec())\n        .execute(pool)\n        .await;\n    vault::put(pair.sk);\n}\n";

#[test]
fn growth_without_a_limit_is_a_finding_and_a_lost_value_is_a_stop() {
    let record = assess_source("elsewhere", ELSEWHERE);
    let logged = record
        .sites
        .iter()
        .find(|s| s.action == Action::Log)
        .expect("the log line is a site");
    assert_eq!(
        (logged.object, logged.encoding),
        (Object::PublicKey, Encoding::Hex)
    );
    let finding = record
        .findings
        .iter()
        .find(|f| f.site == logged.id)
        .unwrap();
    assert_eq!(finding.impact_class, "I7");
    // 32 bytes are 64 hex characters; 1,312 are 2,624.
    assert!(
        finding
            .arithmetic
            .starts_with("Today (Ed25519): 64 characters. ML-DSA-44: 2,624 characters, 41.0 times"),
        "{}",
        finding.arithmetic
    );
    let stored = record
        .sites
        .iter()
        .find(|s| s.action == Action::Store && s.today.is_some())
        .expect("the bound parameter is a site");
    assert!(stored
        .basis
        .as_deref()
        .unwrap()
        .contains("which column it goes to was not determined"));
    assert!(record.findings.iter().any(|f| f.site == stored.id));
    let stop = record
        .stops
        .iter()
        .find(|t| t.reason == StopReason::UnsupportedForm && t.note.contains("vault::put"))
        .expect("the private key handed to vault::put is a stop");
    assert!(
        stop.note.starts_with(
            "A private key made at src/worker.rs:4 was followed to here and no further"
        ),
        "{}",
        stop.note
    );
    assert_eq!(stop.location.as_ref().unwrap().line_start, 11);
}

/// A parse the older detector does not see: the type comes in by a glob
/// import. The public half of the parsed key goes to a header.
const GLOB: &str = "use ed25519_compact::*;\n\npub struct Held(pub KeyPair);\n\nimpl Held {\n    pub fn from_slice(bytes: &[u8]) -> Result<Self, Error> {\n        Ok(Held(KeyPair::from_slice(bytes)?))\n    }\n}\n\npub fn announce(bytes: &[u8], request: Request) -> Request {\n    let held = Held::from_slice(bytes).unwrap();\n    request.header(X_KEY, hex::encode(held.0.pk))\n}\n";

#[test]
fn a_parse_seen_only_by_following_is_a_site_and_what_is_parsed_is_followed() {
    let record = assess_source("glob", GLOB);
    let parse = record
        .sites
        .iter()
        .find(|s| s.action == Action::Parse)
        .expect("the parse is a site");
    assert_eq!(
        (parse.object, parse.location.line_start),
        (Object::PrivateKey, 7)
    );
    let fixed = record.findings.iter().find(|f| f.site == parse.id).unwrap();
    assert_eq!(fixed.impact_class, "I1");
    assert!(
        fixed.arithmetic.contains("Limit exactly 64"),
        "{}",
        fixed.arithmetic
    );
    // One parse site, not two.
    assert_eq!(
        record
            .sites
            .iter()
            .filter(|s| s.action == Action::Parse)
            .count(),
        1
    );
    let header = record
        .sites
        .iter()
        .find(|s| s.action == Action::Transport)
        .expect("the header is a site");
    assert_eq!(
        (header.object, header.encoding),
        (Object::PublicKey, Encoding::Hex)
    );
    assert!(header
        .basis
        .as_deref()
        .unwrap()
        .starts_with("A private key followed from the call that parses it"));
}
