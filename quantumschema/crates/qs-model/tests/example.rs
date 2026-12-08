//! The worked example from sprint 0 must read into the model and write
//! back without loss.

use qs_model::Record;

const EXAMPLE: &str = include_str!("../../../spec/example/record.json");

#[test]
fn example_record_deserialises() {
    let record: Record = serde_json::from_str(EXAMPLE).expect("example must match the model");
    assert_eq!(record.schema_version, qs_model::SCHEMA_VERSION);
    assert_eq!(record.ledger.files.len(), 57);
    assert_eq!(record.findings.len(), 3);
    assert!(record.static_only);
}

#[test]
fn example_record_round_trips_without_loss() {
    let record: Record = serde_json::from_str(EXAMPLE).unwrap();
    let written = serde_json::to_string(&record).unwrap();
    let again: Record = serde_json::from_str(&written).unwrap();
    assert_eq!(record, again);

    let original: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    let rewritten: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(original, rewritten, "no field may be dropped or added");
}

/// A size today that is not known is written `null`, never left out and
/// never zero; a record written before this could be said still reads.
#[test]
fn a_size_today_that_is_not_known_is_null() {
    let mut record: Record = serde_json::from_str(EXAMPLE).unwrap();
    let finding = record
        .findings
        .iter_mut()
        .find(|f| !f.sizes.is_empty())
        .unwrap();
    assert!(finding.sizes[0].before.is_some());
    finding.sizes[0].before = None;
    let written = serde_json::to_value(&record).unwrap();
    let row = written["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|f| f["sizes"].as_array().unwrap().first())
        .unwrap();
    assert!(row.as_object().unwrap().contains_key("before"));
    assert!(row["before"].is_null());
    let again: Record = serde_json::from_value(written).unwrap();
    assert_eq!(again, record);
    assert_eq!(qs_model::validate(&again), Vec::<String>::new());
}
