//! Reads `Cargo.lock`.
//!
//! The file is machine-written and very regular, so it is read line by line.
//! That keeps the line numbers of each entry, which a general TOML reader
//! would discard, and they are needed to cite the entry as evidence.
//! Anything unexpected is an error, never a guess.

/// A dependency as a lock entry names it: by name, with the version only
/// when several versions of that name are locked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepRef {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockPackage {
    pub name: String,
    pub version: String,
    /// Absent for packages of the workspace itself.
    pub source: Option<String>,
    pub dependencies: Vec<DepRef>,
    /// First and last line of the entry, counted from 1.
    pub line_start: u32,
    pub line_end: u32,
}

impl LockPackage {
    /// `name version`, the form used to tell two versions apart.
    pub fn label(&self) -> String {
        format!("{} {}", self.name, self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockFile {
    /// The lock format version, if stated.
    pub format: Option<u32>,
    pub packages: Vec<LockPackage>,
}

fn quoted(value: &str, line: u32) -> Result<String, String> {
    let value = value.trim().trim_end_matches(',');
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .filter(|v| !v.contains('"') && !v.contains('\\'))
        .map(str::to_string)
        .ok_or_else(|| format!("Cargo.lock line {line}: expected a plain quoted string"))
}

fn dep_ref(text: &str) -> DepRef {
    // "name", "name version" or "name version (source)".
    let mut parts = text.split(' ');
    let name = parts.next().unwrap_or_default().to_string();
    DepRef {
        name,
        version: parts.next().map(str::to_string),
    }
}

/// An entry while its lines are still being read.
#[derive(Default)]
struct Pending {
    name: Option<String>,
    version: Option<String>,
    source: Option<String>,
    dependencies: Vec<DepRef>,
    line_start: u32,
}

impl Pending {
    fn finish(self, line_end: u32) -> Result<LockPackage, String> {
        let line_start = self.line_start;
        let name = self
            .name
            .ok_or_else(|| format!("Cargo.lock line {line_start}: package with no name"))?;
        let version = self
            .version
            .ok_or_else(|| format!("Cargo.lock line {line_start}: {name} has no version"))?;
        Ok(LockPackage {
            name,
            version,
            source: self.source,
            dependencies: self.dependencies,
            line_start,
            line_end,
        })
    }
}

pub fn parse_lock(text: &str) -> Result<LockFile, String> {
    let mut format = None;
    let mut packages: Vec<LockPackage> = Vec::new();
    let mut current: Option<Pending> = None;
    let mut in_dependencies = false;
    let mut in_other_table = false;
    let mut last_content_line = 0u32;

    for (index, raw) in text.lines().enumerate() {
        let number = index as u32 + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if in_dependencies {
            if line == "]" {
                in_dependencies = false;
            } else if let Some(entry) = current.as_mut() {
                entry.dependencies.push(dep_ref(&quoted(line, number)?));
            }
            last_content_line = number;
            continue;
        }
        if line == "[[package]]" {
            if let Some(entry) = current.take() {
                packages.push(entry.finish(last_content_line)?);
            }
            current = Some(Pending {
                line_start: number,
                ..Pending::default()
            });
            in_other_table = false;
            last_content_line = number;
            continue;
        }
        if line.starts_with('[') {
            // [metadata] and [[patch.unused]] hold nothing the inventory uses.
            if let Some(entry) = current.take() {
                packages.push(entry.finish(last_content_line)?);
            }
            in_other_table = true;
            continue;
        }
        if in_other_table {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("Cargo.lock line {number}: not understood: {line}"))?;
        let (key, value) = (key.trim(), value.trim());
        match current.as_mut() {
            None => {
                if key == "version" {
                    format = value.parse().ok();
                }
            }
            Some(entry) => {
                match key {
                    "name" => entry.name = Some(quoted(value, number)?),
                    "version" => entry.version = Some(quoted(value, number)?),
                    "source" => entry.source = Some(quoted(value, number)?),
                    "dependencies" if value == "[" => in_dependencies = true,
                    "dependencies" => {
                        let inner = value
                            .strip_prefix('[')
                            .and_then(|v| v.strip_suffix(']'))
                            .ok_or_else(|| {
                                format!("Cargo.lock line {number}: bad dependency list")
                            })?;
                        for item in inner.split(',').map(str::trim).filter(|i| !i.is_empty()) {
                            entry.dependencies.push(dep_ref(&quoted(item, number)?));
                        }
                    }
                    "checksum" | "replace" => {}
                    other => {
                        return Err(format!("Cargo.lock line {number}: unknown key {other}"));
                    }
                }
                last_content_line = number;
            }
        }
    }
    if in_dependencies {
        return Err("Cargo.lock ends inside a dependency list".to_string());
    }
    if let Some(entry) = current.take() {
        packages.push(entry.finish(last_content_line)?);
    }
    Ok(LockFile { format, packages })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"# This file is automatically @generated by Cargo.
version = 4

[[package]]
name = "demo"
version = "0.1.0"
dependencies = [
 "left",
 "right 2.0.0",
]

[[package]]
name = "left"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00"

[[package]]
name = "right"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "right"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = [
 "left",
]

[metadata]
anything = "ignored"
"#;

    #[test]
    fn packages_versions_and_format() {
        let lock = parse_lock(SAMPLE).unwrap();
        assert_eq!(lock.format, Some(4));
        let labels: Vec<String> = lock.packages.iter().map(LockPackage::label).collect();
        assert_eq!(
            labels,
            ["demo 0.1.0", "left 1.0.0", "right 1.0.0", "right 2.0.0"]
        );
        assert_eq!(lock.packages[0].source, None);
    }

    #[test]
    fn dependencies_keep_the_version_when_given() {
        let lock = parse_lock(SAMPLE).unwrap();
        assert_eq!(
            lock.packages[0].dependencies,
            [
                DepRef {
                    name: "left".into(),
                    version: None
                },
                DepRef {
                    name: "right".into(),
                    version: Some("2.0.0".into())
                }
            ]
        );
    }

    #[test]
    fn entries_know_their_lines() {
        let lock = parse_lock(SAMPLE).unwrap();
        assert_eq!(
            (lock.packages[0].line_start, lock.packages[0].line_end),
            (4, 10)
        );
        assert_eq!(
            (lock.packages[3].line_start, lock.packages[3].line_end),
            (23, 29)
        );
    }

    #[test]
    fn unexpected_content_is_an_error() {
        assert!(parse_lock("[[package]]\nname = \"a\"\nversion = \"1\"\nsurprise = 1\n").is_err());
        assert!(parse_lock("[[package]]\nversion = \"1\"\n").is_err());
        assert!(parse_lock(
            "[[package]]\nname = \"a\"\nversion = \"1\"\ndependencies = [\n \"b\",\n"
        )
        .is_err());
    }
}
