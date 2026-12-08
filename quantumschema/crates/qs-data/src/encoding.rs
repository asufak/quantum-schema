//! How many characters an object takes once encoded as text.

use qs_model::Encoding;

/// Encoded length of `bytes` raw bytes.
///
/// Returns `None` where the length depends on something the caller has not
/// given: a prefix (Bech32), headers and line breaks (PEM), or structure
/// (DER).
pub fn encoded_len(bytes: u64, encoding: Encoding) -> Option<u64> {
    match encoding {
        Encoding::Raw => Some(bytes),
        Encoding::Hex => Some(bytes * 2),
        // Four characters for every three bytes, rounded up, with padding.
        Encoding::Base64 => Some(bytes.div_ceil(3) * 4),
        // The same without padding: four characters for every three
        // bytes, and two or three for a remainder of one or two.
        Encoding::Base64Url => Some((bytes * 4).div_ceil(3)),
        // Eight characters for every five bytes, rounded up, with padding.
        Encoding::Base32 => Some(bytes.div_ceil(5) * 8),
        Encoding::Bech32 | Encoding::Pem | Encoding::Der | Encoding::Unknown => None,
    }
}

/// Length of a Bech32 string: prefix, the separator `1`, the data in
/// five-bit groups, and a six-character checksum.
pub fn bech32_len(bytes: u64, prefix_len: u64) -> u64 {
    prefix_len + 1 + (bytes * 8).div_ceil(5) + 6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_doubles() {
        assert_eq!(encoded_len(32, Encoding::Hex), Some(64));
        assert_eq!(encoded_len(2420, Encoding::Hex), Some(4840));
    }

    #[test]
    fn base64_matches_annex_b() {
        for (bytes, chars) in [
            (32, 44),
            (64, 88),
            (65, 88),
            (91, 124),
            (256, 344),
            (512, 684),
        ] {
            assert_eq!(
                encoded_len(bytes, Encoding::Base64),
                Some(chars),
                "{bytes} bytes"
            );
        }
    }

    #[test]
    fn bech32_matches_the_pilot() {
        // A 32-byte key with the prefix "npub" is 63 characters.
        assert_eq!(bech32_len(32, 4), 63);
        assert_eq!(bech32_len(1312, 4), 2111);
    }

    #[test]
    fn structure_dependent_encodings_are_not_guessed() {
        assert_eq!(encoded_len(32, Encoding::Pem), None);
        assert_eq!(encoded_len(32, Encoding::Unknown), None);
    }

    /// The signature sizes of FIPS 204 as they stand in a JWS: without
    /// padding a length that is not a multiple of three comes out one or
    /// two characters shorter than padded Base64.
    #[test]
    fn base64url_has_no_padding() {
        for (bytes, characters) in [
            (0, 0),
            (1, 2),
            (2, 3),
            (3, 4),
            (32, 43),
            (64, 86),
            (2_420, 3_227),
            (3_309, 4_412),
            (4_627, 6_170),
        ] {
            assert_eq!(
                encoded_len(bytes, Encoding::Base64Url),
                Some(characters),
                "{bytes}"
            );
        }
        assert_eq!(encoded_len(2_420, Encoding::Base64), Some(3_228));
    }
}
