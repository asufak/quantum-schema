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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Absent for a workspace root with no package of its own.
    pub package_name: Option<String>,
    pub dependencies: Vec<ManifestDep>,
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
    Ok(Manifest {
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
}
