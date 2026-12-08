//! The size of a database index entry that holds one value.
//!
//! The layout was read in the PostgreSQL 17.0 source on 2026-12-08:
//!
//! - header of 8 bytes: `src/include/access/itup.h:35-51`;
//! - a 1-byte length prefix when prefix and data together are at most 127
//!   bytes, 4 bytes otherwise: `src/include/varatt.h:255-262`;
//! - the whole entry padded to the platform's alignment:
//!   `src/backend/access/common/indextuple.c:162-163`;
//! - a value over `TOAST_INDEX_TARGET` is compressed in place if that
//!   succeeds: `indextuple.c:119-135`, `src/include/access/heaptoast.h:64-68`.
//!
//! That is true of that version built with the default page size on a
//! 64-bit platform. What the examined system runs is not known to the
//! engine, so every finding that uses this says what it assumes.

use crate::grouped;

/// Assumptions behind [`postgres_btree_entry`], for the finding.
pub const POSTGRES_ENTRY_ASSUMPTIONS: &[&str] = &[
    "The database is PostgreSQL built with the default 8,192-byte page on a platform with 8-byte alignment. The limit and the entry layout (8-byte header, 1-byte length prefix for up to 126 bytes of data and 4 bytes above, padded to a multiple of 8) were read in the PostgreSQL 17.0 source; other versions were not read",
    "PostgreSQL tries to compress an indexed value above about 510 bytes and stores it compressed if that saves enough. The entry is counted uncompressed. The hex or raw bytes of a key are not expected to compress, but this was not measured",
    "Only this column is counted; other columns of the same key or index add to the entry",
];

fn prefix(data: u64) -> u64 {
    if data <= 126 {
        1
    } else {
        4
    }
}

/// Bytes of a PostgreSQL b-tree index entry holding one variable-length
/// value of `data` bytes: header, length prefix, data, padded to eight.
pub fn postgres_btree_entry(data: u64) -> u64 {
    (8 + prefix(data) + data).div_ceil(8) * 8
}

/// The same calculation in words.
pub fn postgres_btree_entry_text(data: u64) -> String {
    let raw = 8 + prefix(data) + data;
    let padded = postgres_btree_entry(data);
    let rounding = if raw == padded {
        String::new()
    } else {
        format!(" -> {}", grouped(padded as i64))
    };
    format!(
        "8 + {} + {} = {}{rounding}",
        prefix(data),
        grouped(data as i64),
        grouped(raw as i64)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entries_the_pilot_computed() {
        // Hex text of ML-DSA-44, -65 and -87 public keys.
        assert_eq!(postgres_btree_entry(2624), 2640);
        assert_eq!(postgres_btree_entry(3904), 3920);
        assert_eq!(postgres_btree_entry(5184), 5200);
        // Hex text of a 32-byte key today.
        assert_eq!(postgres_btree_entry(64), 80);
    }

    #[test]
    fn the_length_prefix_changes_at_126_bytes() {
        assert_eq!(postgres_btree_entry(126), 136);
        assert_eq!(postgres_btree_entry(127), 144);
    }

    #[test]
    fn the_calculation_in_words() {
        assert_eq!(
            postgres_btree_entry_text(2624),
            "8 + 4 + 2,624 = 2,636 -> 2,640"
        );
        assert_eq!(postgres_btree_entry_text(3), "8 + 1 + 3 = 12 -> 16");
        assert_eq!(postgres_btree_entry_text(7), "8 + 1 + 7 = 16");
    }
}
