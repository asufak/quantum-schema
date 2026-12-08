//! Reads the dependency sections of `Cargo.toml`.

use toml::Value;

/// Which section of the manifest a dependency is declared in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// `[dependencies]`: part of the built program.
    Normal,
    /// `[dev-dependencies]`: tests and examples only.
    Dev,
    /// `[build-dependencies]`: the build script only.
    Build,
    /// `[target.'…'.dependencies]`: depends on the platform.
    Target,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestDep {
    /// The package name, after any `package = "…"` rename.
    pub name: String,
    pub section: Section,
    pub features: Vec<String>,
    pub default_features: bool,
    pub optional: bool,
    /// True for `workspace = true`: the details are in another file.
    pub inherited: bool,
    /// The manifest that declares it, when that is not the root one: a
    /// member of a workspace.
    pub declared_in: Option<String>,
}

impl ManifestDep {
    /// The file that declares it, for a sentence.
    pub fn file(&self) -> &str {
        self.declared_in.as_deref().unwrap_or("Cargo.toml")
    }
}

/// The `[workspace]` table of a root manifest.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkspaceDecl {
    /// Paths or patterns of the member directories.
    pub members: Vec<String>,
    pub exclude: Vec<String>,
    /// `[workspace.dependencies]`: what `workspace = true` refers to.
    pub dependencies: Vec<ManifestDep>,
}

impl WorkspaceDecl {
    /// Whether the directory `dir` (relative to the root, `/` between
    /// parts) is a member. `*` stands for any run of characters inside
    /// one part of the path. `None` if a pattern uses a form this reader
    /// does not know (`**`, `?`, `[`): the answer is then not known.
    pub fn has_member(&self, dir: &str) -> Option<bool> {
        let unknown = |pattern: &String| {
            pattern.contains("**") || pattern.contains('?') || pattern.contains('[')
        };
        if self.members.iter().chain(&self.exclude).any(unknown) {
            return None;
        }
        let matches = |pattern: &String| path_matches(pattern.trim_end_matches('/'), dir);
        Some(self.members.iter().any(matches) && !self.exclude.iter().any(matches))
    }
}

fn path_matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.trim_start_matches("./").split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    pattern.len() == path.len()
        && pattern
            .iter()
            .zip(&path)
            .all(|(pattern, part)| part_matches(pattern, part))
}

/// One part of a path against one part of a pattern, where `*` is any
/// run of characters.
fn part_matches(pattern: &str, part: &str) -> bool {
    let Some((before, rest)) = pattern.split_once('*') else {
        return pattern == part;
    };
    let Some(remaining) = part.strip_prefix(before) else {
        return false;
    };
    (0..=remaining.len())
        .filter(|at| remaining.is_char_boundary(*at))
        .any(|at| part_matches(rest, &remaining[at..]))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Absent for a workspace root with no package of its own.
    pub package_name: Option<String>,
    pub dependencies: Vec<ManifestDep>,
    /// Present when the manifest is the root of a workspace.
    pub workspace: Option<WorkspaceDecl>,
}

impl Manifest {
    /// The root manifest with the dependencies of the workspace's
    /// members added, each resolved against `[workspace.dependencies]`
    /// and marked with the member's manifest.
    ///
    /// Cargo builds the members of a workspace with their features
    /// unified, so a feature any member enables is taken as enabled.
    /// Which members are built is the builder's choice; this takes all of
    /// them, and a status that rests on a member says which.
    pub fn with_members(mut self, members: Vec<(String, Manifest)>) -> Manifest {
        let shared = self
            .workspace
            .as_ref()
            .map(|w| w.dependencies.clone())
            .unwrap_or_default();
        for (path, member) in members {
            for mut dep in member.dependencies {
                if dep.inherited {
                    if let Some(base) = shared.iter().find(|b| b.name == dep.name) {
                        // The member can add features and make it optional;
                        // the rest is the workspace's.
                        for feature in &base.features {
                            if !dep.features.contains(feature) {
                                dep.features.push(feature.clone());
                            }
                        }
                        dep.default_features = base.default_features;
                        dep.inherited = false;
                    }
                }
                dep.declared_in = Some(path.clone());
                self.merge(dep);
            }
        }
        self.dependencies.sort_by(|a, b| a.name.cmp(&b.name));
        self
    }

    /// One declaration per package and section: features are joined, and
    /// it is optional only if every declaration is.
    fn merge(&mut self, dep: ManifestDep) {
        let same = self
            .dependencies
            .iter_mut()
            .find(|d| d.name == dep.name && d.section == dep.section);
        match same {
            None => self.dependencies.push(dep),
            Some(existing) => {
                for feature in dep.features {
                    if !existing.features.contains(&feature) {
                        existing.features.push(feature);
                    }
                }
                existing.default_features |= dep.default_features;
                existing.inherited &= dep.inherited;
                if existing.optional && !dep.optional {
                    existing.optional = false;
                    existing.declared_in = dep.declared_in;
                }
            }
        }
    }
}

impl Manifest {
    /// The declaration of `name` in `[dependencies]`, if any.
    pub fn normal(&self, name: &str) -> Option<&ManifestDep> {
        self.dependencies
            .iter()
            .find(|d| d.name == name && d.section == Section::Normal)
    }

    /// Any declaration of `name`, whatever the section.
    pub fn any(&self, name: &str) -> Option<&ManifestDep> {
        self.normal(name)
            .or_else(|| self.dependencies.iter().find(|d| d.name == name))
    }
}

fn read_section(table: Option<&Value>, section: Section, out: &mut Vec<ManifestDep>) {
    let Some(table) = table.and_then(Value::as_table) else {
        return;
    };
    for (key, value) in table {
        let detail = value.as_table();
        let get = |field: &str| detail.and_then(|d| d.get(field));
        let flag = |field: &str| get(field).and_then(Value::as_bool);
        out.push(ManifestDep {
            name: get("package")
                .and_then(Value::as_str)
                .unwrap_or(key)
                .to_string(),
            section,
            features: get("features")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            // Both spellings are accepted by Cargo.
            default_features: flag("default-features")
                .or_else(|| flag("default_features"))
                .unwrap_or(true),
            optional: flag("optional").unwrap_or(false),
            inherited: flag("workspace").unwrap_or(false),
            declared_in: None,
        });
    }
}

pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let root: Value = toml::from_str(text).map_err(|e| format!("Cargo.toml: {e}"))?;
    let mut dependencies = Vec::new();
    read_section(root.get("dependencies"), Section::Normal, &mut dependencies);
    read_section(
        root.get("dev-dependencies"),
        Section::Dev,
        &mut dependencies,
    );
    read_section(
        root.get("build-dependencies"),
        Section::Build,
        &mut dependencies,
    );
    if let Some(targets) = root.get("target").and_then(Value::as_table) {
        for target in targets.values() {
            read_section(
                target.get("dependencies"),
                Section::Target,
                &mut dependencies,
            );
        }
    }
    dependencies.sort_by(|a, b| a.name.cmp(&b.name));
    let workspace = root.get("workspace").map(|table| {
        let list = |field: &str| {
            table
                .get(field)
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut shared = Vec::new();
        read_section(table.get("dependencies"), Section::Normal, &mut shared);
        WorkspaceDecl {
            members: list("members"),
            exclude: list("exclude"),
            dependencies: shared,
        }
    });
    Ok(Manifest {
        workspace,
        package_name: root
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(Value::as_str)
            .map(str::to_string),
        dependencies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[package]
name = "demo"

[dependencies]
hex = "0.4"
db = { version = "0.8", features = ["runtime", "postgres"] }
qr = { version = "0.12", default-features = false, features = ["svg"] }
renamed = { package = "real-name", version = "1", optional = true }
shared = { workspace = true }

[target.'cfg(unix)'.dependencies]
alloc = "0.5"

[dev-dependencies]
anyhow = "1"

[build-dependencies]
codegen = { version = "0.8", features = ["prost"] }
"#;

    #[test]
    fn sections_are_told_apart() {
        let m = parse_manifest(SAMPLE).unwrap();
        assert_eq!(m.package_name.as_deref(), Some("demo"));
        let section = |name: &str| m.any(name).unwrap().section;
        assert_eq!(section("hex"), Section::Normal);
        assert_eq!(section("alloc"), Section::Target);
        assert_eq!(section("anyhow"), Section::Dev);
        assert_eq!(section("codegen"), Section::Build);
        assert!(m.normal("anyhow").is_none());
    }

    #[test]
    fn features_and_defaults() {
        let m = parse_manifest(SAMPLE).unwrap();
        assert_eq!(m.normal("db").unwrap().features, ["runtime", "postgres"]);
        assert!(m.normal("db").unwrap().default_features);
        assert!(!m.normal("qr").unwrap().default_features);
        assert!(m.normal("hex").unwrap().features.is_empty());
    }

    #[test]
    fn renames_optional_and_inherited() {
        let m = parse_manifest(SAMPLE).unwrap();
        assert!(m.normal("renamed").is_none());
        assert!(m.normal("real-name").unwrap().optional);
        assert!(m.normal("shared").unwrap().inherited);
    }

    #[test]
    fn a_workspace_root_has_no_package_name() {
        let m = parse_manifest("[workspace]\nmembers = [\"a\"]\n").unwrap();
        assert_eq!(m.package_name, None);
        assert!(m.dependencies.is_empty());
    }

    #[test]
    fn malformed_toml_is_an_error() {
        assert!(parse_manifest("[dependencies\n").is_err());
    }

    const ROOT: &str = r#"
[workspace]
members = ["src/*", "tools/gen"]
exclude = ["src/skipped"]

[workspace.dependencies]
db = { version = "0.8", default-features = false, features = ["runtime"] }
hex = "0.4"
"#;

    #[test]
    fn a_workspace_root_says_who_its_members_are() {
        let root = parse_manifest(ROOT).unwrap();
        assert_eq!(root.package_name, None);
        let workspace = root.workspace.unwrap();
        assert_eq!(workspace.has_member("src/api"), Some(true));
        assert_eq!(workspace.has_member("tools/gen"), Some(true));
        assert_eq!(workspace.has_member("src/skipped"), Some(false));
        // One level only, and not the directory itself.
        assert_eq!(workspace.has_member("src/api/inner"), Some(false));
        assert_eq!(workspace.has_member("src"), Some(false));
        assert_eq!(workspace.has_member("tools/other"), Some(false));
        assert!(parse_manifest(SAMPLE).unwrap().workspace.is_none());
    }

    #[test]
    fn a_pattern_this_reader_does_not_know_gives_no_answer() {
        let root = parse_manifest("[workspace]\nmembers = [\"crates/**\"]\n").unwrap();
        assert_eq!(root.workspace.unwrap().has_member("crates/a"), None);
        let partial = parse_manifest("[workspace]\nmembers = [\"crates/qs-*\"]\n").unwrap();
        let partial = partial.workspace.unwrap();
        assert_eq!(partial.has_member("crates/qs-model"), Some(true));
        assert_eq!(partial.has_member("crates/other"), Some(false));
    }

    #[test]
    fn members_dependencies_are_resolved_against_the_workspace() {
        let api = parse_manifest(
            "[package]\nname = \"api\"\n[dependencies]\ndb = { workspace = true, features = [\"postgres\"] }\nhex = { workspace = true, optional = true }\n",
        )
        .unwrap();
        let data = parse_manifest(
            "[package]\nname = \"data\"\n[dependencies]\nhex = { workspace = true }\nlocal = \"1\"\n[dev-dependencies]\ndb = { workspace = true }\n",
        )
        .unwrap();
        let whole = parse_manifest(ROOT).unwrap().with_members(vec![
            ("src/api/Cargo.toml".to_string(), api),
            ("src/data/Cargo.toml".to_string(), data),
        ]);
        let db = whole.normal("db").unwrap();
        // The workspace's features and the member's own.
        assert_eq!(db.features, ["postgres", "runtime"]);
        assert!(!db.default_features);
        assert!(!db.inherited);
        assert_eq!(db.file(), "src/api/Cargo.toml");
        // Optional in one member, required in another: required.
        let hex = whole.normal("hex").unwrap();
        assert!(!hex.optional);
        assert_eq!(hex.file(), "src/data/Cargo.toml");
        assert_eq!(whole.normal("local").unwrap().file(), "src/data/Cargo.toml");
        // The dev-dependency is kept apart from the normal one.
        assert_eq!(
            whole.dependencies.iter().filter(|d| d.name == "db").count(),
            2
        );
    }
}
