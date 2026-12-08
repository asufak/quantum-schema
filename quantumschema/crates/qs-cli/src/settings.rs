//! Detector: the same size limits in configuration files.
//!
//! A sample configuration states defaults, often as commented-out lines.
//! Where the code states a different default for the same setting, the two
//! are attached to one site so that the disagreement can be seen.

use crate::{container_site, setting_key, upper_bound, Inventory};
use qs_data::{size_limit_unit, size_multiple};
use qs_ledger::{locate, LedgerBuilder};
use qs_model::{ConstraintSource, Examined};
use qs_schema::{read_settings, read_yaml_settings};
use std::collections::BTreeMap;

/// Files that configure the build, not the system.
const BUILD_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rustfmt.toml",
    ".rustfmt.toml",
    "clippy.toml",
    "deny.toml",
    "rust-toolchain.toml",
];

/// True for files this reader takes to be configuration.
pub fn is_configuration(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    if BUILD_FILES.contains(&name) {
        return false;
    }
    name == ".env"
        || [".toml", ".ini", ".conf", ".cfg", ".env", ".yaml", ".yml"]
            .iter()
            .any(|ending| name.ends_with(ending))
}

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SettingsSummary {
    pub files_searched: u64,
    pub limits_found: u64,
}

/// Records an upper bound for every setting whose name says it is a size
/// limit. `code_limits` maps setting names to the site the code gave them.
pub fn detect_config_limits(
    builder: &mut LedgerBuilder,
    inventory: &mut Inventory,
    code_limits: &BTreeMap<String, String>,
) -> SettingsSummary {
    let mut summary = SettingsSummary::default();
    for path in builder.paths().into_iter().filter(|p| is_configuration(p)) {
        let Ok(bytes) = builder.read(&path) else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            continue;
        };
        builder.mark(&path, Examined::Searched, None);
        summary.files_searched += 1;
        let lower = path.to_ascii_lowercase();
        let settings = if lower.ends_with(".yaml") || lower.ends_with(".yml") {
            read_yaml_settings(text)
        } else {
            read_settings(text)
        };
        for setting in settings {
            let (Some(unit), Ok(value)) =
                (size_limit_unit(&setting.key), u64::try_from(setting.value))
            else {
                continue;
            };
            let Some(location) = locate(&path, &bytes, setting.line, setting.line) else {
                continue;
            };
            if value == 0 {
                continue;
            }
            let (value, scaled) = match size_multiple(&setting.key) {
                None => (value, String::new()),
                Some(multiple) => match multiple.bytes(value) {
                    Some((bytes, note)) => (bytes, format!(". {note}")),
                    None => continue,
                },
            };
            summary.limits_found += 1;
            let site = match code_limits.get(&setting_key(&setting.key)) {
                Some(site) => site.clone(),
                None => inventory.add_site(container_site(
                    location.clone(),
                    &setting.key,
                    format!(
                        "Setting named {}: taken to be a size limit by its name{scaled}",
                        setting.key
                    ),
                )),
            };
            // A commented-out line sets nothing; it documents a value.
            let source = if setting.commented {
                ConstraintSource::Documentation
            } else {
                ConstraintSource::Config
            };
            inventory.add_constraint(upper_bound(site, value, unit, source, location));
        }
    }
    summary
}
