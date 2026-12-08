//! The size of an object in an encoding.

use qs_data::{encoded_len, PqAlgorithm};
use qs_model::{Encoding, Object, Unit};

/// A size with the unit it is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub value: u64,
    pub unit: Unit,
}

/// The unit an encoding is counted in: bytes for raw, characters for text.
pub fn unit_of(encoding: Encoding) -> Unit {
    if encoding == Encoding::Raw {
        Unit::Bytes
    } else {
        Unit::Characters
    }
}

/// The size of `bytes` raw bytes in `encoding`. `None` where the encoded
/// length depends on something not given (PEM, DER, Bech32, unknown).
pub fn encoded_size(bytes: u64, encoding: Encoding) -> Option<Size> {
    encoded_len(bytes, encoding).map(|value| Size {
        value,
        unit: unit_of(encoding),
    })
}

/// The size of the target algorithm's object of one kind, encoded.
/// `None` if the algorithm has no such object: a key-encapsulation target
/// has no signature.
pub fn target_size(target: &PqAlgorithm, object: Object, encoding: Encoding) -> Option<Size> {
    encoded_size(target.size_of(object)?, encoding)
}

/// Writes a number with thousands separators, as the reports do.
pub fn grouped(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if value < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A margin with its sign always shown.
pub fn signed(value: i64) -> String {
    if value >= 0 {
        format!("+{}", grouped(value))
    } else {
        grouped(value)
    }
}

/// The word for an encoding in arithmetic text.
pub fn encoding_word(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Raw => "raw bytes",
        Encoding::Hex => "hex",
        Encoding::Base64 => "Base64",
        Encoding::Base64Url => "base64url without padding",
        Encoding::Base32 => "Base32",
        Encoding::Bech32 => "Bech32",
        Encoding::Pem => "PEM",
        Encoding::Der => "DER",
        Encoding::Unknown => "an unknown encoding",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qs_data::pq_sizes;

    #[test]
    fn the_sizes_the_pilot_computed() {
        let target = pq_sizes().find("ML-DSA-44").unwrap();
        let sig = target_size(target, Object::Signature, Encoding::Hex).unwrap();
        assert_eq!((sig.value, sig.unit), (4840, Unit::Characters));
        let key = target_size(target, Object::PublicKey, Encoding::Hex).unwrap();
        assert_eq!(key.value, 2624);
        let raw = target_size(target, Object::PublicKey, Encoding::Raw).unwrap();
        assert_eq!((raw.value, raw.unit), (1312, Unit::Bytes));
    }

    #[test]
    fn a_target_without_the_object_gives_none() {
        let kem = pq_sizes().find("ML-KEM-768").unwrap();
        assert_eq!(target_size(kem, Object::Signature, Encoding::Hex), None);
        let dsa = pq_sizes().find("ML-DSA-44").unwrap();
        assert_eq!(target_size(dsa, Object::Container, Encoding::Hex), None);
    }

    #[test]
    fn an_unknown_encoding_is_not_guessed() {
        let target = pq_sizes().find("ML-DSA-44").unwrap();
        assert_eq!(
            target_size(target, Object::PublicKey, Encoding::Unknown),
            None
        );
    }

    #[test]
    fn numbers_are_grouped_and_margins_signed() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1_048_576), "1,048,576");
        assert_eq!(grouped(-4712), "-4,712");
        assert_eq!(signed(64), "+64");
        assert_eq!(signed(-1216), "-1,216");
        assert_eq!(signed(0), "+0");
    }
}
