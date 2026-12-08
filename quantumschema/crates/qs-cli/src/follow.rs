//! Tracing: from where a key or a signature is made to where it goes.
//!
//! A **source** is a call that returns a cryptographic object: a row of
//! the sources table (a key generated, a signature made) or of the
//! known-types table (a parse into a fixed-size type). From each source
//! the value is followed forward through the value-flow graph of the
//! system's functions:
//!
//! - a borrow, a clone, a conversion between byte containers: the same
//!   value;
//! - an encoder: the same object in another encoding;
//! - a format macro: the object inside a longer text;
//! - a closure given to an iterator: one for each element;
//! - a call to one of the system's own functions: on into its parameter;
//! - the function's result: on to every call of the function.
//!
//! It ends at a **sink**, where the value leaves the code that is read
//! (a header, a query parameter, a log line), or it is **lost**: handed
//! to something this follower has no rule for. A lost value is reported
//! with the call it was handed to. Nothing is assumed about what happens
//! to it there.
//!
//! What is taken on trust and said at each step: a function or method is
//! resolved by its name and number of arguments, not by type; a method of
//! a library is matched by name where the file imports the library.

use qs_data::{known_types, sources};
use qs_model::{Encoding, Object};
use qs_rust::{Callee, FunctionGraph, Node, NodeId, CALL_OF_A_VALUE, COMPARISON};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// One function of the system with the file it is in.
pub struct Unit<'a> {
    pub path: &'a str,
    pub graph: FunctionGraph,
}

/// What a file imports: names to paths, and paths imported whole.
pub type Imports = (BTreeMap<String, String>, Vec<String>);

/// The system's functions and what each file imports.
pub struct Program<'a> {
    pub units: Vec<Unit<'a>>,
    pub imports: BTreeMap<&'a str, Imports>,
}

/// Where a made value was found to go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sink {
    /// Set as an HTTP header; the name as the code writes it.
    Header(String),
    /// Bound to a database query.
    QueryParameter,
    /// Written to a log.
    Log(String),
}

/// What is known about a value on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub object: Object,
    /// Size today, raw, where the algorithm fixes it.
    pub bytes: Option<u64>,
    pub encoding: Encoding,
    /// The library type that holds it, for reading its fields.
    holder: Option<(String, String)>,
    /// Inside a longer text: the characters written around it, as far as
    /// they are written out.
    pub embedded: Option<u64>,
    /// One for each element of something: the separator's length, if it
    /// was written.
    pub repeated: Option<Option<u64>>,
    /// How the value got here, in words, oldest first.
    pub steps: Vec<String>,
    /// The calls it was passed into and has not come back from, as
    /// function and call node. A value that comes back from a function it
    /// was passed into returns to that call and to no other.
    entered: Vec<(usize, NodeId)>,
    /// Set when the value was written into a buffer by this call: only
    /// what uses the buffer after the call carries it.
    written_by: Option<NodeId>,
}

/// How many calls deep a value is followed before that is given up.
const DEPTH: usize = 12;

/// A source call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub unit: usize,
    pub line: u32,
    /// Row of the sources or known-types table.
    pub row: String,
    pub krate: String,
    pub object: Object,
    pub bytes: Option<u64>,
    pub algorithm: String,
    /// How the call was matched to the row.
    pub matched: String,
    /// True for a parse: the known-types detector records its site.
    pub parsed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    pub made: usize,
    pub unit: usize,
    pub line: u32,
    pub sink: Sink,
    pub fact: Fact,
}

/// A value handed to something not followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    pub made: usize,
    pub unit: usize,
    pub line: u32,
    /// What it was handed to, in words.
    pub at: String,
    pub fact: Fact,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Followed {
    pub made: Vec<Made>,
    pub reached: Vec<Reached>,
    pub lost: Vec<Lost>,
    pub undecided: Vec<Undecided>,
}

/// A call that may make an object, where it could not be told whether
/// the library's method or one of the system's own is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undecided {
    pub unit: usize,
    pub line: u32,
    pub note: String,
}

pub(crate) fn object_word(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "public key",
        Object::PrivateKey => "private key",
        Object::Signature => "signature",
        _ => "object",
    }
}

/// Methods whose result is the value they were called on.
const SAME: &[&str] = &[
    "clone",
    "cloned",
    "copied",
    "to_vec",
    "to_owned",
    "to_bytes",
    "into_bytes",
    "as_ref",
    "as_mut",
    "as_slice",
    "as_bytes",
    "as_str",
    "into",
    "borrow",
    "deref",
    "unwrap",
    "expect",
    "unwrap_or_default",
    "ok",
    "map_err",
    "ok_or",
    "ok_or_else",
    "context",
    "iter",
    "into_iter",
    "collect",
    "into_boxed_slice",
];

/// The same, for a value that is already text.
const SAME_FOR_TEXT: &[&str] = &["to_string", "parse", "trim", "into_string"];

/// Methods that say something about the value and hand nothing on.
const ENDS_QUIETLY: &[&str] = &[
    "len",
    "is_empty",
    "eq",
    "ne",
    "cmp",
    "hash",
    "starts_with",
    "ends_with",
    "contains",
    "is_some",
    "is_none",
    "is_ok",
    "is_err",
    "validate",
    "verify",
    "zeroize",
    // Adding to a buffer that already holds the value changes nothing
    // about where the value is.
    "push",
    "push_str",
    "extend_from_slice",
    "reserve",
];

/// Methods that give the value, or each element of it, to a closure.
/// The number is the position of the closure among the arguments.
const GIVES_TO_CLOSURE: &[(&str, usize)] = &[
    ("map", 0),
    ("and_then", 0),
    ("for_each", 0),
    ("filter", 0),
    ("filter_map", 0),
    ("flat_map", 0),
    ("inspect", 0),
    ("then", 0),
    ("map_or", 1),
    ("map_or_else", 1),
    ("format_with", 1),
];

/// Of those, the ones whose result holds one closure result per element.
const REPEATS: &[&str] = &["map", "filter_map", "flat_map", "format_with"];

const FORMATS: &[&str] = &["format", "format_args", "write", "writeln"];
const LOGS: &[&str] = &[
    "trace", "debug", "info", "warn", "error", "println", "eprintln", "print", "eprint",
];

/// Constructors that hold the value they are given.
const WRAPS: &[&str] = &["Some", "Ok", "Err", "Set", "Json"];

fn encoding_word(encoding: Encoding) -> &'static str {
    match encoding {
        Encoding::Hex => "hex",
        Encoding::Base64 => "Base64",
        Encoding::Base64Url => "base64url without padding",
        _ => "another encoding",
    }
}

/// The encoding an engine or function name stands for, by the words in
/// it. `None` where the name does not say.
fn encoding_named(name: &str) -> Option<Encoding> {
    let upper = name.to_ascii_uppercase();
    let base64 = upper.contains("STANDARD") || upper.contains("B64") || upper.contains("BASE64");
    let url = upper.contains("URL");
    let no_pad = upper.contains("NO_PAD") || upper.contains("NOPAD");
    if upper.contains("HEX") {
        Some(Encoding::Hex)
    } else if (url || base64) && no_pad {
        // Unpadded, either alphabet: the same length.
        Some(Encoding::Base64Url)
    } else if url || base64 {
        Some(Encoding::Base64)
    } else {
        None
    }
}

struct Follower<'p, 'a> {
    program: &'p Program<'a>,
    out: Followed,
    queue: VecDeque<(usize, usize, NodeId, Fact)>,
    seen: BTreeSet<(usize, usize, NodeId, String)>,
}

impl Program<'_> {
    fn imports_of(&self, unit: usize) -> Option<&Imports> {
        self.imports.get(self.units[unit].path)
    }

    /// A written path with the file's imports applied, in every reading
    /// the imports allow.
    fn expanded(&self, unit: usize, path: &[String]) -> Vec<String> {
        let joined = path.join("::");
        let Some((names, whole)) = self.imports_of(unit) else {
            return vec![joined];
        };
        let mut out = Vec::new();
        if let Some(full) = names.get(&path[0]) {
            let rest = &path[1..];
            out.push(if rest.is_empty() {
                full.clone()
            } else {
                format!("{full}::{}", rest.join("::"))
            });
        }
        out.push(joined.clone());
        out.extend(whole.iter().map(|prefix| format!("{prefix}::{joined}")));
        out
    }

    fn imports_crate(&self, unit: usize, krate: &str) -> bool {
        let prefix = format!("{krate}::");
        self.imports_of(unit).is_some_and(|(names, whole)| {
            names
                .values()
                .any(|path| path == krate || path.starts_with(&prefix))
                || whole
                    .iter()
                    .any(|path| path == krate || path.starts_with(&prefix))
        })
    }

    /// The one function of the system a call can mean, by name and number
    /// of arguments. `None` when there is none or more than one.
    ///
    /// For a method, `receiver` is the node it is called on. Where that
    /// node's type is written and is one of the system's types, only a
    /// method of that type is meant.
    fn resolve(
        &self,
        unit: usize,
        callee: &Callee,
        arguments: usize,
        receiver: Option<NodeId>,
    ) -> Option<usize> {
        let here = &self.units[unit].graph;
        let written = receiver.and_then(|r| match &here.nodes[r] {
            Node::SelfValue => here.self_type.as_deref(),
            Node::Param { type_name, .. } => type_name.as_deref(),
            _ => here.declared.get(&r).map(String::as_str),
        });
        // A wrapper such as Arc or Option says nothing.
        let written = written.filter(|name| {
            self.units
                .iter()
                .any(|u| u.graph.self_type.as_deref() == Some(name))
        });
        let candidates: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, other)| {
                let g = &other.graph;
                if g.params.len() != arguments {
                    return false;
                }
                match callee {
                    Callee::Method(name) => {
                        *name == g.name
                            && g.self_type.is_some()
                            && written.is_none_or(|w| g.self_type.as_deref() == Some(w))
                    }
                    Callee::Path(path) => {
                        let Some(last) = path.last() else {
                            return false;
                        };
                        if *last != g.name {
                            return false;
                        }
                        match path.len() {
                            1 => g.self_type.is_none(),
                            n => {
                                let owner = &path[n - 2];
                                let owner = if owner == "Self" {
                                    here.self_type.as_deref()
                                } else {
                                    Some(owner.as_str())
                                };
                                // `module::function` or `Type::function`.
                                g.self_type.as_deref() == owner
                                    || (g.self_type.is_none()
                                        && owner.is_some_and(|o| o.starts_with(char::is_lowercase)))
                            }
                        }
                    }
                }
            })
            .map(|(index, _)| index)
            .collect();
        match candidates.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    fn name_of(&self, unit: usize) -> String {
        let g = &self.units[unit].graph;
        match &g.self_type {
            Some(owner) => format!("{owner}::{}", g.name),
            None => g.name.clone(),
        }
    }

    fn place(&self, unit: usize, line: u32) -> String {
        format!("{}:{line}", self.units[unit].path)
    }
}

impl Follower<'_, '_> {
    fn push(&mut self, made: usize, unit: usize, node: NodeId, fact: Fact) {
        let key = format!(
            "{:?}/{:?}/{}/{}/{:?}/{:?}",
            fact.object,
            fact.encoding,
            fact.embedded.is_some(),
            fact.repeated.is_some(),
            fact.entered,
            fact.written_by
        );
        if self.seen.insert((made, unit, node, key)) {
            self.queue.push_back((made, unit, node, fact));
        }
    }

    fn lose(&mut self, made: usize, unit: usize, line: u32, at: String, fact: &Fact) {
        let lost = Lost {
            made,
            unit,
            line,
            at,
            fact: fact.clone(),
        };
        if !self
            .out
            .lost
            .iter()
            .any(|l| l.made == made && l.unit == unit && l.line == line && l.at == lost.at)
        {
            self.out.lost.push(lost);
        }
    }

    fn reach(&mut self, made: usize, unit: usize, line: u32, sink: Sink, fact: &Fact) {
        let reached = Reached {
            made,
            unit,
            line,
            sink,
            fact: fact.clone(),
        };
        if !self
            .out
            .reached
            .iter()
            .any(|r| r.made == made && r.unit == unit && r.line == line && r.sink == reached.sink)
        {
            self.out.reached.push(reached);
        }
    }

    /// Finds every source call.
    fn sources(&mut self) {
        let program = self.program;
        for (unit, each) in program.units.iter().enumerate() {
            for (id, node) in each.graph.nodes.iter().enumerate() {
                let Node::Call {
                    line,
                    callee,
                    args,
                    receiver,
                } = node
                else {
                    continue;
                };
                let found = match callee {
                    Callee::Path(path) => program.expanded(unit, path).iter().find_map(|full| {
                        if let Some(row) = sources().match_function(full) {
                            return Some((
                                row.row_id(),
                                row.krate.clone(),
                                row.object,
                                row.bytes,
                                row.algorithm.clone(),
                                Some((row.krate.clone(), row.on.clone())),
                                format!("call to {full}"),
                                false,
                            ));
                        }
                        known_types().match_path(full).map(|row| {
                            (
                                row.row_id(),
                                row.krate.clone(),
                                row.object,
                                Some(row.bytes),
                                row.algorithm.clone(),
                                Some((row.krate.clone(), row.types[0].clone())),
                                format!("parse by {full}"),
                                true,
                            )
                        })
                    }),
                    Callee::Method(name) => {
                        let mut rows = sources().match_method(name, args.len(), |krate| {
                            program.imports_crate(unit, krate)
                        });
                        // Called on what a constructor of another type
                        // returned, as written: `RsaKeyPair::from_pkcs8(…)`
                        // then `.public_key()`. Not this library's method.
                        let built_by = receiver.and_then(|r| match &each.graph.nodes[r] {
                            Node::Call {
                                callee: Callee::Path(path),
                                ..
                            } if path.len() >= 2 => Some(path[path.len() - 2].as_str()),
                            _ => None,
                        });
                        if let Some(other) = built_by.filter(|t| t.starts_with(char::is_uppercase))
                        {
                            rows.retain(|row| row.on == other);
                        }
                        // The system has a function of that name and
                        // number of arguments: which is called cannot be
                        // told without types. Said, not guessed.
                        if let (Some(row), Some(own)) = (
                            rows.first(),
                            program.resolve(unit, callee, args.len(), None),
                        ) {
                            self.out.undecided.push(Undecided {
                                unit,
                                line: *line,
                                note: format!(
                                    "A method named {name} with {} arguments is called here, in a file that imports {}. It may be the library's, which makes a {}, or the system's own {}: the type of the value it is called on was not determined, so it was not followed as a source",
                                    args.len(),
                                    row.krate,
                                    object_word(row.object),
                                    program.name_of(own)
                                ),
                            });
                            continue;
                        }
                        match rows.as_slice() {
                            [row] => Some((
                                row.row_id(),
                                row.krate.clone(),
                                row.object,
                                row.bytes,
                                row.algorithm.clone(),
                                None,
                                format!(
                                    "a method named {name} with {} arguments, in a file that imports {}; the type of the value it is called on was not determined",
                                    args.len(),
                                    row.krate
                                ),
                                false,
                            )),
                            _ => None,
                        }
                    }
                };
                let Some((row, krate, object, bytes, algorithm, holder, matched, parsed)) = found
                else {
                    continue;
                };
                let made = self.out.made.len();
                self.out.made.push(Made {
                    unit,
                    line: *line,
                    row,
                    krate,
                    object,
                    bytes,
                    algorithm,
                    matched,
                    parsed,
                });
                let fact = Fact {
                    object,
                    bytes,
                    encoding: Encoding::Raw,
                    holder,
                    embedded: None,
                    repeated: None,
                    entered: Vec::new(),
                    written_by: None,
                    steps: vec![format!(
                        "made in {} at {}",
                        program.name_of(unit),
                        program.place(unit, *line)
                    )],
                };
                self.push(made, unit, id, fact);
            }
        }
    }

    fn run(&mut self) {
        while let Some((made, unit, node, fact)) = self.queue.pop_front() {
            self.step(made, unit, node, fact);
        }
    }

    /// Everything that takes the value at `node` as an input.
    fn step(&mut self, made: usize, unit: usize, node: NodeId, mut fact: Fact) {
        let program = self.program;
        let graph = &program.units[unit].graph;

        // Written into a buffer. If the buffer is a parameter, the
        // caller's buffer holds it too, after the call.
        let written_by = fact.written_by.take();
        if let (Some(_), Some(index)) = (written_by, graph.params.iter().position(|p| *p == node)) {
            let back = fact.entered.last().copied();
            for (caller, other) in program.units.iter().enumerate() {
                for (id, call) in other.graph.nodes.iter().enumerate() {
                    let Node::Call {
                        callee,
                        args,
                        line,
                        receiver,
                    } = call
                    else {
                        continue;
                    };
                    if back.is_some_and(|b| b != (caller, id))
                        || program.resolve(caller, callee, args.len(), *receiver) != Some(unit)
                    {
                        continue;
                    }
                    let mut next = fact.clone();
                    if back.is_some() {
                        next.entered.pop();
                    }
                    next.written_by = Some(id);
                    next.steps.push(format!(
                        "written by {} into the buffer it was given, in {} at {}",
                        program.name_of(unit),
                        program.name_of(caller),
                        program.place(caller, *line)
                    ));
                    self.push(made, caller, args[index], next);
                }
            }
        }

        // The function's result. A value that was passed in goes back to
        // the call it came in by; one that was made here, or read from a
        // field here, goes on to every call of the function.
        if let (true, Some((caller, call))) =
            (graph.returns.contains(&node), fact.entered.last().copied())
        {
            let mut next = fact.clone();
            next.entered.pop();
            if let Node::Call { line, .. } = &program.units[caller].graph.nodes[call] {
                next.steps.push(format!(
                    "handed back by {} to {} at {}",
                    program.name_of(unit),
                    program.name_of(caller),
                    program.place(caller, *line)
                ));
            }
            self.push(made, caller, call, next);
        } else if graph.returns.contains(&node) {
            let mut called = false;
            for (caller, other) in program.units.iter().enumerate() {
                for (id, call) in other.graph.nodes.iter().enumerate() {
                    let Node::Call {
                        callee,
                        args,
                        line,
                        receiver,
                    } = call
                    else {
                        continue;
                    };
                    if program.resolve(caller, callee, args.len(), *receiver) != Some(unit) {
                        continue;
                    }
                    called = true;
                    let mut next = fact.clone();
                    next.steps.push(format!(
                        "returned by {} to {} at {}",
                        program.name_of(unit),
                        program.name_of(caller),
                        program.place(caller, *line)
                    ));
                    self.push(made, caller, id, next);
                }
            }
            if !called {
                self.lose(
                    made,
                    unit,
                    graph.line,
                    format!(
                        "returned by {}; no call to it that could be resolved by name and number of arguments was found",
                        program.name_of(unit)
                    ),
                    &fact,
                );
            }
        }

        for user in graph.users(node) {
            // Nodes are numbered in the order the code is written.
            if written_by.is_some_and(|by| user <= by) {
                continue;
            }
            match &graph.nodes[user] {
                Node::Stored {
                    line, base, field, ..
                } => {
                    let of = match &graph.nodes[*base] {
                        Node::SelfValue => graph.self_type.clone(),
                        Node::Param { type_name, .. } => type_name.clone(),
                        _ => graph.declared.get(base).cloned(),
                    };
                    match of {
                        Some(of) => self.held_in_field(made, unit, *line, &of, field, &fact),
                        None => self.lose(
                            made,
                            unit,
                            *line,
                            format!(
                                "assigned to the field {field} of a value whose type is not written"
                            ),
                            &fact,
                        ),
                    }
                }
                Node::Other { what, .. } if *what == COMPARISON => {}
                Node::Other { line, what, .. } => {
                    self.lose(made, unit, *line, format!("used in {what}"), &fact);
                }
                Node::Merge(_) | Node::Group(_) | Node::Element { .. } => {
                    self.push(made, unit, user, fact.clone());
                }
                Node::Field { name, .. } => {
                    if name.chars().all(|c| c.is_ascii_digit()) {
                        // A field of a tuple or a wrapper: looked through.
                        self.push(made, unit, user, fact.clone());
                        continue;
                    }
                    let part = fact
                        .holder
                        .as_ref()
                        .and_then(|(krate, of)| sources().part(krate, of, name));
                    match part {
                        Some(part) => {
                            let mut next = fact.clone();
                            next.object = part.object;
                            next.bytes = part.bytes;
                            next.holder = None;
                            next.steps
                                .push(format!("its field {name}, by the sources table"));
                            self.push(made, unit, user, next);
                        }
                        None => self.lose(
                            made,
                            unit,
                            graph.line,
                            format!(
                                "its field {name} is read in {}; what that field holds is not known",
                                program.name_of(unit)
                            ),
                            &fact,
                        ),
                    }
                }
                Node::Struct {
                    line,
                    type_name,
                    fields,
                } => {
                    let field = fields
                        .iter()
                        .find(|(_, id)| *id == node)
                        .map(|(name, _)| name.clone())
                        .unwrap_or_default();
                    self.held_in_field(made, unit, *line, type_name, &field, &fact);
                }
                Node::Macro {
                    line, name, text, ..
                } => {
                    if LOGS.contains(&name.as_str()) {
                        self.reach(made, unit, *line, Sink::Log(name.clone()), &fact);
                    } else if FORMATS.contains(&name.as_str()) {
                        let mut next = fact.clone();
                        // The text around the placeholders, as written.
                        let literal = text.as_deref().map_or(0, literal_characters);
                        next.embedded = Some(next.embedded.unwrap_or(0) + literal);
                        next.steps.push(format!(
                            "formatted into text by {name}! at {}",
                            program.place(unit, *line)
                        ));
                        self.push(made, unit, user, next);
                    } else if name == "vec" {
                        self.push(made, unit, user, fact.clone());
                    } else {
                        self.lose(
                            made,
                            unit,
                            *line,
                            format!("given to the macro {name}!"),
                            &fact,
                        );
                    }
                }
                Node::Closure { body, .. } if *body == Some(node) => {
                    // The closure's result: what the call it was given to
                    // hands back.
                    for call in graph.users(user) {
                        let Node::Call { line, callee, .. } = &graph.nodes[call] else {
                            continue;
                        };
                        let Callee::Method(method) = callee else {
                            continue;
                        };
                        let mut next = fact.clone();
                        if REPEATS.contains(&method.as_str()) {
                            next.repeated = Some(next.repeated.flatten());
                            next.steps.push(format!(
                                "one for each element, by .{method} at {}",
                                program.place(unit, *line)
                            ));
                        }
                        self.push(made, unit, call, next);
                    }
                }
                Node::Closure { .. } => {}
                Node::Call {
                    line,
                    callee,
                    receiver,
                    args,
                } => self.call(
                    made,
                    unit,
                    user,
                    (node, *line, callee, *receiver, args),
                    fact.clone(),
                ),
                _ => {}
            }
        }
    }

    /// The value was placed in a field of a struct literal: every read of
    /// that field of that type carries it.
    fn held_in_field(
        &mut self,
        made: usize,
        unit: usize,
        line: u32,
        type_name: &str,
        field: &str,
        fact: &Fact,
    ) {
        let program = self.program;
        let mut read = false;
        for (other, each) in program.units.iter().enumerate() {
            let g = &each.graph;
            for (id, node) in g.nodes.iter().enumerate() {
                let Node::Field { base, name } = node else {
                    continue;
                };
                if name != field {
                    continue;
                }
                let of_type = match &g.nodes[*base] {
                    Node::SelfValue => g.self_type.as_deref() == Some(type_name),
                    Node::Param { type_name: t, .. } => t.as_deref() == Some(type_name),
                    _ => g.declared.get(base).is_some_and(|t| t == type_name),
                };
                if !of_type {
                    continue;
                }
                read = true;
                let mut next = fact.clone();
                // Read somewhere else: the calls it came in by are not
                // the ones it leaves by.
                next.entered.clear();
                next.steps.push(format!(
                    "placed in {type_name}.{field} at {}, and read from that field in {} (every value of that type is taken to carry it)",
                    program.place(unit, line),
                    program.name_of(other)
                ));
                self.push(made, other, id, next);
            }
        }
        if !read {
            self.lose(
                made,
                unit,
                line,
                format!(
                    "placed in {type_name}.{field}; no read of that field through a value declared as {type_name} was found"
                ),
                fact,
            );
        }
    }

    #[allow(clippy::too_many_lines)]
    fn call(
        &mut self,
        made: usize,
        unit: usize,
        call: NodeId,
        (node, line, callee, receiver, args): (NodeId, u32, &Callee, Option<NodeId>, &[NodeId]),
        fact: Fact,
    ) {
        let program = self.program;
        let graph = &program.units[unit].graph;
        let place = program.place(unit, line);
        let is_text = fact.encoding != Encoding::Raw || fact.embedded.is_some();
        let position = args.iter().position(|a| *a == node);

        // A method of the library called on a value that was followed
        // here from the library: that call makes a new object. This comes
        // before the system's own functions, because what the value is
        // says more than a name does.
        if let (Callee::Method(method), true, false) = (callee, receiver == Some(node), is_text) {
            let krate = self.out.made[made].krate.clone();
            let rows = sources().match_method(method, args.len(), |k| k == krate);
            if let [row] = rows.as_slice() {
                let row_id = row.row_id();
                let known = self
                    .out
                    .made
                    .iter()
                    .any(|m| m.unit == unit && m.line == line && m.row == row_id);
                if !known {
                    let from = fact.steps.first().cloned().unwrap_or_default();
                    let new = self.out.made.len();
                    self.out.made.push(Made {
                        unit,
                        line,
                        row: row_id,
                        krate,
                        object: row.object,
                        bytes: row.bytes,
                        algorithm: row.algorithm.clone(),
                        matched: format!(
                            "the method {method} with {} arguments, called on a {} that was followed here ({from})",
                            args.len(),
                            object_word(fact.object)
                        ),
                        parsed: false,
                    });
                    let next = Fact {
                        object: row.object,
                        bytes: row.bytes,
                        encoding: Encoding::Raw,
                        holder: None,
                        embedded: None,
                        repeated: None,
                        entered: Vec::new(),
                        written_by: None,
                        steps: vec![format!("made in {} at {place}", program.name_of(unit))],
                    };
                    self.push(new, unit, call, next);
                }
                return;
            }
        }

        // An encoder engine named for its encoding, given the value:
        // `STANDARD.encode(bytes)`. Known by the engine, so it comes
        // before any function of the system named `encode`.
        let engine = match (callee, position, receiver.map(|r| &graph.nodes[r])) {
            (Callee::Method(method), Some(_), Some(Node::Path(name)))
                if method.contains("encode") && fact.encoding == Encoding::Raw =>
            {
                encoding_named(name).map(|encoding| (name.clone(), encoding))
            }
            _ => None,
        };

        // Where the value leaves: set as a header, or bound to a query.
        // Known by the method and by what it is called on, so this too
        // comes before the system's own functions: a header map the
        // system wrote itself is still a header map.
        if let (Callee::Method(method), Some(index)) = (callee, position) {
            let on_headers = receiver.is_some_and(|r| names_headers(graph, r));
            if index == 1
                && args.len() == 2
                && (matches!(
                    method.as_str(),
                    "header" | "insert_header" | "append_header"
                ) || (matches!(method.as_str(), "insert" | "append") && on_headers))
            {
                let name = match &graph.nodes[args[0]] {
                    Node::Path(name) => name.clone(),
                    _ => "a name not written as a constant".to_string(),
                };
                self.reach(made, unit, line, Sink::Header(name), &fact);
                return;
            }
            if matches!(method.as_str(), "bind" | "push_bind") {
                self.reach(made, unit, line, Sink::QueryParameter, &fact);
                return;
            }
        }

        // A method with a name from the standard vocabulary, called on
        // the value: taken to be the standard one, even where the system
        // has a method of that name. Otherwise a system type with its own
        // `unwrap` or `into` would swallow every value.
        let standard = matches!(callee, Callee::Method(method)
            if receiver == Some(node)
                && (SAME.contains(&method.as_str())
                    || SAME_FOR_TEXT.contains(&method.as_str())
                    || ENDS_QUIETLY.contains(&method.as_str())
                    || GIVES_TO_CLOSURE.iter().any(|(name, _)| name == method)));

        // One of the system's own functions.
        if let (false, Some(target)) = (
            standard || engine.is_some(),
            program.resolve(unit, callee, args.len(), receiver),
        ) {
            let callee_graph = &program.units[target].graph;
            let to = match position {
                Some(index) => Some(callee_graph.params[index]),
                None => callee_graph
                    .nodes
                    .iter()
                    .position(|n| matches!(n, Node::SelfValue)),
            };
            if fact.entered.len() >= DEPTH {
                self.lose(
                    made,
                    unit,
                    line,
                    format!(
                        "passed to {}, {DEPTH} calls deep: following was given up here",
                        program.name_of(target)
                    ),
                    &fact,
                );
                return;
            }
            if let Some(to) = to {
                let mut next = fact.clone();
                next.entered.push((unit, call));
                next.steps
                    .push(format!("passed to {} at {place}", program.name_of(target)));
                self.push(made, target, to, next);
            }
            return;
        }

        let Callee::Method(method) = callee else {
            let Callee::Path(path) = callee else {
                return;
            };
            let last = path.last().map(String::as_str).unwrap_or_default();
            if path.len() == 1 && (WRAPS.contains(&last) || last.starts_with(char::is_uppercase)) {
                let mut next = fact;
                if !WRAPS.contains(&last) {
                    // `.0` of the wrapper is the value again, so what
                    // holds it is kept.
                    next.steps.push(format!("held in {last}(…) at {place}"));
                }
                self.push(made, unit, call, next);
                return;
            }
            if let Some(encoding) = encoding_named(&path.join("_")) {
                if last.to_ascii_lowercase().contains("encode") && fact.encoding == Encoding::Raw {
                    let mut next = fact;
                    next.encoding = encoding;
                    next.steps.push(format!(
                        "encoded by {} at {place}, taken to be {} from its name",
                        path.join("::"),
                        encoding_word(encoding)
                    ));
                    self.push(made, unit, call, next);
                    return;
                }
            }
            self.lose(
                made,
                unit,
                line,
                format!(
                    "passed to {}, which is not one of the system's functions the engine could resolve",
                    path.join("::")
                ),
                &fact,
            );
            return;
        };

        // A method. First with the value as an argument.
        if position.is_some() {
            // `out(&text)`: handed to a callback, which is the result of
            // the closure that received the callback.
            if method == CALL_OF_A_VALUE {
                if let Some(Node::ClosureParam { .. }) = receiver.map(|r| &graph.nodes[r]) {
                    let closures: Vec<NodeId> = graph
                        .nodes
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| {
                            matches!(n, Node::Closure { params, .. } if receiver.is_some_and(|r| params.contains(&r)))
                        })
                        .map(|(id, _)| id)
                        .collect();
                    for closure in closures {
                        for outer in graph.users(closure) {
                            let Node::Call {
                                line: outer_line,
                                callee: Callee::Method(outer_method),
                                ..
                            } = &graph.nodes[outer]
                            else {
                                continue;
                            };
                            let mut next = fact.clone();
                            if REPEATS.contains(&outer_method.as_str()) {
                                next.repeated = Some(next.repeated.flatten());
                                next.steps.push(format!(
                                    "one for each element, by .{outer_method} at {}",
                                    program.place(unit, *outer_line)
                                ));
                            }
                            self.push(made, unit, outer, next);
                        }
                    }
                    return;
                }
            }
            if let Some((engine, encoding)) = engine {
                let mut next = fact;
                next.encoding = encoding;
                next.steps.push(format!(
                    "encoded by {engine}.{method} at {place}, taken to be {} from its name",
                    encoding_word(encoding)
                ));
                // `encode_string(input, &mut buffer)`: the text goes into
                // the buffer, which may hold more than it.
                if let (Some(0), [_, buffer], true) = (
                    position,
                    args,
                    method.ends_with("_string") || method.ends_with("_buf"),
                ) {
                    let mut into = next.clone();
                    into.embedded = Some(into.embedded.unwrap_or(0));
                    into.written_by = Some(call);
                    into.steps.push(
                        "written into a buffer; what else the buffer holds is not counted"
                            .to_string(),
                    );
                    self.push(made, unit, *buffer, into);
                    return;
                }
                self.push(made, unit, call, next);
                return;
            }
            self.lose(
                made,
                unit,
                line,
                format!("passed to the method .{method}, for which the engine has no rule"),
                &fact,
            );
            return;
        }

        // The value is what the method is called on.
        if receiver != Some(node) {
            return;
        }
        if SAME.contains(&method.as_str()) || (is_text && SAME_FOR_TEXT.contains(&method.as_str()))
        {
            self.push(made, unit, call, fact);
            return;
        }
        if ENDS_QUIETLY.contains(&method.as_str()) {
            return;
        }
        if method == "join" && args.len() == 1 {
            let mut next = fact;
            next.repeated = Some(next.repeated.flatten());
            next.steps.push(format!("joined at {place}"));
            self.push(made, unit, call, next);
            return;
        }
        if let Some((_, at)) = GIVES_TO_CLOSURE.iter().find(|(name, _)| name == method) {
            if let Some(Node::Closure { params, .. }) = args.get(*at).map(|a| &graph.nodes[*a]) {
                if let Some(first) = params.first() {
                    self.push(made, unit, *first, fact);
                }
                return;
            }
        }
        if method.contains("hex") && fact.encoding == Encoding::Raw {
            let mut next = fact;
            next.encoding = Encoding::Hex;
            next.steps.push(format!(
                "encoded by .{method} at {place}, taken to be hex from its name"
            ));
            self.push(made, unit, call, next);
            return;
        }
        // A source method called on it uses it and makes something new:
        // signing with a key is not the key going anywhere.
        if !sources()
            .match_method(method, args.len(), |krate| {
                program.imports_crate(unit, krate)
            })
            .is_empty()
        {
            return;
        }
        self.lose(
            made,
            unit,
            line,
            format!("the method .{method} is called on it, for which the engine has no rule"),
            &fact,
        );
    }
}

/// True when the value a header is inserted into is declared or built as
/// something named for headers.
fn names_headers(graph: &FunctionGraph, id: NodeId) -> bool {
    let says = |name: &str| name.to_ascii_lowercase().contains("header");
    if graph.declared.get(&id).is_some_and(|t| says(t)) {
        return true;
    }
    match &graph.nodes[id] {
        Node::Param {
            name, type_name, ..
        } => says(name) || type_name.as_deref().is_some_and(says),
        Node::Call {
            callee: Callee::Path(path),
            ..
        } => path.iter().any(|segment| says(segment)),
        Node::Call {
            callee: Callee::Method(method),
            receiver,
            ..
        } => says(method) || receiver.is_some_and(|r| names_headers(graph, r)),
        Node::Field { name, .. } => says(name),
        _ => false,
    }
}

/// Characters of a format string that are not placeholders.
fn literal_characters(text: &str) -> u64 {
    let mut count = 0;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                count += 1;
            }
            '{' => {
                for inner in chars.by_ref() {
                    if inner == '}' {
                        break;
                    }
                }
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                count += 1;
            }
            _ => count += 1,
        }
    }
    count
}

/// Follows every made or parsed object through the program.
pub fn follow(program: &Program) -> Followed {
    let mut follower = Follower {
        program,
        out: Followed::default(),
        queue: VecDeque::new(),
        seen: BTreeSet::new(),
    };
    follower.sources();
    follower.run();
    follower.out
}

#[cfg(test)]
mod tests {
    use super::*;
    use qs_rust::ParsedFile;

    fn run(files: &[(&'static str, &str)]) -> (Followed, Vec<String>) {
        let parsed: Vec<(&'static str, ParsedFile)> = files
            .iter()
            .map(|(path, text)| (*path, ParsedFile::parse(text).unwrap()))
            .collect();
        let mut units = Vec::new();
        let mut imports = BTreeMap::new();
        for (path, file) in &parsed {
            imports.insert(*path, file.import_map());
            for graph in file.graphs() {
                units.push(Unit { path, graph });
            }
        }
        let program = Program { units, imports };
        let names = (0..program.units.len())
            .map(|u| program.name_of(u))
            .collect();
        (follow(&program), names)
    }

    /// The shape of a webhook sender: a key signs, the signature is
    /// encoded, tagged, joined for each key, and set as a header in
    /// another function.
    const KEYS: &str = "use ed25519_compact::*;\n\npub struct AsymmetricKey(pub KeyPair);\n\nimpl AsymmetricKey {\n    pub fn generate() -> AsymmetricKey {\n        AsymmetricKey(KeyPair::from_seed(Seed::generate()))\n    }\n}\n\npub struct Secret {\n    key: AsymmetricKey,\n}\n\nimpl Secret {\n    pub fn sign(&self, bytes: &[u8]) -> Vec<u8> {\n        self.key.0.sk.sign(bytes, None).to_vec()\n    }\n}\n";
    const WORKER: &str = "use base64::{Engine, engine::general_purpose::STANDARD};\n\nfn sign_msg(body: &str, keys: &[&Secret]) -> String {\n    keys.iter()\n        .format_with(\" \", |x, f| {\n            let sig = x.sign(body.as_bytes());\n            f(&format_args!(\"v1a,{}\", STANDARD.encode(sig)))\n        })\n        .to_string()\n}\n\nfn headers_for(signatures: String) -> HeaderMap {\n    let mut headers = HeaderMap::new();\n    let value = signatures.parse().unwrap();\n    headers.insert(SVIX_SIGNATURE, value);\n    headers\n}\n\npub fn dispatch(body: &str, keys: &[&Secret]) -> HeaderMap {\n    let signatures = sign_msg(body, keys);\n    info!(\"sending\");\n    headers_for(signatures)\n}\n";

    #[test]
    fn a_signature_is_followed_from_the_signing_call_to_the_header() {
        let (followed, _) = run(&[("src/keys.rs", KEYS), ("src/worker.rs", WORKER)]);
        let signature = followed
            .made
            .iter()
            .position(|m| m.object == Object::Signature)
            .expect("the signing call is a source");
        let made = &followed.made[signature];
        assert_eq!((made.line, made.bytes), (17, Some(64)));
        assert_eq!(made.row, "ed25519_compact/SecretKey/sign");
        assert!(made
            .matched
            .contains("a method named sign with 2 arguments"));

        let reached: Vec<&Reached> = followed
            .reached
            .iter()
            .filter(|r| r.made == signature)
            .collect();
        assert_eq!(reached.len(), 1, "{:#?}", followed);
        let at = reached[0];
        assert_eq!(at.sink, Sink::Header("SVIX_SIGNATURE".to_string()));
        assert_eq!(at.line, 15);
        assert_eq!(at.fact.encoding, Encoding::Base64);
        // `v1a,` is written around each one, and there is one per key.
        assert_eq!(at.fact.embedded, Some(4));
        assert!(at.fact.repeated.is_some());
        let trail = at.fact.steps.join(" | ");
        for step in [
            "made in Secret::sign at src/keys.rs:17",
            "returned by Secret::sign to sign_msg at src/worker.rs:6",
            "encoded by STANDARD.encode at src/worker.rs:7, taken to be Base64 from its name",
            "formatted into text by format_args! at src/worker.rs:7",
            "one for each element, by .format_with at src/worker.rs:5",
            "returned by sign_msg to dispatch at src/worker.rs:20",
            "passed to headers_for at src/worker.rs:22",
        ] {
            assert!(trail.contains(step), "{step}\n{trail}");
        }
        assert!(
            !followed.lost.iter().any(|l| l.made == signature),
            "{:#?}",
            followed.lost
        );
    }

    #[test]
    fn a_generated_key_is_a_source_and_what_is_not_followed_is_said() {
        let (followed, _) = run(&[("src/keys.rs", KEYS), ("src/worker.rs", WORKER)]);
        let key = followed
            .made
            .iter()
            .position(|m| m.row == "ed25519_compact/KeyPair/from_seed")
            .unwrap();
        assert_eq!(followed.made[key].object, Object::PrivateKey);
        assert_eq!(followed.made[key].line, 7);
        // It is wrapped in AsymmetricKey and returned; nothing calls
        // `generate` here, and that is reported, not passed over.
        let lost: Vec<&Lost> = followed.lost.iter().filter(|l| l.made == key).collect();
        assert_eq!(lost.len(), 1, "{lost:#?}");
        assert!(lost[0]
            .at
            .starts_with("returned by AsymmetricKey::generate; no call to it"));
        assert!(lost[0]
            .fact
            .steps
            .iter()
            .any(|s| s.starts_with("held in AsymmetricKey(…)")));
    }

    #[test]
    fn a_method_of_the_same_name_in_a_file_without_the_import_is_not_a_source() {
        let (followed, _) = run(&[(
            "src/other.rs",
            "fn f(key: &Key, a: &[u8], b: u8) -> Vec<u8> {\n    key.sign(a, b)\n}\n",
        )]);
        assert!(followed.made.is_empty());
    }

    #[test]
    fn a_call_with_no_rule_loses_the_value_and_names_the_call() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nfn f(seed: Seed) {\n    let pair = KeyPair::from_seed(seed);\n    let public = pair.pk;\n    store(hex::encode(public), 1);\n    debug!(\"made {:?}\", pair.sk);\n    pair.other;\n}\n",
        )]);
        assert_eq!(followed.made.len(), 1);
        // `.pk` is the public key, by the table; hex doubles it; `store`
        // is not a function of the system.
        let lost = followed
            .lost
            .iter()
            .find(|l| l.at.starts_with("passed to store"))
            .unwrap();
        assert_eq!(
            (lost.fact.object, lost.fact.bytes, lost.fact.encoding),
            (Object::PublicKey, Some(32), Encoding::Hex)
        );
        // The secret key goes to a log line.
        let logged = &followed.reached[0];
        assert_eq!(logged.sink, Sink::Log("debug".to_string()));
        assert_eq!(logged.fact.object, Object::PrivateKey);
        // A field the table does not know.
        assert!(followed
            .lost
            .iter()
            .any(|l| l.at.starts_with("its field other is read")));
    }

    /// The shape found in a real system: the file that signs does not
    /// import the library. The key is parsed in one file, wrapped, handed
    /// back, unwrapped, and its secret half signs in another. The method
    /// that does it has the name and arity of the library's.
    const WRAPPED: &str = "use ed25519_compact::*;\n\npub struct AsymmetricKey(pub KeyPair);\n\nimpl AsymmetricKey {\n    pub fn from_slice(bytes: &[u8]) -> Result<Self> {\n        Ok(AsymmetricKey(KeyPair::from_slice(bytes).map_err(|_| fail())?))\n    }\n}\n";
    const SIGNER: &str = "use super::keys::AsymmetricKey;\n\nimpl Internal {\n    pub fn sign(&self, encryption: &Encryption, bytes: &[u8]) -> Vec<u8> {\n        let key = self.key(encryption).unwrap();\n        match self.kind() {\n            Kind::Hmac => mac(bytes, key).to_vec(),\n            Kind::Ed25519 => AsymmetricKey::from_slice(&key[..])\n                .unwrap()\n                .0\n                .sk\n                .sign(bytes, None)\n                .to_vec(),\n        }\n    }\n}\n\nfn send(secret: &Internal, main: &Encryption, body: &[u8], request: Request) -> Request {\n    let sig = secret.sign(main, body);\n    request.header(SIGNATURE, hex::encode(sig))\n}\n";

    #[test]
    fn a_library_method_is_known_by_the_followed_value_it_is_called_on() {
        let (followed, _) = run(&[("src/keys.rs", WRAPPED), ("src/signer.rs", SIGNER)]);
        let signature = followed
            .made
            .iter()
            .position(|m| m.object == Object::Signature)
            .expect("the signing call is a source, though its file imports nothing");
        let made = &followed.made[signature];
        assert_eq!((program_path(&followed, signature), made.line), (1, 12));
        assert!(
            made.matched.starts_with("the method sign with 2 arguments, called on a private key that was followed here (made in AsymmetricKey::from_slice at src/keys.rs:7"),
            "{}",
            made.matched
        );
        // One signing call, though `secret.sign(main, body)` has the same
        // name and number of arguments.
        assert_eq!(
            followed
                .made
                .iter()
                .filter(|m| m.object == Object::Signature)
                .count(),
            1
        );
        let reached: Vec<&Reached> = followed
            .reached
            .iter()
            .filter(|r| r.made == signature)
            .collect();
        assert_eq!(reached.len(), 1, "{followed:#?}");
        assert_eq!(reached[0].sink, Sink::Header("SIGNATURE".to_string()));
        assert_eq!(reached[0].fact.encoding, Encoding::Hex);
    }

    /// Which file a made object is in, as 0 or 1 in the order given.
    fn program_path(followed: &Followed, made: usize) -> usize {
        // keys.rs has one function, so units from index 1 on are the
        // second file's.
        usize::from(followed.made[made].unit >= 1)
    }

    #[test]
    fn a_method_that_may_be_the_library_s_or_the_system_s_is_left_undecided_and_said() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::SecretKey;\n\nimpl Wrapper {\n    fn sign(&self, a: &[u8], b: Option<Noise>) -> Vec<u8> {\n        vec![]\n    }\n}\n\nfn f(x: &Thing, a: &[u8]) -> Vec<u8> {\n    x.sign(a, None).to_vec()\n}\n",
        )]);
        assert!(followed.made.is_empty());
        assert_eq!(followed.undecided.len(), 1);
        assert_eq!(followed.undecided[0].line, 10);
        assert!(followed.undecided[0]
            .note
            .contains("or the system's own Wrapper::sign"));
    }

    #[test]
    fn a_system_method_named_like_a_standard_one_does_not_swallow_the_value() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nimpl Wrapper {\n    fn unwrap(self) -> Inner {\n        self.inner\n    }\n}\n\nfn f(seed: Seed, request: Request) -> Request {\n    let pair = make(seed).unwrap();\n    request.header(X_KEY, hex::encode(pair.pk))\n}\n\nfn make(seed: Seed) -> Option<KeyPair> {\n    Some(KeyPair::from_seed(seed))\n}\n",
        )]);
        assert_eq!(followed.reached.len(), 1, "{followed:#?}");
        assert_eq!(followed.reached[0].sink, Sink::Header("X_KEY".to_string()));
        assert_eq!(followed.reached[0].fact.object, Object::PublicKey);
    }

    #[test]
    fn a_system_function_named_encode_does_not_take_an_engine_s_call() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nimpl Frame {\n    fn encode(&self, out: &mut Vec<u8>) {\n        out.push(self.kind);\n    }\n}\n\nimpl Other {\n    fn bytes(&self) -> Vec<u8> {\n        vec![]\n    }\n}\n\nimpl Mine {\n    fn bytes(&self) -> Vec<u8> {\n        KeyPair::from_seed(self.seed).pk.to_vec()\n    }\n}\n\nfn f(mine: &Mine, other: &Other, request: Request) -> Request {\n    let _ = other.bytes();\n    request.header(X_KEY, STANDARD.encode(mine.bytes()))\n}\n",
        )]);
        // `other.bytes()` is not where the key comes back: `other` is
        // written to be an Other.
        assert_eq!(followed.reached.len(), 1, "{followed:#?}");
        let at = &followed.reached[0];
        assert_eq!(at.fact.encoding, Encoding::Base64);
        assert!(at
            .fact
            .steps
            .iter()
            .any(|s| s == "returned by Mine::bytes to f at src/a.rs:23"));
        assert!(!at.fact.steps.iter().any(|s| s.contains("src/a.rs:22")));
    }

    #[test]
    fn a_value_passed_into_a_function_comes_back_to_that_call_only() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nfn same(bytes: Vec<u8>) -> Vec<u8> {\n    bytes\n}\n\nfn key(seed: Seed, request: Request) -> Request {\n    let public = same(KeyPair::from_seed(seed).pk.to_vec());\n    request.header(X_KEY, hex::encode(public))\n}\n\nfn other(body: Vec<u8>, request: Request) -> Request {\n    let copy = same(body);\n    request.header(X_BODY, hex::encode(copy))\n}\n",
        )]);
        // The key goes through `same` and back to `key`. It does not come
        // out of the other call of `same`, in `other`.
        let headers: Vec<&Sink> = followed.reached.iter().map(|r| &r.sink).collect();
        assert_eq!(headers, [&Sink::Header("X_KEY".to_string())]);
        let steps = &followed.reached[0].fact.steps;
        assert!(
            steps
                .iter()
                .any(|s| s == "handed back by same to key at src/a.rs:8"),
            "{steps:#?}"
        );
    }

    /// A token built in a buffer: the signature is encoded into it by a
    /// helper that takes the buffer as an argument.
    const TOKEN: &str = "use ed25519_compact::{Noise, SecretKey};\n\npub fn encode_buf(input: &[u8], buf: &mut String) {\n    B64_URL_SAFE_NO_PAD.encode_string(input, buf);\n}\n\nimpl Pair {\n    pub fn sign(&self, input: &[u8]) -> Result<Vec<u8>, Error> {\n        let key = SecretKey::from_der(&self.bytes)?;\n        let sig = key.sign(input, Some(Noise::generate()));\n        Ok(sig.to_vec())\n    }\n}\n\npub fn build(jwk: &Pair, claims: &str) -> Result<String, Error> {\n    let mut token = String::with_capacity(1024);\n    encode_buf(claims.as_bytes(), &mut token);\n    let sig = jwk.sign(token.as_bytes())?;\n    token.push('.');\n    encode_buf(&sig, &mut token);\n    Ok(token)\n}\n\npub fn respond(jwk: &Pair, claims: &str, response: Response) -> Response {\n    let token = build(jwk, claims).unwrap();\n    response.insert_header(AUTHORIZATION, format!(\"Bearer {token}\"))\n}\n";

    #[test]
    fn text_written_into_a_buffer_argument_is_followed_from_the_buffer() {
        let (followed, _) = run(&[("src/token.rs", TOKEN)]);
        let signature = followed
            .made
            .iter()
            .position(|m| m.object == Object::Signature)
            .unwrap();
        let reached: Vec<&Reached> = followed
            .reached
            .iter()
            .filter(|r| r.made == signature)
            .collect();
        assert_eq!(reached.len(), 1, "{followed:#?}");
        let at = reached[0];
        assert_eq!(at.sink, Sink::Header("AUTHORIZATION".to_string()));
        assert_eq!(at.fact.encoding, Encoding::Base64Url);
        // `Bearer ` is written around it; the rest of the token is not
        // counted, and the steps say so.
        assert_eq!(at.fact.embedded, Some(7));
        let trail = at.fact.steps.join(" | ");
        assert!(
            trail.contains("written into a buffer; what else the buffer holds is not counted"),
            "{trail}"
        );
        assert!(
            trail.contains(
                "written by encode_buf into the buffer it was given, in build at src/token.rs:20"
            ),
            "{trail}"
        );
        // The buffer is signed before the signature is written into it:
        // that earlier use does not carry the signature.
        assert!(
            !followed.lost.iter().any(|l| l.made == signature),
            "{:#?}",
            followed.lost
        );
    }

    #[test]
    fn a_value_assigned_to_a_field_is_read_from_that_field_and_an_operator_is_not_silent() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nimpl Row {\n    fn fill(&mut self, seed: Seed) {\n        let pair = KeyPair::from_seed(seed);\n        self.public = hex::encode(pair.pk);\n        let both = pair.sk + 1;\n    }\n    fn send(&self, request: Request) -> Request {\n        request.header(X_KEY, self.public.clone())\n    }\n}\n",
        )]);
        assert_eq!(followed.reached.len(), 1, "{followed:#?}");
        assert_eq!(followed.reached[0].sink, Sink::Header("X_KEY".to_string()));
        assert!(followed
            .lost
            .iter()
            .any(|l| l.at == "used in an operator" && l.line == 7));
    }

    #[test]
    fn a_header_map_the_system_wrote_itself_is_still_where_a_header_is_set() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::KeyPair;\n\nimpl OwnHeaderMap {\n    pub fn insert(&mut self, name: Name, value: Value) {\n        self.0.insert(name, value);\n    }\n}\n\nfn f(seed: Seed) -> OwnHeaderMap {\n    let mut headers = OwnHeaderMap::new();\n    headers.insert(X_KEY, hex::encode(KeyPair::from_seed(seed).pk));\n    headers\n}\n",
        )]);
        assert_eq!(followed.reached.len(), 1, "{followed:#?}");
        assert_eq!(followed.reached[0].line, 11);
        assert!(followed.lost.is_empty(), "{:#?}", followed.lost);
    }

    #[test]
    fn a_method_called_on_what_another_type_s_constructor_returned_is_not_a_source() {
        let (followed, _) = run(&[(
            "src/a.rs",
            "use ed25519_compact::Noise;\n\nfn f(bytes: &[u8]) {\n    let rsa = RsaKeyPair::from_pkcs8(bytes)?;\n    let a = rsa.public_key();\n    let ed = ed25519_compact::SecretKey::from_der(bytes)?;\n    let b = ed.public_key();\n}\n",
        )]);
        let lines: Vec<u32> = followed.made.iter().map(|m| m.line).collect();
        assert_eq!(lines, [7]);
    }

    #[test]
    fn literal_text_of_a_format_string_is_counted_without_its_placeholders() {
        assert_eq!(literal_characters("v1a,{}"), 4);
        assert_eq!(literal_characters("{version},{}"), 1);
        assert_eq!(literal_characters("{{}} {name:?}"), 3);
        assert_eq!(literal_characters(""), 0);
    }

    #[test]
    fn encodings_by_the_words_in_a_name() {
        assert_eq!(encoding_named("STANDARD"), Some(Encoding::Base64));
        assert_eq!(encoding_named("URL_SAFE_NO_PAD"), Some(Encoding::Base64Url));
        assert_eq!(
            encoding_named("B64_URL_SAFE_NO_PAD"),
            Some(Encoding::Base64Url)
        );
        assert_eq!(encoding_named("hex_encode"), Some(Encoding::Hex));
        assert_eq!(encoding_named("serializer"), None);
    }
}
