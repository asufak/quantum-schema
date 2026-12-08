//! What the system's own parse sites say about an object.
//!
//! A column named `pubkey` does not say how large the key in it is today,
//! or how it is written as text. The parse sites do: if every public key
//! the system parses is a 32-byte key read from hex, that is the best
//! available answer for the column too. Using it is an assumption, since
//! nothing has been traced from the parse to the column, and the finding
//! says so.

use qs_data::known_types;
use qs_model::{Action, Constraint, ConstraintSource, Encoding, Object, Site};

/// The current size and text encoding of one kind of object, as the
/// system's parse sites show them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub object: Object,
    /// Size in bytes today.
    pub bytes: u64,
    /// The text encoding it is parsed from, if every text parse agrees.
    pub text_encoding: Option<Encoding>,
    /// The classical algorithm, from the known-types table.
    pub algorithm: String,
    /// Parse sites this was read from.
    pub sites: Vec<String>,
}

/// The size in bytes a parse site accepts, with the row it comes from.
pub fn parsed_bytes(
    site: &Site,
    constraints: &[Constraint],
) -> Option<&'static qs_data::KnownType> {
    if site.action != Action::Parse {
        return None;
    }
    constraints
        .iter()
        .filter(|c| c.site == site.id && c.source == ConstraintSource::KnownTypesTable)
        .find_map(|c| known_types().by_row_id(c.table_row.as_deref()?))
}

/// One reference per kind of object, where the parse sites agree on its
/// size. Kinds on which they disagree are left out: nothing is picked.
pub fn references(sites: &[Site], constraints: &[Constraint]) -> Vec<Reference> {
    let mut out: Vec<Reference> = Vec::new();
    // Every text encoding seen for the reference at the same index.
    let mut encodings: Vec<Vec<Encoding>> = Vec::new();
    let mut disagree: Vec<Object> = Vec::new();
    for site in sites {
        let Some(row) = parsed_bytes(site, constraints) else {
            continue;
        };
        let index = match out.iter().position(|r| r.object == site.object) {
            Some(index) => index,
            None => {
                out.push(Reference {
                    object: site.object,
                    bytes: row.bytes,
                    text_encoding: None,
                    algorithm: row.algorithm.clone(),
                    sites: Vec::new(),
                });
                encodings.push(Vec::new());
                out.len() - 1
            }
        };
        if out[index].bytes != row.bytes {
            disagree.push(site.object);
        }
        if row.encoding != Encoding::Raw && !encodings[index].contains(&row.encoding) {
            encodings[index].push(row.encoding);
        }
        out[index].sites.push(site.id.clone());
    }
    for (reference, seen) in out.iter_mut().zip(&encodings) {
        // One text encoding, or none that all the text parses share.
        reference.text_encoding = if seen.len() == 1 { Some(seen[0]) } else { None };
    }
    out.retain(|r| !disagree.contains(&r.object));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qs_model::{ConstraintKind, Evidence, Location, Multiplicity, Operator, Unit};

    fn parse_site(id: &str, object: Object) -> Site {
        Site {
            id: id.into(),
            use_id: Some("U-1".into()),
            basis: None,
            object,
            subject: None,
            location: Location {
                file: "f.rs".into(),
                line_start: 1,
                line_end: 1,
                text_sha256: None,
            },
            action: Action::Parse,
            encoding: Encoding::Hex,
            multiplicity: Multiplicity::single(),
            enclosing: None,
            evidence: Evidence::located(),
        }
    }

    fn from_table(id: &str, site: &str, row: &str) -> Constraint {
        Constraint {
            id: id.into(),
            site: site.into(),
            basis: None,
            operator: Operator::Exactly,
            value: 0,
            unit: Unit::Characters,
            kind: ConstraintKind::Fixed,
            source: ConstraintSource::KnownTypesTable,
            location: None,
            table_row: Some(row.into()),
            table_row_verified: Some(false),
            evidence: Evidence::from_table(),
        }
    }

    #[test]
    fn two_agreeing_parses_of_a_key_give_one_reference() {
        let sites = [
            parse_site("S-1", Object::PublicKey),
            parse_site("S-2", Object::PublicKey),
        ];
        let constraints = [
            from_table("C-1", "S-1", "secp256k1/XOnlyPublicKey/from_str"),
            from_table("C-2", "S-2", "secp256k1/XOnlyPublicKey/from_str"),
        ];
        let found = references(&sites, &constraints);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].bytes, found[0].text_encoding),
            (32, Some(Encoding::Hex))
        );
        assert_eq!(found[0].sites, ["S-1", "S-2"]);
    }

    #[test]
    fn a_raw_parse_and_a_text_parse_of_the_same_size_agree() {
        let sites = [
            parse_site("S-1", Object::PublicKey),
            parse_site("S-2", Object::PublicKey),
        ];
        let constraints = [
            from_table("C-1", "S-1", "secp256k1/XOnlyPublicKey/from_slice"),
            from_table("C-2", "S-2", "secp256k1/XOnlyPublicKey/from_str"),
        ];
        let found = references(&sites, &constraints);
        assert_eq!(
            (found[0].bytes, found[0].text_encoding),
            (32, Some(Encoding::Hex))
        );
    }

    #[test]
    fn keys_of_two_sizes_give_no_reference() {
        let sites = [
            parse_site("S-1", Object::PublicKey),
            parse_site("S-2", Object::PublicKey),
        ];
        let constraints = [
            from_table("C-1", "S-1", "secp256k1/XOnlyPublicKey/from_str"),
            from_table("C-2", "S-2", "ed25519_dalek/VerifyingKey/from_bytes"),
        ];
        // Same size here (32 and 32), so they agree; a signature of another
        // size does not.
        assert_eq!(references(&sites, &constraints).len(), 1);
        let sites = [
            parse_site("S-1", Object::Signature),
            parse_site("S-2", Object::Signature),
        ];
        let constraints = [
            from_table("C-1", "S-1", "secp256k1/schnorr::Signature/from_str"),
            from_table("C-2", "S-2", "secp256k1/SecretKey/from_str"),
        ];
        assert!(references(&sites, &constraints).is_empty());
    }

    #[test]
    fn sites_that_are_not_parses_are_ignored() {
        let mut site = parse_site("S-1", Object::PublicKey);
        site.action = Action::Index;
        let constraints = [from_table(
            "C-1",
            "S-1",
            "secp256k1/XOnlyPublicKey/from_str",
        )];
        assert!(references(&[site], &constraints).is_empty());
    }
}
