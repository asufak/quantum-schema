//! Resolves the target algorithms named on the command line.

use qs_data::pq_sizes;
use qs_model::Target;

/// Turns `--target` and `--also` into a [`Target`], using the names as the
/// size table spells them. Unknown names are an error that lists the known
/// ones; nothing is guessed.
pub fn resolve_target(target: &str, also: &[String]) -> Result<Target, String> {
    let table = pq_sizes();
    let canonical = |name: &str| -> Result<String, String> {
        table.find(name).map(|a| a.name.clone()).ok_or_else(|| {
            format!(
                "unknown target {name:?}; known targets: {}",
                table.names().join(", ")
            )
        })
    };
    let algorithm = canonical(target)?;
    let mut others = Vec::new();
    for name in also {
        let name = canonical(name)?;
        if name != algorithm && !others.contains(&name) {
            others.push(name);
        }
    }
    Ok(Target {
        algorithm,
        also: others,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_canonicalised() {
        let t = resolve_target("ml-dsa-44", &["mldsa65".into(), "ML_DSA_87".into()]).unwrap();
        assert_eq!(t.algorithm, "ML-DSA-44");
        assert_eq!(t.also, ["ML-DSA-65", "ML-DSA-87"]);
    }

    #[test]
    fn duplicates_and_the_main_target_are_dropped_from_also() {
        let t = resolve_target(
            "ML-DSA-44",
            &["ml-dsa-44".into(), "ML-DSA-65".into(), "ML-DSA-65".into()],
        )
        .unwrap();
        assert_eq!(t.also, ["ML-DSA-65"]);
    }

    #[test]
    fn unknown_target_lists_the_known_ones() {
        let error = resolve_target("ML-DSA-45", &[]).unwrap_err();
        assert!(error.contains("unknown target") && error.contains("ML-DSA-44"));
    }
}
