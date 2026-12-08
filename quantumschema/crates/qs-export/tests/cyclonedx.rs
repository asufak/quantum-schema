//! The CycloneDX export, on the worked example record.

use qs_export::cyclonedx;
use qs_model::{Built, Record};
use serde_json::{json, Value};

const EXAMPLE: &str = include_str!("../../../spec/example/record.json");

fn record() -> Record {
    serde_json::from_str(EXAMPLE).expect("the example record")
}

fn value_of<'a>(component: &'a Value, name: &str) -> Vec<&'a str> {
    component["properties"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"] == format!("quantumschema:{name}"))
        .map(|p| p["value"].as_str().unwrap())
        .collect()
}

fn of_type<'a>(bom: &'a Value, kind: &str) -> Vec<&'a Value> {
    bom["components"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["type"] == kind)
        .collect()
}

#[test]
fn the_document_names_the_format_the_tool_and_the_system() {
    let record = record();
    let bom = cyclonedx(&record);
    assert_eq!(bom["bomFormat"], "CycloneDX");
    assert_eq!(bom["specVersion"], "1.6");
    assert_eq!(
        bom["metadata"]["component"]["name"],
        record.system.name.as_str()
    );
    assert_eq!(
        bom["metadata"]["component"]["version"],
        record.system.revision.as_str()
    );
    assert_eq!(
        bom["metadata"]["tools"]["components"][0]["name"],
        record.tool.name.as_str()
    );
    // Nothing the record does not hold.
    assert!(bom.get("serialNumber").is_none());
    assert!(bom["metadata"].get("timestamp").is_none());
    assert_eq!(
        value_of(&bom["metadata"], "completeness-basis"),
        [record.coverage.completeness.basis.as_str()]
    );
}

#[test]
fn the_same_record_gives_the_same_document() {
    let record = record();
    assert_eq!(
        cyclonedx(&record).to_string(),
        cyclonedx(&record).to_string()
    );
}

#[test]
fn each_package_is_a_library_once_with_what_the_record_says_of_it() {
    let mut record = record();
    // A second use of the same package, and a package that is not built.
    let mut again = record.uses[0].clone();
    again.id = "U-2".to_string();
    let mut unbuilt = record.uses[0].clone();
    unbuilt.id = "U-3".to_string();
    unbuilt.package.name = "aaa-unbuilt".to_string();
    unbuilt.package.built = Built::NotBuilt;
    unbuilt.package.built_reason = Some("behind a feature that is off".to_string());
    unbuilt.package.parents = vec!["near".to_string(), "far".to_string()];
    record.uses.extend([again, unbuilt]);

    let bom = cyclonedx(&record);
    let libraries = of_type(&bom, "library");
    assert_eq!(libraries.len(), 2);
    // In order of name, whatever the order of the uses.
    let first = libraries[0];
    assert_eq!(first["name"], "aaa-unbuilt");
    assert_eq!(first["scope"], "excluded");
    assert_eq!(value_of(first, "built"), ["not_built"]);
    assert_eq!(
        value_of(first, "built-reason"),
        ["behind a feature that is off"]
    );
    assert_eq!(value_of(first, "brought-in-by"), ["near < far"]);
    let second = libraries[1];
    assert_eq!(second["name"], record.uses[0].package.name.as_str());
    assert_eq!(second["version"], record.uses[0].package.version.as_str());
    assert_eq!(value_of(second, "use"), ["U-1", "U-2"]);
    assert!(second.get("scope").is_none());
    for invented in ["purl", "licenses", "hashes", "supplier"] {
        assert!(second.get(invented).is_none(), "{invented}");
    }
    assert_eq!(
        first["bom-ref"],
        json!(format!(
            "package:aaa-unbuilt@{}",
            record.uses[0].package.version
        ))
    );
}
