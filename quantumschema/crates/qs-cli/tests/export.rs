//! `quantumschema export`.

use qs_cli::{export_dir, ExportFormat, RECORD_FILE};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A directory of its own holding a copy of the example record.
fn output_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qs-export-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/example/record.json");
    std::fs::copy(example, dir.join(RECORD_FILE)).unwrap();
    dir
}

#[test]
fn cyclonedx_is_written_next_to_the_record_and_the_record_is_untouched() {
    let dir = output_dir("cdx");
    let before = std::fs::read(dir.join(RECORD_FILE)).unwrap();
    let path = export_dir(&dir, ExportFormat::Cyclonedx, None).unwrap();
    assert_eq!(path, dir.join("quantumschema.cdx.json"));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with('\n'));
    let bom: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(bom["bomFormat"], "CycloneDX");
    assert_eq!(std::fs::read(dir.join(RECORD_FILE)).unwrap(), before);
    // Written twice, the file is the same.
    export_dir(&dir, ExportFormat::Cyclonedx, None).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn another_file_can_be_named_and_an_invalid_record_is_not_exported() {
    let dir = output_dir("out");
    let named = dir.join("bom.json");
    assert_eq!(
        export_dir(&dir, ExportFormat::Cyclonedx, Some(&named)).unwrap(),
        named
    );
    assert!(named.exists());
    assert!(!dir.join("quantumschema.cdx.json").exists());

    let text = std::fs::read_to_string(dir.join(RECORD_FILE)).unwrap();
    let mut record: Value = serde_json::from_str(&text).unwrap();
    record["findings"].as_array_mut().unwrap().pop();
    std::fs::write(dir.join(RECORD_FILE), record.to_string()).unwrap();
    std::fs::remove_file(&named).unwrap();
    let refused = export_dir(&dir, ExportFormat::Cyclonedx, Some(&named)).unwrap_err();
    assert!(refused.contains("not a valid record"), "{refused}");
    assert!(!named.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}
