//! Tracing: which size limit bounds a signed token.
//!
//! A token such as a JWS in compact form is one string: parts joined by a
//! separator, the last of them a signature. Code that receives one checks
//! the length of the whole string, and nothing at that line says that a
//! signature is inside. The protocol table says what the form is. The
//! engine recognises it when one function
//!
//! 1. compares the length of a value with a limit (`token.len() > max`),
//! 2. splits the same value at the form's separator (`token.split('.')`),
//! 3. and a name there says what the value is: the function, its type,
//!    the value's own name or type, or a type parsed in the function.
//!
//! The third condition is there because host names, versions and file
//! names are split on dots too. The limit must be named in the check
//! itself, by a name under which the engine found a limit; a limit passed
//! in as a parameter is not followed here and is recorded as a stop.
//!
//! What is taken on trust, and said in the basis: that the comparison
//! leads to the value being refused.

use crate::fields::system_functions;
use crate::{setting_key, Inventory, Sources};
use qs_data::{protocols, TokenForm};
use qs_model::{
    Action, BoundedBy, Constraint, Evidence, Multiplicity, Object, Operator, Site, StopReason,
};
use qs_rust::{Function, Origin};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokenSummary {
    /// Values recognised as a token of the protocol table.
    pub found: u64,
    /// Limits tied to one.
    pub limits_tied: u64,
}

/// The name in the function that says the split value is this form.
fn named(form: &TokenForm, function: &Function, subject: &Origin) -> Option<(String, String)> {
    let mut names: Vec<(&str, String)> = Vec::new();
    if let Origin::Param(index) = subject {
        if let Some((name, type_name)) = function.params.get(*index) {
            names.push(("the value", name.clone()));
            if let Some(type_name) = type_name {
                names.push(("the value's type", type_name.clone()));
            }
        }
    }
    if let Origin::Field { owner, name } = subject {
        names.push(("the field", format!("{owner}.{name}")));
    }
    names.push(("the function", function.name.clone()));
    if let Some(self_type) = &function.self_type {
        names.push(("the function's type", self_type.clone()));
    }
    for parsed in &function.parsed_as {
        names.push(("a type parsed in the function", parsed.type_name.clone()));
    }
    names
        .into_iter()
        .find(|(_, name)| form.named_in(name).is_some())
        .map(|(what, name)| (what.to_string(), name))
}

/// Finds tokens under a length limit and ties the limit to the object
/// inside them.
pub fn detect_tokens(sources: &Sources, inventory: &mut Inventory) -> TokenSummary {
    let mut summary = TokenSummary::default();
    let functions = system_functions(sources);
    for form in &protocols().tokens {
        for (path, function) in &functions {
            for split in function
                .splits
                .iter()
                .filter(|s| s.separator == form.separator)
            {
                let Some(check) = function
                    .length_checks
                    .iter()
                    .find(|c| c.subject == split.subject)
                else {
                    continue;
                };
                let Some((what, name)) = named(form, function, &split.subject) else {
                    continue;
                };
                let Some(location) = sources.locate(path, check.line, check.line) else {
                    continue;
                };
                summary.found += 1;
                // By its name, or as a field of a type the function names.
                let limit_name = match &check.limit {
                    Origin::Named(name) | Origin::Field { name, .. } => Some(name),
                    _ => None,
                };
                let Some(limit_name) = limit_name else {
                    inventory.add_stop(
                        StopReason::NotAttempted,
                        Some(location),
                        format!(
                            "The length of a {} is checked here ({what} is named {name}; it is split on '{}' at line {}), but the limit is not named in the check: where it comes from was not followed, and the {} inside was not measured against it",
                            form.name,
                            form.separator,
                            split.line,
                            object_word(form.object)
                        ),
                    );
                    continue;
                };
                let limits: Vec<String> = inventory
                    .sites
                    .iter()
                    .filter(|s| {
                        s.object == Object::Container
                            && s.subject
                                .as_deref()
                                .is_some_and(|n| setting_key(n) == setting_key(limit_name))
                    })
                    .map(|s| s.id.clone())
                    .collect();
                let originals: Vec<Constraint> = inventory
                    .constraints
                    .iter()
                    .filter(|c| {
                        limits.contains(&c.site)
                            && c.basis.is_none()
                            && c.operator == Operator::AtMost
                    })
                    .cloned()
                    .collect();
                if originals.is_empty() {
                    inventory.add_stop(
                        StopReason::NotAttempted,
                        Some(location),
                        format!(
                            "The length of a {} is checked here against {limit_name}, but no limit was found under that name: the {} inside was not measured",
                            form.name,
                            object_word(form.object)
                        ),
                    );
                    continue;
                }
                let site = inventory.add_site(Site {
                    id: String::new(),
                    use_id: None,
                    basis: Some(format!(
                        "Protocol table: a {} is {} parts joined by '{}', and part {} is the {} (row {}, {}). In {} the length of a value is compared with {limit_name} at line {} and the same value is split on '{}' at line {}; {what} is named {name}. That the comparison leads to the value being refused is taken on trust{}",
                        form.name,
                        form.parts,
                        form.separator,
                        form.object_part + 1,
                        object_word(form.object),
                        form.id,
                        if form.verified { "read in its source" } else { "not verified" },
                        function.name,
                        check.line,
                        form.separator,
                        split.line,
                        form.longer.as_ref().map_or(String::new(), |l| format!(". {l}"))
                    )),
                    object: form.object,
                    subject: None,
                    location,
                    action: Action::Validate,
                    encoding: form.encoding,
                    multiplicity: Multiplicity {
                        per_item: 1,
                        collection: None,
                        overhead_per_entry: Some(form.separators()),
                        bounded_by: BoundedBy::Single,
                    },
                    enclosing: Some(format!("a {} under {limit_name}", form.name)),
                    today: None,
                    route: None,
                    evidence: Evidence::located(),
                });
                for original in originals {
                    let place = original
                        .location
                        .as_ref()
                        .map_or(String::new(), |l| l.display());
                    inventory.add_constraint(Constraint {
                        id: String::new(),
                        site: site.clone(),
                        basis: Some(format!(
                            "The limit {limit_name} ({}, {place}) is the one the value's length is compared with at {path}:{} (as `length {} limit`)",
                            original.site, check.line, check.operator
                        )),
                        ..original
                    });
                    summary.limits_tied += 1;
                }
            }
        }
    }
    summary
}

fn object_word(object: Object) -> &'static str {
    match object {
        Object::Signature => "signature",
        Object::PublicKey => "public key",
        _ => "cryptographic object",
    }
}
