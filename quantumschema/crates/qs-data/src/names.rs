//! What a name suggests.
//!
//! Without tracing, the engine can tie some things to cryptography only by
//! what they are called: a column `pubkey`, a setting `max_event_bytes`.
//! A site recorded on that basis says so, and anything concluded from it
//! is an assumption.

use qs_model::{Object, Unit};

/// Splits `max_event_bytes`, `MAX_BODY_SIZE`, `maxEventBytes` and
/// `pub-key` into lower-case words.
pub fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for c in name.chars() {
        if !c.is_ascii_alphanumeric() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            previous_lower = false;
            continue;
        }
        if c.is_ascii_uppercase() && previous_lower && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        previous_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
        current.push(c.to_ascii_lowercase());
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Things whose "size" is how many there are: `db_pool_max_size` is a
/// number of connections.
const COUNTED: &[&str] = &[
    "pool",
    "connections",
    "connection",
    "conns",
    "workers",
    "threads",
    "queue",
    "channel",
    "backlog",
    "batch",
    "concurrency",
    "retries",
];

/// The unit of a size limit, if the name says it is one: it must name both
/// a bound (`max`, `limit`) and a measure (`bytes`, `size`, `len`).
pub fn size_limit_unit(name: &str) -> Option<Unit> {
    let words = words(name);
    let has = |options: &[&str]| words.iter().any(|w| options.contains(&w.as_str()));
    if !has(&["max", "maximum", "limit", "cap"]) {
        return None;
    }
    if has(&["bytes", "byte"]) || size_multiple(name).is_some() {
        Some(Unit::Bytes)
    } else if has(&["size"]) {
        // "size" alone says how big, not in what. Of a pool or a queue it
        // is a number of things, and a number of things is not recorded
        // as bytes.
        (!has(COUNTED)).then_some(Unit::Bytes)
    } else if has(&["len", "length", "chars", "characters"]) {
        Some(Unit::Characters)
    } else {
        None
    }
}

/// A multiple of bytes that a name states: `upload_limit_mb` is in
/// megabytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeMultiple {
    /// The unit as a word, for the report.
    pub word: &'static str,
    /// Bytes to the unit, by the reading used.
    pub factor: u64,
    /// The other reading of the same abbreviation, if there is one: `mb`
    /// is 1,000,000 bytes to some and 1,048,576 to others.
    pub other_reading: Option<u64>,
}

/// The multiple a name states, if any. Where an abbreviation has a
/// decimal and a binary reading, the decimal one is used: it is the
/// smaller, so a capacity computed under the limit is not overstated.
pub fn size_multiple(name: &str) -> Option<SizeMultiple> {
    let words = words(name);
    let multiple = |word, factor, other_reading| SizeMultiple {
        word,
        factor,
        other_reading,
    };
    words.iter().find_map(|w| {
        Some(match w.as_str() {
            "kb" | "kilobytes" => multiple("kilobytes", 1_000, Some(1 << 10)),
            "mb" | "megabytes" => multiple("megabytes", 1_000_000, Some(1 << 20)),
            "gb" | "gigabytes" => multiple("gigabytes", 1_000_000_000, Some(1 << 30)),
            "kib" | "kibibytes" => multiple("kibibytes", 1 << 10, None),
            "mib" | "mebibytes" => multiple("mebibytes", 1 << 20, None),
            "gib" | "gibibytes" => multiple("gibibytes", 1 << 30, None),
            _ => return None,
        })
    })
}

impl SizeMultiple {
    /// The value in bytes, and a sentence on how it was read. `None` if
    /// the product does not fit.
    pub fn bytes(&self, value: u64) -> Option<(u64, String)> {
        let bytes = value.checked_mul(self.factor)?;
        let mut note = format!(
            "Its name gives the unit as {}: {value} is counted as {bytes} bytes",
            self.word
        );
        if let Some(other) = self.other_reading.and_then(|f| value.checked_mul(f)) {
            note.push_str(&format!(
                ", the smaller of two readings; by the other it is {other} bytes"
            ));
        }
        Some((bytes, note))
    }
}

/// The cryptographic object a name suggests, if any.
pub fn object_named(name: &str) -> Option<Object> {
    let words = words(name);
    let has = |w: &str| words.iter().any(|x| x == w);
    let pair = |a: &str, b: &str| words.windows(2).any(|p| p[0] == a && p[1] == b);
    if has("privkey")
        || has("seckey")
        || has("nsec")
        || pair("private", "key")
        || pair("secret", "key")
        || pair("priv", "key")
    {
        Some(Object::PrivateKey)
    } else if has("pubkey")
        || has("publickey")
        || has("npub")
        || pair("pub", "key")
        || pair("public", "key")
    {
        Some(Object::PublicKey)
    } else if has("sig") || has("signature") || has("sigs") || has("signatures") {
        Some(Object::Signature)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_split_into_words() {
        assert_eq!(words("max_event_bytes"), ["max", "event", "bytes"]);
        assert_eq!(
            words("MAX_ALLOWED_RESPONSE_SIZE"),
            ["max", "allowed", "response", "size"]
        );
        assert_eq!(words("maxEventBytes"), ["max", "event", "bytes"]);
        assert_eq!(words("pub-key"), ["pub", "key"]);
    }

    #[test]
    fn size_limits_need_a_bound_and_a_measure() {
        assert_eq!(size_limit_unit("max_event_bytes"), Some(Unit::Bytes));
        assert_eq!(
            size_limit_unit("MAX_ALLOWED_RESPONSE_SIZE"),
            Some(Unit::Bytes)
        );
        assert_eq!(size_limit_unit("max_ws_frame_bytes"), Some(Unit::Bytes));
        assert_eq!(size_limit_unit("max_name_len"), Some(Unit::Characters));
        assert_eq!(size_limit_unit("upload_limit_mb"), Some(Unit::Bytes));
        assert_eq!(size_limit_unit("max_blocking_threads"), None);
        // The size of a pool or a queue is a number of things.
        assert_eq!(size_limit_unit("db_pool_max_size"), None);
        assert_eq!(size_limit_unit("redis_pool_max_size"), None);
        assert_eq!(size_limit_unit("MAX_QUEUE_SIZE"), None);
        assert_eq!(size_limit_unit("max_batch_size"), None);
        // Stated in bytes, it is bytes whatever it is the size of.
        assert_eq!(size_limit_unit("max_queue_bytes"), Some(Unit::Bytes));
        assert_eq!(size_limit_unit("pool_limit_mb"), Some(Unit::Bytes));
        assert_eq!(size_limit_unit("MAX_METADATA_SIZE"), Some(Unit::Bytes));
        assert_eq!(size_limit_unit("broadcast_buffer"), None);
        assert_eq!(size_limit_unit("event_bytes"), None);
        assert_eq!(size_limit_unit("messages_per_sec"), None);
    }

    #[test]
    fn a_name_can_state_a_multiple_of_bytes() {
        let megabytes = size_multiple("upload_limit_mb").unwrap();
        let (bytes, note) = megabytes.bytes(10).unwrap();
        assert_eq!(bytes, 10_000_000);
        assert_eq!(
            note,
            "Its name gives the unit as megabytes: 10 is counted as 10000000 bytes, the smaller of two readings; by the other it is 10485760 bytes"
        );
        let exact = size_multiple("MAX_BODY_KIB").unwrap();
        assert_eq!(exact.bytes(4).unwrap().0, 4_096);
        assert!(!exact.bytes(4).unwrap().1.contains("readings"));
        assert_eq!(size_multiple("maxUploadGb").unwrap().factor, 1_000_000_000);
        // No multiple: plain bytes, a length, or a word that only looks like one.
        for name in ["max_event_bytes", "max_name_len", "limit_mbox", "kbd_limit"] {
            assert_eq!(size_multiple(name), None, "{name}");
        }
        // A product that does not fit is not a number to record.
        assert!(megabytes.bytes(u64::MAX).is_none());
    }

    #[test]
    fn names_that_suggest_an_object() {
        assert_eq!(object_named("pubkey"), Some(Object::PublicKey));
        assert_eq!(object_named("pub_key"), Some(Object::PublicKey));
        assert_eq!(
            object_named("delegator_public_key"),
            Some(Object::PublicKey)
        );
        assert_eq!(object_named("sig"), Some(Object::Signature));
        assert_eq!(object_named("eventSignature"), Some(Object::Signature));
        assert_eq!(object_named("secret_key"), Some(Object::PrivateKey));
    }

    #[test]
    fn similar_names_that_do_not() {
        for name in [
            "design",
            "signal",
            "key",
            "public",
            "author",
            "primary_key",
            "sigma",
            "api_key",
        ] {
            assert_eq!(object_named(name), None, "{name}");
        }
    }
}
