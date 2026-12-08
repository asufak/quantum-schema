//! `quantumschema export`: the record in a format other tools read.

use crate::read_record;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ExportFormat {
    /// CycloneDX 1.6: packages and cryptographic assets.
    Cyclonedx,
    /// SARIF 2.1.0: findings and stops as results.
    Sarif,
}

impl ExportFormat {
    /// The file written in the record's directory when no other is named.
    pub fn file_name(self) -> &'static str {
        match self {
            ExportFormat::Cyclonedx => "quantumschema.cdx.json",
            ExportFormat::Sarif => "quantumschema.sarif",
        }
    }
}

/// Writes the record in `dir` in `format`, to `out` or to the format's
/// own file in `dir`. The record is read and never changed, and one
/// that does not validate is not exported.
pub fn export_dir(dir: &Path, format: ExportFormat, out: Option<&Path>) -> Result<PathBuf, String> {
    let record = read_record(dir)?;
    let document = match format {
        ExportFormat::Cyclonedx => qs_export::cyclonedx(&record),
        ExportFormat::Sarif => qs_export::sarif(&record),
    };
    let path = out.map_or_else(|| dir.join(format.file_name()), Path::to_path_buf);
    let mut text = serde_json::to_string_pretty(&document)
        .map_err(|e| format!("cannot write the document as JSON: {e}"))?;
    text.push('\n');
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}
