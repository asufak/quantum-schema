//! A small system that is not Rust, and helpers to drive an assessment.
#![allow(dead_code)]

use qs_method::{Answer, Work};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::PathBuf;

/// A scratch directory removed when dropped.
pub struct TestDir(pub PathBuf);

impl TestDir {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("qs-method-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        TestDir(dir)
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.0.join(relative)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub const TOKENS: &str = "import jwt\n\nALGORITHM = \"ES256\"\n\ndef issue(key, claims):\n    return jwt.encode(claims, key, algorithm=ALGORITHM)\n\ndef check(key, token):\n    return jwt.decode(token, key, algorithms=[ALGORITHM])\n";
pub const SCHEMA: &str =
    "CREATE TABLE sessions (\n  id INTEGER PRIMARY KEY,\n  token VARCHAR(512) NOT NULL\n);\n";

/// A system of three files under `system/`, and an empty `out/`.
pub fn system(name: &str) -> TestDir {
    let dir = TestDir::new(name);
    dir.write("system/app/tokens.py", TOKENS);
    dir.write("system/db/schema.sql", SCHEMA);
    dir.write(
        "system/requirements.txt",
        "PyJWT==2.8.0\ncryptography==42.0.5\n",
    );
    dir
}

pub fn open(dir: &TestDir) -> Work {
    Work::open(&dir.path("system"), Some(&dir.path("out"))).unwrap()
}

pub fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().expect("an object")
}

pub fn record(work: &mut Work, entry: Value) -> Answer {
    qs_method::record(work, &object(entry))
}

/// Records an entry that must be accepted, and returns its identifier.
pub fn add(work: &mut Work, entry: Value) -> String {
    let answer = record(work, entry.clone()).unwrap_or_else(|refusal| panic!("{entry}: {refusal}"));
    answer["recorded"].as_str().unwrap().to_string()
}

pub fn read_all(work: &mut Work) {
    for file in ["app/tokens.py", "db/schema.sql", "requirements.txt"] {
        qs_method::reading::read_file(work, &object(json!({ "file": file }))).unwrap();
    }
}

pub fn cite(file: &str, line: u32, quote: &str) -> Value {
    json!({ "file": file, "line_start": line, "quote": quote })
}

/// The signing use of the sample system.
pub fn signing_use(work: &mut Work) -> String {
    add(
        work,
        json!({
            "kind": "use", "id": "token-signing", "algorithm": "ECDSA", "parameters": "P-256 (ES256)",
            "role": "signature", "side": "produces", "negotiated": "no", "component": "PyJWT",
            "protects": "session tokens", "protected_for": "unknown", "provisional_class": "C",
            "cite": cite("app/tokens.py", 6, "jwt.encode(claims, key, algorithm=ALGORITHM)"),
        }),
    )
}

pub const OWNER: &str = "Amina Yusuf";

/// Everything stage 1 asks for, the person's part as reported by the owner.
pub fn scope(work: &mut Work) {
    add(
        work,
        json!({ "kind": "system", "name": "tokens", "repositories": "one repository, as given" }),
    );
    add(
        work,
        json!({ "kind": "component", "name": "app", "boundary": "inside" }),
    );
    add(
        work,
        json!({ "kind": "external_party", "name": "browsers", "exchanges": "session tokens" }),
    );
    for input in qs_method::PROGRAMME_INPUTS {
        add(
            work,
            json!({ "kind": "programme_input", "input": input, "missing": "yes" }),
        );
    }
    add(
        work,
        json!({ "kind": "threat_assumption", "assumption": "Quantum and classical advances against elliptic curves", "decided_by": OWNER }),
    );
    add(
        work,
        json!({ "kind": "reduced_path", "reason": "No defensible year", "decided_by": OWNER }),
    );
    add(
        work,
        json!({ "kind": "deadline", "applies": "no", "reported_by": OWNER }),
    );
}

/// Everything stage 2 asks of the system, after reading every file.
pub fn inventory(work: &mut Work) {
    read_all(work);
    for source in qs_method::ASSET_SOURCES {
        let examined = if matches!(*source, "dependencies" | "source_code") {
            "yes"
        } else {
            "no"
        };
        add(
            work,
            json!({ "kind": "asset_source", "source": source, "examined": examined, "note": "as far as three files show" }),
        );
    }
    add(
        work,
        json!({ "kind": "completeness_estimate", "estimate": "complete for the three files", "basis": "every file was read in full" }),
    );
}

/// A flow map of one step and one limit for the signing use, with every
/// side path marked. Returns the step and the constraint.
pub fn trace(work: &mut Work, id: &str) -> (String, String) {
    let step = add(
        work,
        json!({
            "kind": "step", "use": id, "object": "signature", "step": "persistence", "happens": "the token, which ends in the signature, is stored in sessions.token",
            "encoding": "base64url", "size_today": 64, "around": 120, "cite": cite("db/schema.sql", 3, "token VARCHAR(512)"),
        }),
    );
    let limit = add(
        work,
        json!({ "kind": "constraint", "use": id, "step": step, "operator": "at_most", "value": 512, "unit": "characters", "cite": cite("db/schema.sql", 3, "VARCHAR(512)") }),
    );
    for path in qs_method::SIDE_PATHS {
        add(
            work,
            json!({ "kind": "side_path", "use": id, "path": path, "status": "not_applicable", "note": "No such call in the three files" }),
        );
    }
    (step, limit)
}

pub fn finish(work: &mut Work, stage: u8, id: &str) -> Answer {
    qs_method::complete_stage(work, &object(json!({ "stage": stage, "use": id })))
}
