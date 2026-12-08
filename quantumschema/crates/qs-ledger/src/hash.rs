//! Content hashes for files and for cited lines.

use qs_model::Location;
use sha2::{Digest, Sha256};

/// SHA-256 of `bytes`, as lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Builds a [`Location`] for lines `start..=end` (counted from 1) of a
/// file's contents, with a hash over exactly those lines.
///
/// Lines are split on `\n` and joined with `\n`, so the hash can be
/// recomputed with any tool. Returns `None` if the range is not in the file.
pub fn locate(file: &str, contents: &[u8], start: u32, end: u32) -> Option<Location> {
    if start == 0 || end < start {
        return None;
    }
    let lines: Vec<&[u8]> = contents.split(|b| *b == b'\n').collect();
    if end as usize > lines.len() {
        return None;
    }
    let cited = lines[(start - 1) as usize..end as usize].join(&b'\n');
    Some(Location {
        file: file.to_string(),
        line_start: start,
        line_end: end,
        text_sha256: Some(sha256_hex(&cited)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_digest() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn locate_hashes_only_the_cited_lines() {
        let text = b"one\ntwo\nthree\n";
        let loc = locate("f", text, 2, 2).unwrap();
        assert_eq!(loc.text_sha256.unwrap(), sha256_hex(b"two"));
        let loc = locate("f", text, 1, 2).unwrap();
        assert_eq!(loc.text_sha256.unwrap(), sha256_hex(b"one\ntwo"));
    }

    #[test]
    fn locate_refuses_ranges_outside_the_file() {
        assert!(locate("f", b"one\n", 0, 1).is_none());
        assert!(locate("f", b"one\n", 2, 1).is_none());
        assert!(locate("f", b"one\n", 1, 9).is_none());
    }
}
