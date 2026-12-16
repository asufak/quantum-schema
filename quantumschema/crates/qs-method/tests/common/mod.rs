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
