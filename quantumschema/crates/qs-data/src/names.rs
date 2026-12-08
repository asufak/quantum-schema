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

/// The unit of a size limit, if the name says it is one: it must name both
/// a bound (`max`, `limit`) and a measure (`bytes`, `size`, `len`).
pub fn size_limit_unit(name: &str) -> Option<Unit> {
    let words = words(name);
    let has = |options: &[&str]| words.iter().any(|w| options.contains(&w.as_str()));
    if !has(&["max", "maximum", "limit", "cap"]) {
        return None;
    }
    if has(&["bytes", "byte", "size", "kb", "mb"]) {
        Some(Unit::Bytes)
    } else if has(&["len", "length", "chars", "characters"]) {
        Some(Unit::Characters)
    } else {
        None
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
        assert_eq!(size_limit_unit("max_blocking_threads"), None);
        assert_eq!(size_limit_unit("broadcast_buffer"), None);
        assert_eq!(size_limit_unit("event_bytes"), None);
        assert_eq!(size_limit_unit("messages_per_sec"), None);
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
