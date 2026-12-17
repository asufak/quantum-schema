//! Sizes and sums.
//!
//! Every post-quantum size comes from the table (pqtrace Annex C) and
//! every sum is done here. An assistant names a step and a constraint;
//! it never supplies a new size, a margin or a status (method, stage 6:
//! sizes are taken "from the defining standard or from Annex C, not
//! from memory").

use crate::args::{self, Answer};
use crate::gate::{target_of, Basis};
use crate::method;
use crate::state::Work;
use qs_data::{default_limits, encoded_len, pq_sizes, PqAlgorithm};
use qs_model::{Encoding, Object, Unit};
use serde_json::{json, Map, Value};

/// `1234567` as `1,234,567`.
pub(crate) fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn signed(n: i128) -> String {
    if n < 0 {
        format!("−{}", grouped(n.unsigned_abs() as u64))
    } else {
        grouped(n as u64)
    }
}

fn object_of(word: &str) -> Option<Object> {
    Some(match word {
        "public_key" => Object::PublicKey,
        "private_key" => Object::PrivateKey,
        "signature" => Object::Signature,
        "ciphertext" => Object::Ciphertext,
        "key_share" => Object::KeyShare,
        _ => return None,
    })
}

fn encoding_of(word: &str) -> Encoding {
    match word {
        "raw" => Encoding::Raw,
        "hex" => Encoding::Hex,
        "base64" => Encoding::Base64,
        "base64url" => Encoding::Base64Url,
        "base32" => Encoding::Base32,
        "pem" => Encoding::Pem,
        "der" => Encoding::Der,
        _ => Encoding::Unknown,
    }
}

fn unit_word(unit: Unit) -> &'static str {
    match unit {
        Unit::Bytes => "bytes",
        Unit::Characters => "characters",
        Unit::Bits => "bits",
        Unit::Items => "items",
    }
}

/// One object in one form, counted.
struct Sized {
    /// Everything at the place: the objects and what surrounds them.
    total: u64,
    unit: &'static str,
    arithmetic: String,
}

/// The size of `count` objects of `raw` bytes each in an encoding, with
/// `around` more beside them. `None` where the encoded length depends
/// on something not given.
fn sized(what: &str, raw: u64, encoding: &str, count: u64, around: u64) -> Option<Sized> {
    let encoded = encoded_len(raw, encoding_of(encoding))?;
    let unit = if encoding == "raw" {
        "bytes"
    } else {
        "characters"
    };
    let total = encoded.checked_mul(count)?.checked_add(around)?;
    let mut arithmetic = format!("{what} {} bytes", grouped(raw));
    if encoding != "raw" {
        arithmetic.push_str(&format!(" → {encoding} {} characters", grouped(encoded)));
    }
    if count != 1 {
        arithmetic.push_str(&format!(" × {}", grouped(count)));
    }
    if around != 0 {
        arithmetic.push_str(&format!(" + {} around it", grouped(around)));
    }
    if count != 1 || around != 0 {
        arithmetic.push_str(&format!(" = {} {unit}", grouped(total)));
    }
    Some(Sized {
        total,
        unit,
        arithmetic,
    })
}

/// The same place with the private key kept as its seed, for a scheme
/// that allows it. Beside a finding and never in place of one: whether
/// the implementation and its peers take the seed is a choice to make.
fn as_seed(
    algorithm: &PqAlgorithm,
    object: &str,
    encoding: &str,
    (count, around): (u64, u64),
    limit: Option<&Limit>,
) -> Option<Value> {
    if object != "private_key" {
        return None;
    }
    let what = format!("{} private key as a seed,", algorithm.name);
    let size = sized(&what, algorithm.private_key_seed?, encoding, count, around)?;
    let mut said = json!({ "size": size.total, "unit": size.unit, "arithmetic": size.arithmetic });
    if let Some(limit) = limit {
        let (margin, violated) = against(limit, size.total);
        said["margin"] = json!(margin as i64);
        said["fits"] = json!(!violated);
    }
    Some(said)
}

/// Why the table has no size for this object under this target.
fn no_size(algorithm: &PqAlgorithm, object: &str) -> String {
    match object {
        "certificate" | "certificate_chain" => format!(
            "the size of a {} depends on its contents and its issuer's algorithm; the tables hold keys, signatures and ciphertexts only",
            object.replace('_', " ")
        ),
        "shared_secret" => "a shared secret is not sent or stored as such, and the tables hold no size for it".to_string(),
        _ => format!(
            "{} has no {}: it is a {}",
            algorithm.name,
            object.replace('_', " "),
            match algorithm.kind {
                qs_data::AlgorithmKind::Signature => "signature scheme",
                _ => "key-encapsulation mechanism",
            }
        ),
    }
}

struct Limit {
    operator: String,
    value: u64,
    unit: String,
}

/// The margin, negative when the limit is violated, and whether it is.
fn against(limit: &Limit, total: u64) -> (i128, bool) {
    let (limit_value, total) = (i128::from(limit.value), i128::from(total));
    match limit.operator.as_str() {
        "at_least" => (total - limit_value, total < limit_value),
        "exactly" => (limit_value - total, total != limit_value),
        _ => (limit_value - total, total > limit_value),
    }
}

pub(crate) fn operator_words(operator: &str) -> &'static str {
    match operator {
        "exactly" => "exactly",
        "at_least" => "at least",
        _ => "at most",
    }
}

/// What the server works out for a size finding: the new size at a
/// step against a constraint. Every figure in it is the server's.
pub(crate) fn finding(
    work: &Work,
    use_id: &str,
    fields: &Map<String, Value>,
) -> Result<Value, String> {
    let id = |name: &str| fields.get(name).and_then(Value::as_str).unwrap_or("");
    let state = &work.state;
    let (Some(step), Some(constraint)) = (state.entry(id("step")), state.entry(id("constraint")))
    else {
        return Err("size_finding needs a step and a constraint that stand".to_string());
    };
    if constraint.text("step") != step.id {
        return Err(format!(
            "size_finding: {} is a limit at step {}, not at {}",
            constraint.id,
            constraint.text("step"),
            step.id
        ));
    }
    if !constraint.text("none_found").is_empty() {
        return Err(format!(
            "size_finding: {} says that no limit was found; there is nothing to compare with. If the growth matters in itself, record it as an impact of class I7",
            constraint.id
        ));
    }
    let Some((target, basis)) = target_of(work, use_id) else {
        return Err("size_finding: the use has no target to compute against".to_string());
    };
    let mut assumptions: Vec<String> = Vec::new();
    match basis {
        Basis::Decided => {}
        Basis::Candidate => assumptions.push(format!(
            "The target {target} is the candidate of an Await disposition; the outside body has not set one"
        )),
        Basis::Assumed => assumptions.push(format!(
            "The target {target} is the assistant's working assumption, not a person's disposition"
        )),
    }
    let limit = match constraint.text("default_row") {
        "" => Limit {
            operator: constraint.text("operator").to_string(),
            value: constraint.number("value").unwrap_or(0),
            unit: constraint.text("unit").to_string(),
        },
        row => {
            let Some(row) = default_limits().get(row) else {
                return Err(format!(
                    "size_finding: the default limit {row} is no longer in the table"
                ));
            };
            assumptions.push(format!(
                "The limit is the default {} ({}), not one the system states; it is to be confirmed in the deployed system{}",
                row.id,
                row.place,
                if row.verified { "" } else { ". The row has not been checked against its source by a person" }
            ));
            if !row.hard {
                assumptions.push("Exceeding this default costs performance or changes behaviour; it is not an error".to_string());
            }
            Limit {
                operator: "at_most".to_string(),
                value: row.value,
                unit: unit_word(row.unit).to_string(),
            }
        }
    };
    let (object, encoding) = (step.text("object"), step.text("encoding"));
    let count = step.number("count").unwrap_or(1);
    let around = step.number("around").unwrap_or(0);
    let mut lines: Vec<String> = Vec::new();
    for entry in [Some(step), Some(constraint), state.a_use(use_id)]
        .into_iter()
        .flatten()
    {
        for place in &entry.cites {
            if !lines.contains(&place.display()) {
                lines.push(place.display());
            }
        }
    }
    let limit_said = format!(
        "limit {} {} {}",
        operator_words(&limit.operator),
        grouped(limit.value),
        limit.unit
    );
    let mut computed = json!({
        "target": target,
        "object": object,
        "encoding": encoding,
        "limit": { "operator": limit.operator, "value": limit.value, "unit": limit.unit },
        "lines_to_read": lines,
    });
    if !constraint.text("condition").is_empty() {
        computed["condition"] = json!(constraint.text("condition"));
    }
    let unresolved = |mut computed: Value, missing: String, assumptions: &[String]| {
        computed["result"] = json!("not_computed");
        computed["status"] = json!("Unresolved");
        computed["missing"] = json!(missing);
        computed["assumptions"] = json!(assumptions);
        Ok(computed)
    };
    let Some(algorithm) = pq_sizes().find(&target) else {
        return unresolved(
            computed,
            format!(
                "the server's tables hold no sizes for the target {target}; they hold: {}",
                pq_sizes().names().join(", ")
            ),
            &assumptions,
        );
    };
    if !algorithm.verified {
        assumptions.push(format!(
            "The sizes of {} are from a table row not yet checked against {} by a person",
            algorithm.name, algorithm.standard
        ));
    }
    let Some(raw) = object_of(object).and_then(|object| algorithm.size_of(object)) else {
        return unresolved(computed, no_size(algorithm, object), &assumptions);
    };
    let what = format!("{} {}", algorithm.name, object.replace('_', " "));
    let Some(after) = sized(&what, raw, encoding, count, around) else {
        return unresolved(
            computed,
            format!("the length of the object in the form `{encoding}` depends on headers or structure the step does not give"),
            &assumptions,
        );
    };
    // The limit and the object in one unit.
    let limit = match (limit.unit.as_str(), after.unit) {
        ("bits", "bytes") if limit.value.is_multiple_of(8) => Limit {
            operator: limit.operator,
            value: limit.value / 8,
            unit: "bytes".to_string(),
        },
        ("bits", _) | ("items", _) => {
            return unresolved(
                computed,
                format!("the limit is in {} and the object here is in {}; the two cannot be compared as recorded", limit.unit, after.unit),
                &assumptions,
            );
        }
        ("characters", "bytes") => {
            assumptions.push("The limit is in characters and the object is raw bytes here: one character per byte is assumed, which holds only if the bytes are stored as they are".to_string());
            limit
        }
        _ => limit,
    };
    let (margin, violated) = against(&limit, after.total);
    let before = step.number("size_today").and_then(|today| {
        sized(
            &format!("today's {}", object.replace('_', " ")),
            today,
            encoding,
            count,
            around,
        )
    });
    computed["size_after"] = json!(after.total);
    computed["unit"] = json!(after.unit);
    computed["size_before"] = match &before {
        Some(before) => json!(before.total),
        None => Value::Null,
    };
    computed["size_before_is"] = json!(match &before {
        Some(_) => "the assistant's statement of today's size, with the same encoding and count",
        None => "not stated",
    });
    computed["margin"] = json!(margin as i64);
    computed["result"] = json!(if violated { "violated" } else { "fits" });
    computed["arithmetic"] = json!(format!(
        "{}; {limit_said}; margin {}",
        after.arithmetic,
        signed(margin)
    ));
    computed["status"] = json!(match (violated, assumptions.is_empty()) {
        (true, true) => "Provisional",
        (true, false) => "Conditional",
        (false, true) => "No impact found (provisional)",
        (false, false) => "No impact found (conditional)",
    });
    computed["assumptions"] = json!(assumptions);
    if let Some(seed) = as_seed(algorithm, object, encoding, (count, around), Some(&limit)) {
        computed["as_seed"] = seed;
    }
    Ok(computed)
}

/// The tables, or one size worked out.
pub fn sizes(arguments: &Map<String, Value>) -> Answer {
    args::check_names(
        "sizes",
        &["target", "object", "encoding", "count", "around", "limit"],
        &[],
        arguments,
    )?;
    let Some(target) = args::text(arguments, "target")? else {
        let targets: Vec<Value> = pq_sizes()
            .algorithms
            .iter()
            .map(|a| {
                json!({
                    "target": a.name, "standard": a.standard,
                    "public_key": a.public_key, "private_key": a.private_key,
                    "private_key_as_seed": a.private_key_seed,
                    "signature": a.signature, "ciphertext": a.ciphertext,
                    "checked_against_the_standard": a.verified,
                })
            })
            .collect();
        let limits: Vec<Value> = default_limits()
            .limits
            .iter()
            .map(|l| {
                json!({
                    "default_row": l.id, "place": l.place, "value": l.value, "unit": unit_word(l.unit),
                    "exceeding_is_an_error": l.hard, "note": l.note, "checked_against_its_source": l.verified,
                })
            })
            .collect();
        return Ok(json!({
            "sizes_in": "bytes, before any encoding",
            "targets": targets,
            "default_limits": limits,
            "note": "Give target and object for one size in an encoding. A finding that rests on a default limit, or on a row not yet checked, is Conditional.",
        }));
    };
    let Some(algorithm) = pq_sizes().find(target) else {
        return Err(format!(
            "the tables hold no sizes for {target}; they hold: {}",
            pq_sizes().names().join(", ")
        ));
    };
    let Some(object) = args::text(arguments, "object")? else {
        return Err("sizes needs object with target".to_string());
    };
    if !method::OBJECTS.contains(&object) {
        return Err(format!(
            "object must be one of: {}; got {object}",
            method::OBJECTS.join(", ")
        ));
    }
    let encoding = args::text(arguments, "encoding")?.unwrap_or("raw");
    if !method::ENCODINGS.contains(&encoding) {
        return Err(format!(
            "encoding must be one of: {}; got {encoding}",
            method::ENCODINGS.join(", ")
        ));
    }
    let count = args::number(arguments, "count")?.unwrap_or(1);
    let around = args::number(arguments, "around")?.unwrap_or(0);
    let Some(raw) = object_of(object).and_then(|object| algorithm.size_of(object)) else {
        return Err(no_size(algorithm, object));
    };
    let what = format!("{} {}", algorithm.name, object.replace('_', " "));
    let Some(size) = sized(&what, raw, encoding, count, around) else {
        return Err(format!("the length in the form `{encoding}` depends on headers or structure; it cannot be computed from the size alone"));
    };
    let mut said = json!({
        "target": algorithm.name,
        "standard": algorithm.standard,
        "size": size.total,
        "unit": size.unit,
        "arithmetic": size.arithmetic,
        "checked_against_the_standard": algorithm.verified,
    });
    let limit = args::number(arguments, "limit")?.map(|value| Limit {
        operator: "at_most".to_string(),
        value,
        unit: size.unit.to_string(),
    });
    if let Some(seed) = as_seed(algorithm, object, encoding, (count, around), limit.as_ref()) {
        said["as_seed"] = seed;
    }
    if let Some(limit) = &limit {
        let (margin, violated) = against(limit, size.total);
        said["margin"] = json!(margin as i64);
        said["fits"] = json!(!violated);
        said["note"] = json!("This is a sum, not a finding. A finding is recorded with size_finding from a step and a constraint that cite the system.");
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_grouped_and_a_negative_margin_has_a_true_minus() {
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1234567), "1,234,567");
        assert_eq!(signed(-2835), "−2,835");
    }

    #[test]
    fn a_margin_is_negative_when_the_limit_is_violated() {
        let limit = |operator: &str| Limit {
            operator: operator.to_string(),
            value: 64,
            unit: "bytes".to_string(),
        };
        assert_eq!(against(&limit("at_most"), 2420), (-2356, true));
        assert_eq!(against(&limit("at_most"), 64), (0, false));
        assert_eq!(against(&limit("exactly"), 2420), (-2356, true));
        assert_eq!(against(&limit("exactly"), 32), (32, true));
        assert_eq!(against(&limit("at_least"), 32), (-32, true));
        assert_eq!(against(&limit("at_least"), 2420), (2356, false));
    }
}
