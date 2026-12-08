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

#[test]
fn what_a_package_provides_is_a_cryptographic_asset_with_where_it_was_read() {
    let mut record = record();
    // The same thing provided by a second package.
    let mut other = record.uses[0].clone();
    other.id = "U-2".to_string();
    other.package.name = "other-package".to_string();
    record.uses.push(other);

    let bom = cyclonedx(&record);
    let assets = algorithms(&bom);
    assert_eq!(assets.len(), 1);
    let asset = assets[0];
    let first = &record.uses[0];
    assert_eq!(asset["name"], first.algorithm.as_str());
    assert_eq!(asset["cryptoProperties"]["assetType"], "algorithm");
    let occurrences = asset["evidence"]["occurrences"].as_array().unwrap();
    assert_eq!(occurrences.len(), first.locations.len() * 2);
    assert_eq!(occurrences[0]["location"], first.locations[0].file.as_str());
    assert_eq!(occurrences[0]["line"], first.locations[0].line_start);
    assert_eq!(value_of(asset, "use"), ["U-1", "U-2"]);

    // Each package provides it; no other edge is drawn.
    let edges = bom["dependencies"].as_array().unwrap();
    assert_eq!(edges.len(), 2);
    for edge in edges {
        assert_eq!(edge["provides"], json!([asset["bom-ref"]]));
        assert!(edge.get("dependsOn").is_none());
        assert!(edge["ref"].as_str().unwrap().starts_with("package:"));
    }
}

#[test]
fn every_reference_is_unique_and_every_edge_points_at_a_component() {
    let record = record();
    let bom = cyclonedx(&record);
    let mut references: Vec<&str> = bom["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["bom-ref"].as_str().unwrap())
        .collect();
    references.push(bom["metadata"]["component"]["bom-ref"].as_str().unwrap());
    let mut unique = references.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), references.len());
    for edge in bom["dependencies"].as_array().unwrap() {
        assert!(references.contains(&edge["ref"].as_str().unwrap()));
        for provided in edge["provides"].as_array().unwrap() {
            assert!(references.contains(&provided.as_str().unwrap()));
        }
    }
}

#[test]
fn the_primitive_is_named_only_where_the_role_names_one() {
    use qs_model::Role;
    let mut record = record();
    let cases = [
        (Role::Signature, "signature"),
        (Role::Hashing, "hash"),
        (Role::KeyEstablishment, "other"),
        (Role::Encryption, "other"),
        (Role::Other, "other"),
    ];
    for (role, expected) in cases {
        record.uses[0].role = role;
        let bom = cyclonedx(&record);
        let asset = algorithms(&bom)[0];
        assert_eq!(
            asset["cryptoProperties"]["algorithmProperties"]["primitive"],
            expected
        );
        assert_eq!(
            value_of(asset, "role"),
            [serde_json::to_value(role).unwrap().as_str().unwrap()]
        );
    }
}

#[test]
fn capable_or_observed_is_given_only_where_the_record_says() {
    let mut record = record();
    record.uses[0].evidence.capable_or_observed = Some(qs_model::CapableOrObserved::Capable);
    let bom = cyclonedx(&record);
    let asset = algorithms(&bom)[0];
    assert_eq!(value_of(asset, "capable-or-observed"), ["capable"]);

    record.uses[0].evidence.capable_or_observed = None;
    let bom = cyclonedx(&record);
    let asset = algorithms(&bom)[0];
    assert!(value_of(asset, "capable-or-observed").is_empty());
    // No property anywhere has an empty value.
    for component in bom["components"].as_array().unwrap() {
        for p in component["properties"].as_array().unwrap() {
            assert!(!p["value"].as_str().unwrap().is_empty(), "{p}");
        }
    }
}

fn algorithms(bom: &Value) -> Vec<&Value> {
    of_type(bom, "cryptographic-asset")
        .into_iter()
        .filter(|c| c["bom-ref"].as_str().unwrap().starts_with("algorithm:"))
        .collect()
}

fn materials(bom: &Value) -> Vec<&Value> {
    of_type(bom, "cryptographic-asset")
        .into_iter()
        .filter(|c| c["bom-ref"].as_str().unwrap().starts_with("material:"))
        .collect()
}

#[test]
fn keys_and_signatures_are_assets_with_every_site_as_an_occurrence() {
    use qs_model::Object;
    let mut record = record();
    for site in &mut record.sites {
        site.object = Object::PublicKey;
        site.subject = None;
    }
    record.sites[0].subject = Some("Event.pubkey".to_string());
    record.sites[1].object = Object::Signature;
    let bom = cyclonedx(&record);
    let found = materials(&bom);
    let names: Vec<&str> = found.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["public key", "public key Event.pubkey", "signature"]
    );
    let key = found[1];
    assert_eq!(key["bom-ref"], "material:public_key:Event.pubkey");
    assert_eq!(
        key["cryptoProperties"]["assetType"],
        "related-crypto-material"
    );
    assert_eq!(
        key["cryptoProperties"]["relatedCryptoMaterialProperties"]["type"],
        "public-key"
    );
    let site = &record.sites[0];
    let occurrence = &key["evidence"]["occurrences"][0];
    assert_eq!(occurrence["location"], site.location.file.as_str());
    assert_eq!(occurrence["line"], site.location.line_start);
    assert!(occurrence["additionalContext"]
        .as_str()
        .unwrap()
        .starts_with("S-1: "));
    // No size is given: what a key measures is in the record's findings.
    assert!(key["cryptoProperties"]["relatedCryptoMaterialProperties"]
        .get("size")
        .is_none());
    assert_eq!(
        found[2]["cryptoProperties"]["relatedCryptoMaterialProperties"]["type"],
        "signature"
    );
}

#[test]
fn a_container_is_not_material_and_a_certificate_is_its_own_kind() {
    use qs_model::Object;
    let mut record = record();
    for site in &mut record.sites {
        site.object = Object::Container;
        site.subject = None;
    }
    assert!(materials(&cyclonedx(&record)).is_empty());
    record.sites[0].object = Object::Certificate;
    let bom = cyclonedx(&record);
    let found = materials(&bom);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0]["cryptoProperties"],
        json!({"assetType": "certificate"})
    );
    // The counts say what stayed in the record.
    assert_eq!(
        value_of(&bom["metadata"], "sites"),
        [record.sites.len().to_string().as_str()]
    );
    assert_eq!(
        value_of(&bom["metadata"], "findings"),
        [record.findings.len().to_string().as_str()]
    );
}
