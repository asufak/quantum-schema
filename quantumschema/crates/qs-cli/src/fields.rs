//! Tracing, first step: which fields of the system's own types hold a key
//! or a signature.
//!
//! Two ways a field is tied to an object:
//!
//! 1. **It is what a library parse reads.** `XOnlyPublicKey::from_str(
//!    &self.pubkey)` inside `impl Event` makes `Event.pubkey` a public key
//!    in the encoding that parse accepts.
//! 2. **It is compared with such a field**, in one function or through
//!    direct calls between the system's own functions. A filter's list of
//!    authors that is matched against `Event.pubkey` holds public keys, or
//!    parts of them.
//!
//! A field tied to an object is then followed to where the same function
//! text puts it to use: as a parameter of a database query, in a log
//! line, or in formatted text. Which column a query parameter goes to is
//! not worked out.
//!
//! A method that takes nothing but `self` and hands out a field is read as
//! that field wherever it is called on a value whose type is written.
//!
//! The second is one step only: a field compared with a field that was
//! itself found by comparison is not taken further. Calls are resolved by
//! name; a name that two functions share is not followed. See
//! `qs_rust::Function` for what is and is not read inside a function.

use crate::{Inventory, Sources};
use qs_model::{Action, BoundedBy, Encoding, Evidence, Multiplicity, Object, Site};
use qs_rust::{Function, Origin, StructDef, UseKind};
use std::collections::{BTreeMap, BTreeSet};

/// Counts for the coverage statement.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FieldSummary {
    /// Fields a library parse reads.
    pub parsed: u64,
    /// Fields tied to an object by a comparison.
    pub compared: u64,
    /// Calls not followed because two functions share the name.
    pub ambiguous_calls: u64,
    /// Places where such a field is bound to a query, logged or formatted.
    pub used: u64,
    /// Of those, the query parameters whose column was worked out.
    pub placed: Vec<PlacedValue>,
}

/// A traced value bound to a query parameter that goes to a known column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedValue {
    /// The site recorded for the parameter.
    pub site: String,
    /// The file the query is in.
    pub path: String,
    pub line: u32,
    pub table: String,
    pub column: String,
    /// Written to the column, as opposed to compared with it.
    pub written: bool,
}

/// A type's name and a field's name.
type FieldName = (String, String);

/// Something known about values inside one function.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Fact {
    a: Origin,
    /// The other side of a comparison; `None` when `a` is what a parse
    /// site reads.
    b: Option<Origin>,
    /// Index of the parse site, for a parse.
    site: Option<usize>,
    /// How the comparison is made, and where: file and line.
    how: String,
    at: (String, u32),
    /// The calls the fact was carried up through, innermost first.
    via: Vec<(String, u32)>,
}

impl Fact {
    fn key(&self) -> (Origin, Option<Origin>, Option<usize>) {
        (self.a.clone(), self.b.clone(), self.site)
    }
}

fn substitute(origin: &Origin, arguments: &[Option<Origin>]) -> Option<Origin> {
    match origin {
        Origin::Param(index) => arguments.get(*index)?.clone(),
        field => Some(field.clone()),
    }
}

fn is_param(origin: &Origin) -> bool {
    matches!(origin, Origin::Param(_))
}

fn object_word(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "a public key",
        Object::PrivateKey => "a private key",
        Object::Signature => "a signature",
        _ => "a cryptographic object",
    }
}

fn plural(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "public keys",
        Object::PrivateKey => "private keys",
        Object::Signature => "signatures",
        _ => "cryptographic objects",
    }
}

/// The system's own functions with the file each is in, test code left
/// out. A call to a method that hands out a field reads as that field.
pub(crate) fn system_functions(sources: &Sources) -> Vec<(&str, Function)> {
    let getters = {
        let first: Vec<Function> = sources
            .files
            .values()
            .flat_map(|file| file.parsed.functions())
            .collect();
        qs_rust::getters(first.iter())
    };
    let mut functions = Vec::new();
    for (path, file) in &sources.files {
        for function in file.parsed.functions_with(&getters) {
            if !sources.is_test_code(path, function.line) {
                functions.push((path.as_str(), function));
            }
        }
    }
    functions
}

/// Which function a call means: a method of the same type, or the one
/// free function of that name (the one in the same file, if several).
/// `Err` when the name is shared and nothing settles it.
pub(crate) fn callee_of(
    functions: &[(&str, Function)],
    caller: usize,
    name: &str,
    on_self: bool,
) -> Result<Option<usize>, ()> {
    let (caller_path, caller_fn) = &functions[caller];
    let named: Vec<usize> = functions
        .iter()
        .enumerate()
        .filter(|(_, (_, f))| {
            f.name == name
                && if on_self {
                    f.self_type.is_some() && f.self_type == caller_fn.self_type
                } else {
                    f.self_type.is_none()
                }
        })
        .map(|(index, _)| index)
        .collect();
    let same_file: Vec<usize> = named
        .iter()
        .copied()
        .filter(|i| functions[*i].0 == *caller_path)
        .collect();
    match (named.as_slice(), same_file.as_slice()) {
        ([], _) => Ok(None),
        ([one], _) | (_, [one]) => Ok(Some(*one)),
        _ => Err(()),
    }
}

/// Records a site for every field tied to a key or signature.
pub fn detect_field_sites(sources: &Sources, inventory: &mut Inventory) -> FieldSummary {
    let mut summary = FieldSummary::default();

    // The system's own functions and structs, test code left out.
    let functions = system_functions(sources);
    let mut structs: BTreeMap<String, Vec<(&str, StructDef)>> = BTreeMap::new();
    for (path, file) in &sources.files {
        for definition in file.parsed.structs() {
            if !sources.is_test_code(path, definition.line) {
                structs
                    .entry(definition.name.clone())
                    .or_default()
                    .push((path, definition));
            }
        }
    }

    // What each function says by itself.
    let mut facts: Vec<Vec<Fact>> = vec![Vec::new(); functions.len()];
    for (index, (path, function)) in functions.iter().enumerate() {
        for compared in &function.compared {
            facts[index].push(Fact {
                a: compared.left.clone(),
                b: Some(compared.right.clone()),
                site: None,
                how: compared.how.clone(),
                at: (path.to_string(), compared.line),
                via: Vec::new(),
            });
        }
        for (site_index, site) in inventory.sites.iter().enumerate() {
            let (Action::Parse, Some(subject)) = (site.action, &site.subject) else {
                continue;
            };
            let here = site.location.file == *path
                && function.line <= site.location.line_start
                && site.location.line_end <= function.line_end;
            if !here {
                continue;
            }
            let read = function.passed.iter().find(|p| {
                &p.written == subject
                    && site.location.line_start <= p.line
                    && p.line <= site.location.line_end
            });
            if let Some(read) = read {
                facts[index].push(Fact {
                    a: read.origin.clone(),
                    b: None,
                    site: Some(site_index),
                    how: "parsed".to_string(),
                    at: (path.to_string(), site.location.line_start),
                    via: Vec::new(),
                });
            }
        }
    }

    let callee_of =
        |caller: usize, name: &str, on_self: bool| callee_of(&functions, caller, name, on_self);

    // Carry facts about parameters up to the callers, a few levels.
    let mut ambiguous: BTreeSet<(usize, String)> = BTreeSet::new();
    for _ in 0..4 {
        let mut added = false;
        for caller in 0..functions.len() {
            for call in &functions[caller].1.calls {
                let callee = match callee_of(caller, &call.callee, call.on_self) {
                    Ok(Some(callee)) => callee,
                    Ok(None) => continue,
                    Err(()) => {
                        ambiguous.insert((caller, call.callee.clone()));
                        continue;
                    }
                };
                if callee == caller {
                    continue;
                }
                let lifted: Vec<Fact> = facts[callee]
                    .iter()
                    .filter(|f| is_param(&f.a) || f.b.as_ref().is_some_and(is_param))
                    .filter_map(|fact| {
                        let a = substitute(&fact.a, &call.arguments)?;
                        let b = match &fact.b {
                            Some(b) => Some(substitute(b, &call.arguments)?),
                            None => None,
                        };
                        let mut via = fact.via.clone();
                        via.push((functions[caller].0.to_string(), call.line));
                        Some(Fact {
                            a,
                            b,
                            via,
                            ..fact.clone()
                        })
                    })
                    .collect();
                for fact in lifted {
                    if fact.b.as_ref() != Some(&fact.a)
                        && !facts[caller].iter().any(|f| f.key() == fact.key())
                    {
                        facts[caller].push(fact);
                        added = true;
                    }
                }
            }
        }
        if !added {
            break;
        }
    }
    summary.ambiguous_calls = ambiguous.len() as u64;

    let mut all: Vec<&Fact> = facts.iter().flatten().collect();
    all.sort();

    // Fields a parse reads: (owner, name) -> index of the parse site.
    let mut parsed: BTreeMap<FieldName, usize> = BTreeMap::new();
    for fact in &all {
        if let (Origin::Field { owner, name }, None, Some(site)) = (&fact.a, &fact.b, fact.site) {
            parsed.entry((owner.clone(), name.clone())).or_insert(site);
        }
    }
    // Fields compared with one of those.
    let mut compared: BTreeMap<FieldName, (&Fact, FieldName)> = BTreeMap::new();
    for fact in &all {
        let (
            Origin::Field {
                owner: ao,
                name: an,
            },
            Some(Origin::Field {
                owner: bo,
                name: bn,
            }),
        ) = (&fact.a, &fact.b)
        else {
            continue;
        };
        let (a, b) = ((ao.clone(), an.clone()), (bo.clone(), bn.clone()));
        let (other, known) = match (parsed.contains_key(&a), parsed.contains_key(&b)) {
            (true, false) => (b, a),
            (false, true) => (a, b),
            _ => continue,
        };
        compared.entry(other).or_insert((fact, known));
    }

    // One definition per name, or the field has no line to cite.
    let definition = |owner: &str, name: &str| {
        let [(path, definition)] = structs.get(owner)?.as_slice() else {
            return None;
        };
        let field = definition.field(name)?;
        Some((*path, field.line, field.list_depth))
    };
    let multiplicity = |path: &str, name: &str, list_depth: u8| {
        if list_depth == 0 {
            return (Multiplicity::single(), "");
        }
        // Lists of the system's types usually travel as JSON. Where the
        // file names serde's Deserialize, an entry of a list of strings
        // is taken to cost two quotes and a comma.
        let json = sources
            .files
            .get(path)
            .is_some_and(|file| String::from_utf8_lossy(&file.bytes).contains("Deserialize"));
        (
            Multiplicity {
                per_item: 1,
                collection: Some(name.to_string()),
                overhead_per_entry: json.then_some(3),
                bounded_by: BoundedBy::Unknown,
            },
            if json {
                " The field is a list. Its entries are taken to travel as JSON strings: two quotes and a comma each."
            } else {
                " The field is a list. How its entries are written out was not established."
            },
        )
    };

    // Every field tied to an object, with the parse site it rests on.
    let mut carriers: BTreeMap<FieldName, usize> = parsed.clone();
    for (field, (_, known)) in &compared {
        carriers.insert(field.clone(), parsed[known]);
    }

    for ((owner, name), site_index) in &parsed {
        let Some((path, line, list_depth)) = definition(owner, name) else {
            continue;
        };
        let Some(location) = sources.locate(path, line, line) else {
            continue;
        };
        let parse = inventory.sites[*site_index].clone();
        let (multiplicity, list_note) = multiplicity(path, name, list_depth);
        summary.parsed += 1;
        inventory.add_site(Site {
            id: String::new(),
            use_id: parse.use_id.clone(),
            basis: Some(format!(
                "Field {name} of {owner} is what {} parses as {} ({}:{}).{list_note}",
                parse.id,
                object_word(parse.object),
                parse.location.file,
                parse.location.line_start
            )),
            object: parse.object,
            subject: None,
            location,
            action: Action::Transport,
            encoding: parse.encoding,
            multiplicity,
            enclosing: Some(format!("field of {owner}")),
            evidence: Evidence::located(),
        });
    }
    for ((owner, name), (fact, known)) in &compared {
        let Some((path, line, list_depth)) = definition(owner, name) else {
            continue;
        };
        let Some(location) = sources.locate(path, line, line) else {
            continue;
        };
        let parse = inventory.sites[parsed[known]].clone();
        let (multiplicity, list_note) = multiplicity(path, name, list_depth);
        let mut route = format!("{} at {}:{}", fact.how, fact.at.0, fact.at.1);
        for (file, line) in &fact.via {
            route.push_str(&format!(", called from {file}:{line}"));
        }
        summary.compared += 1;
        inventory.add_site(Site {
            id: String::new(),
            use_id: parse.use_id.clone(),
            basis: Some(format!(
                "Field {name} of {owner} is compared with field {} of {} ({route}), which {} parses as {}. It is taken to hold {}, or parts of them; nothing else was checked.{list_note}",
                known.1,
                known.0,
                parse.id,
                object_word(parse.object),
                plural(parse.object)
            )),
            object: parse.object,
            subject: None,
            location,
            action: Action::Transport,
            encoding: parse.encoding,
            multiplicity,
            enclosing: Some(format!("field of {owner}")),
            evidence: Evidence::located(),
        });
    }

    // Where those fields are put to use.
    let mut seen: BTreeSet<(String, u32, UseKind, FieldName)> = BTreeSet::new();
    for (path, function) in &functions {
        for used in &function.used {
            let Origin::Field { owner, name } = &used.origin else {
                continue;
            };
            let field = (owner.clone(), name.clone());
            let Some(parse_index) = carriers.get(&field) else {
                continue;
            };
            if !seen.insert((path.to_string(), used.line, used.kind, field)) {
                continue;
            }
            let Some(location) = sources.locate(path, used.line, used.line) else {
                continue;
            };
            let parse = inventory.sites[*parse_index].clone();
            let (action, what) = match used.kind {
                UseKind::QueryParameter => (Action::Transport, "parameter of a database query"),
                UseKind::Logged => (Action::Log, "log line"),
                UseKind::Formatted => (Action::Embed, "formatted text"),
            };
            // Decoding hex gives the raw bytes; anything else the value
            // went through is named, and the encoding is left as it was.
            let decoded = used.through.iter().any(|t| t == "hex::decode");
            let encoding = match (parse.encoding, decoded) {
                (Encoding::Hex, true) => Encoding::Raw,
                (encoding, _) => encoding,
            };
            let through = if used.through.is_empty() {
                String::new()
            } else {
                format!(", after {}", used.through.join(", then "))
            };
            // Which column a bound value goes to, when the query's text
            // is at the head of the chain and in a form that is read.
            let mut placed = None;
            let column_note = match (used.kind, &used.query) {
                (UseKind::QueryParameter, Some(query)) => match &query.sql {
                    Some((sql, sql_line)) => {
                        match qs_schema::placements(sql)
                            .into_iter()
                            .find(|p| p.position == query.position)
                        {
                            Some(p) => {
                                let written = p.placed == qs_schema::Placed::Inserted;
                                let note = format!(
                                    " It is parameter {} of the query at {path}:{sql_line}, which {} column {} of table {}.",
                                    query.position,
                                    if written { "writes it to" } else { "compares it with" },
                                    p.column,
                                    p.table
                                );
                                placed = Some((p.table, p.column, written));
                                note
                            }
                            None => format!(
                                " It is parameter {} of the query at {path}:{sql_line}; which column that is was not worked out from the query's text.",
                                query.position
                            ),
                        }
                    }
                    None => " The text of the query is not where the value is bound, so which column the parameter goes to was not worked out.".to_string(),
                },
                (UseKind::QueryParameter, None) => {
                    " The query is built in pieces; which column the parameter goes to was not worked out.".to_string()
                }
                _ => String::new(),
            };
            summary.used += 1;
            let site = inventory.add_site(Site {
                id: String::new(),
                use_id: parse.use_id.clone(),
                basis: Some(format!(
                    "Field {name} of {owner}, tied to {} by {}, is used here{through}.{column_note}",
                    object_word(parse.object),
                    parse.id,
                )),
                object: parse.object,
                subject: Some(format!("{owner}.{name}")),
                location,
                action,
                encoding,
                multiplicity: Multiplicity::single(),
                enclosing: Some(what.to_string()),
                evidence: Evidence::located(),
            });
            if let Some((table, column, written)) = placed {
                summary.placed.push(PlacedValue {
                    site,
                    path: path.to_string(),
                    line: used.line,
                    table,
                    column,
                    written,
                });
            }
        }
    }
    summary
}
