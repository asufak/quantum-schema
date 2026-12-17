//! pqtrace v0.4 as a table.
//!
//! One row per stage (section 6 of the method) and one per kind of
//! entry an artefact holds. The wording of purposes and exit criteria
//! is the method's, shortened where it could be without changing what
//! is required. Where this table and the method differ the method is
//! right.

/// The edition of the method this table was taken from.
pub const METHOD: &str = "pqtrace 0.4";

/// The same edition under the name the method had until 17 December 2026.
/// Work saved under it is opened and carries the new name from then on.
pub const FORMER_NAME: &str = "PQ-Trace 0.4";

/// Who signs a stage (method, section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    SystemOwner,
    Assessor,
    Implementer,
    Reviewer,
}

impl Role {
    pub const ALL: [Role; 4] = [
        Role::SystemOwner,
        Role::Assessor,
        Role::Implementer,
        Role::Reviewer,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Role::SystemOwner => "system_owner",
            Role::Assessor => "assessor",
            Role::Implementer => "implementer",
            Role::Reviewer => "reviewer",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Role::SystemOwner => "System owner",
            Role::Assessor => "Assessor",
            Role::Implementer => "Implementer",
            Role::Reviewer => "Reviewer",
        }
    }
}

/// One stage of the method.
#[derive(Debug)]
pub struct Stage {
    pub number: u8,
    pub name: &'static str,
    pub purpose: &'static str,
    /// What the stage requires to be done, one sentence each.
    pub activities: &'static [&'static str],
    pub artefact: &'static str,
    /// What must hold for one use before it leaves the stage.
    pub exit_use: &'static [&'static str],
    /// What must hold for the system.
    pub exit_system: &'static [&'static str],
    /// Every role named signs.
    pub signs: &'static [Role],
}

/// Whose an entry is (method, section 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Read-only analysis. An assistant records it; it is an assertion
    /// until a person has checked it.
    Analysis,
    /// A judgement. Only a named person makes it.
    Decision,
    /// Something supposed so that analysis can go on before a decision.
    /// Every finding that rests on it is Conditional.
    Assumption,
    /// Something that happened or holds outside the files: a
    /// deployment, a measurement, what the programme requires. Recorded
    /// as a named person reports it, or from a cited file.
    World,
}

impl Who {
    pub fn word(self) -> &'static str {
        match self {
            Who::Analysis => "analysis",
            Who::Decision => "decision",
            Who::Assumption => "assumption",
            Who::World => "world",
        }
    }
}

/// Whether an entry belongs to the system or to one use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    System,
    Use,
    /// The entry that brings a use into being.
    NewUse,
}

/// Whether an entry cites lines of the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cites {
    Must,
    May,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Text,
    /// One of the listed words.
    Choice(&'static [&'static str]),
    /// A whole number.
    Number,
    /// A day, `YYYY-MM-DD`.
    Date,
    /// The identifier of an entry of one of these kinds, in the same use.
    Entry(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    pub is: Type,
    pub required: bool,
    pub what: &'static str,
}

const fn must(name: &'static str, is: Type, what: &'static str) -> Field {
    Field {
        name,
        is,
        required: true,
        what,
    }
}

const fn may(name: &'static str, is: Type, what: &'static str) -> Field {
    Field {
        name,
        is,
        required: false,
        what,
    }
}

/// One kind of entry.
#[derive(Debug)]
pub struct Kind {
    pub name: &'static str,
    pub stage: u8,
    pub scope: Scope,
    pub who: Who,
    pub cites: Cites,
    pub what: &'static str,
    pub fields: &'static [Field],
}

impl Kind {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }
}

use Type::{Choice, Date, Entry, Number, Text};

pub const YES_NO: &[&str] = &["yes", "no"];
pub const CLASSES: &[&str] = &["A", "B", "C", "D"];
pub const PROGRAMME_INPUTS: &[&str] = &[
    "mandated_deadlines",
    "algorithm_profile",
    "validated_modules",
    "who_accepts_risk",
    "supplier_roadmaps",
];
/// The asset sources of stage 2, in the method's order.
pub const ASSET_SOURCES: &[&str] = &[
    "dependencies",
    "source_code",
    "documentation",
    "build_pipeline",
    "configuration",
    "certificates_and_keys",
    "protocols_and_formats",
    "observed_traffic",
    "runtime_logs",
    "hardware_and_services",
    "operational_technology",
    "binaries_without_source",
    "suppliers",
    "stored_data",
];
/// The asset sources that are observation of a running system
/// (method 4.1, rule 4).
pub const OBSERVED_SOURCES: &[&str] = &["observed_traffic", "runtime_logs"];
pub const ROLES_OF_USE: &[&str] = &[
    "key_establishment",
    "public_key_encryption",
    "signature",
    "symmetric_encryption",
    "hashing",
    "other",
];
pub const SIDES: &[&str] = &["produces", "consumes", "initiates", "responds"];
pub const RUNGS: &[&str] = &[
    "measured_exchange",
    "peer_advertised",
    "deployed_configuration",
    "source_code",
    "lock_file",
    "sample_configuration",
    "documentation",
];
pub const OBJECTS: &[&str] = &[
    "public_key",
    "private_key",
    "signature",
    "ciphertext",
    "key_share",
    "shared_secret",
    "certificate",
    "certificate_chain",
];
/// The steps an object is followed through, and after them the side
/// paths (method, stage 3).
pub const STEPS: &[&str] = &[
    "creation",
    "encoding",
    "validation",
    "transport",
    "persistence",
    "retrieval",
    "verification",
    "logging",
    "replication",
    "backup",
    "caching",
    "queuing",
    "embedding",
];
pub const SIDE_PATHS: &[&str] = &[
    "logging",
    "replication",
    "backup",
    "caching",
    "queuing",
    "embedding",
];
pub const ENCODINGS: &[&str] = &[
    "raw",
    "hex",
    "base64",
    "base64url",
    "base32",
    "pem",
    "der",
    "unknown",
];
pub const OPERATORS: &[&str] = &["exactly", "at_most", "at_least"];
pub const UNITS: &[&str] = &["bytes", "characters", "bits"];
pub const STOP_REASONS: &[&str] = &[
    "boundary",
    "external_party",
    "opaque_component",
    "run_time_choice",
    "unsupported_form",
    "generic_container",
    "effort_limit",
    "not_attempted",
];
pub const DISPOSITIONS: &[&str] = &[
    "migrate", "retire", "isolate", "delegate", "redesign", "await", "accept",
];
pub const IMPACT_CLASSES: &[&str] = &[
    "I1", "I2", "I3", "I4", "I5", "I6", "I7", "I8", "I9", "I10", "I11", "I12", "I13", "I14",
];
/// What each impact class asks, shortened (method, section 5).
pub const IMPACT_QUESTIONS: &[&str] = &[
    "Capacity: does every buffer, field, column, cache entry, queue message and file format that holds the object have room?",
    "Length representation: can every length prefix, counter and index represent the new size?",
    "Encoding: after hex, Base64, DER, JSON or container encoding, does it still fit, and is the unit right?",
    "Transport limits: does it stay within message, header, cookie, URL, frame and packet limits, including intermediaries'?",
    "Interface shape: does the target offer the same operations? A KEM is not a call-for-call replacement for Diffie-Hellman.",
    "State and lifecycle: does the target need state between operations, limits on uses, or different key handling?",
    "Performance and resources: are CPU, memory, stack, bandwidth and storage acceptable, measured on the real target?",
    "Negotiation and downgrade: can peers agree on the target, and can an attacker force them back?",
    "Interoperability: will every peer, client version, library, hardware module and intermediary handle the object?",
    "Hybrid composition: is the combination specified exactly and registered, with no key reused as a component?",
    "Implementation assurance: is the implementation validated as policy requires, tested and reviewed for side channels?",
    "Stored data and long-lived artefacts: what already-protected data, certificates or signatures depend on the old algorithm?",
    "Framing and protocol dynamics: does code assume the object arrives in one packet or read, or cross a budget, ratio or timer?",
    "Prerequisites: does the target need a newer protocol version, library, hardware or operating system than is deployed?",
];
pub const SIZE_CLASSES: &[&str] = &["I1", "I2", "I3", "I4", "I13"];
pub const PARTIES: &[&str] = &["own_system", "peer_or_supplier", "third_party_network"];
pub const ROLLOUT_STEPS: &[&str] = &["R0", "R1", "R2", "R3", "R4", "R5", "R6", "R7", "R8"];
/// The checks of stage 9, in the method's order.
pub const CHECKS: &[&str] = &[
    "re_analysis",
    "correctness",
    "boundary",
    "negative",
    "interoperability",
    "real_path",
    "downgrade",
    "non_upgrade",
    "performance",
    "rollback",
    "security_review",
    "hidden_dependencies",
];
pub const AGILITY_QUESTIONS: &[&str] = &[
    "identifier_stored_and_authenticated",
    "choices_and_limits_in_one_place",
    "widths_specific_to_one_algorithm",
    "disable_without_release",
    "time_taken_and_largest_delay",
    "who_would_block_the_next_change",
];
const FINDINGS: &[&str] = &["size_finding", "impact"];

pub const KINDS: &[Kind] = &[
    // Stage 1
    Kind {
        name: "system",
        stage: 1,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "What is assessed. The revision is taken by the server from the files.",
        fields: &[
            must("name", Text, "The system's name."),
            must("repositories", Text, "Its repositories, as far as the files or the user say."),
        ],
    },
    Kind {
        name: "component",
        stage: 1,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One component, inside the boundary or outside it. An exclusion needs a reason.",
        fields: &[
            must("name", Text, "The component."),
            must("boundary", Choice(&["inside", "outside"]), "Whether it is assessed."),
            may("reason", Text, "Why it is outside. Needed when it is."),
        ],
    },
    Kind {
        name: "external_party",
        stage: 1,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One party outside the system that it exchanges cryptographic objects with. If there is none, record that once with none_because.",
        fields: &[
            may("name", Text, "The party: a peer, a client population, a supplier, a network."),
            may("exchanges", Text, "Which objects pass between them: keys, signatures, certificates, tokens."),
            may("none_because", Text, "In place of the two above: why the system has no external party."),
        ],
    },
    Kind {
        name: "programme_input",
        stage: 1,
        scope: Scope::System,
        who: Who::World,
        cites: Cites::May,
        what: "One of the five inputs the surrounding programme supplies (method 1.3). Record each, with its value as a person gives it, or as missing.",
        fields: &[
            must("input", Choice(PROGRAMME_INPUTS), "Which input."),
            may("value", Text, "What the programme says."),
            may("missing", Choice(YES_NO), "yes when nobody could say. A missing input is a result."),
        ],
    },
    Kind {
        name: "threat_assumption",
        stage: 1,
        scope: Scope::System,
        who: Who::Decision,
        cites: Cites::May,
        what: "What advances, quantum or classical, the organisation plans against. Not to be limited to quantum computers alone.",
        fields: &[must("assumption", Text, "The assumption, in the person's words.")],
    },
    Kind {
        name: "planning_horizon",
        stage: 1,
        scope: Scope::System,
        who: Who::Decision,
        cites: Cites::May,
        what: "The planning horizon Z. The method recommends no default. decided_by is who chose it.",
        fields: &[
            must("year", Number, "The year."),
            must("probability", Text, "The probability assumed for that year."),
            must("source", Text, "The source and edition it was taken from."),
        ],
    },
    Kind {
        name: "reduced_path",
        stage: 1,
        scope: Scope::System,
        who: Who::Decision,
        cites: Cites::May,
        what: "In place of a planning horizon: the reduced path of section 9 is declared. Stage 4 then ranks by ordinal scores.",
        fields: &[must("reason", Text, "Why no defensible Z can be set.")],
    },
    Kind {
        name: "deadline",
        stage: 1,
        scope: Scope::System,
        who: Who::World,
        cites: Cites::May,
        what: "A mandated deadline D that applies to the system, or the statement that none applies. Recorded apart from Z and never relaxing it.",
        fields: &[
            must("applies", Choice(YES_NO), "no records that no mandated deadline applies."),
            may("covers", Text, "What the deadline covers."),
            may("date", Date, "The latest completion date."),
            may("source", Text, "The mandate it comes from."),
        ],
    },
    Kind {
        name: "reading_threshold",
        stage: 1,
        scope: Scope::System,
        who: Who::Decision,
        cites: Cites::May,
        what: "The number of files up to which every file must be read in full. 300 if none is set (method, stage 2).",
        fields: &[must("files", Number, "The threshold.")],
    },
    // Stage 2
    Kind {
        name: "asset_source",
        stage: 2,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One of the fourteen asset sources, marked examined or not examined. A source an assistant cannot reach (traffic, logs, hardware) is recorded as not examined: that is a result.",
        fields: &[
            must("source", Choice(ASSET_SOURCES), "Which source."),
            must("examined", Choice(YES_NO), "Whether it was examined."),
            must("note", Text, "What was looked at, or why it was not."),
        ],
    },
    Kind {
        name: "package",
        stage: 2,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::Must,
        what: "A dependency that performs cryptography. A package that is not built is recorded and is not a use.",
        fields: &[
            must("name", Text, "The package."),
            may("version", Text, "Its resolved version."),
            must("brought_in_by", Text, "Which dependency brings it in, or `direct`."),
            must("built", Choice(&["built", "not_built", "unknown"]), "Whether it is part of the built system."),
        ],
    },
    Kind {
        name: "use",
        stage: 2,
        scope: Scope::NewUse,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One cryptographic operation that can be migrated on its own. The producing and the consuming side of the same object are separate entries. Cite the lines, or name who reported it.",
        fields: &[
            may("id", Text, "A short name for the use, such as `token-signing` or `tls-key-exchange-client`. Given one if left out."),
            must("algorithm", Text, "The algorithm, as the system names it."),
            may("parameters", Text, "Key size, curve or parameter set."),
            must("role", Choice(ROLES_OF_USE), "What the operation is."),
            must("side", Choice(SIDES), "Which side of the object this entry is."),
            must("negotiated", Choice(YES_NO), "Whether the algorithm is agreed with a peer at run time."),
            must("component", Text, "The library, service or code that performs it."),
            must("protects", Text, "What data or decision it protects."),
            must("protected_for", Text, "How long that must stay protected, with where that is stated; or `unknown`."),
            must("provisional_class", Choice(CLASSES), "A: key establishment and public-key encryption. B: signatures that are long-lived or cannot be replaced in the field. C: signatures for live authentication. D: symmetric ciphers and hashes. Used only to order the work."),
            may("rung", Choice(RUNGS), "What the entry rests on (method 4.1, rule 5). Default source_code. Only the first two are observation."),
        ],
    },
    Kind {
        name: "not_read",
        stage: 2,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "Files not read in full, with the reason. Needed for every such file when the files number no more than the threshold.",
        fields: &[
            must("under", Text, "A path, or the start of one, that the reason covers."),
            must("reason", Text, "Why they were not read."),
        ],
    },
    Kind {
        name: "contradiction",
        stage: 2,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "Two sources that disagree: code against documentation, static against observed. Both are kept (method 4.1, rule 3).",
        fields: &[
            must("about", Text, "What they disagree about."),
            must("one_says", Text, "One side, with where."),
            must("other_says", Text, "The other side, with where."),
        ],
    },
    Kind {
        name: "completeness_estimate",
        stage: 2,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "How complete the inventory is thought to be, and on what basis.",
        fields: &[
            must("estimate", Text, "The estimate."),
            must("basis", Text, "What it rests on."),
        ],
    },
    // Stage 3
    Kind {
        name: "step",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::Must,
        what: "One place an object of the use passes through. Follow each object through creation, encoding, validation, transport, persistence, retrieval and verification, and the side paths.",
        fields: &[
            must("object", Choice(OBJECTS), "Which object."),
            must("step", Choice(STEPS), "Which step this is."),
            must("happens", Text, "What the cited lines do with the object."),
            must("encoding", Choice(ENCODINGS), "The form the object has here."),
            may("size_today", Number, "The size of one object today, in bytes before encoding. Your statement; it is recorded as such."),
            may("count", Number, "How many of the object occur here per transaction. Default 1."),
            may("around", Number, "When the object is embedded in a larger value: the size of everything else in that value, in the unit of the limit it meets."),
            may("whole_assumed", Choice(&["yes", "no", "unknown"]), "Whether the code assumes the object arrives whole in one packet, read or record."),
        ],
    },
    Kind {
        name: "constraint",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "A limit the object meets at a step. Cite it with value, operator and unit; or name a default row of Annex A, on which a finding is Conditional; or, when you looked and the files state none, say so with none_found. Every step needs one of these. A fixed length and an upper bound are different operators.",
        fields: &[
            must("step", Entry(&["step"]), "The step it applies at."),
            may("operator", Choice(OPERATORS), "exactly, at_most or at_least."),
            may("value", Number, "The limit."),
            may("unit", Choice(UNITS), "Its unit. Never left to be guessed."),
            may("condition", Text, "When it applies, if not always."),
            may("default_row", Text, "In place of a cited limit: the id of a default limit, as the sizes tool lists them."),
            may("none_found", Text, "In place of a limit: where you looked for one at this step and found none."),
        ],
    },
    Kind {
        name: "collection",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::Must,
        what: "A place where many of the object are held or sent together: a list, batch, filter, queue or cache. One object often fits where a collection does not.",
        fields: &[
            must("holds", Text, "What is held together, and where."),
            may("largest", Number, "The largest number the system allows or expects."),
            must("bounded_by", Choice(&["count", "bytes", "unbounded", "unknown"]), "What bounds the container."),
        ],
    },
    Kind {
        name: "side_path",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One of the six side paths, marked followed, not applicable or unknown. Each must be marked.",
        fields: &[
            must("path", Choice(SIDE_PATHS), "Which side path."),
            must("status", Choice(&["followed", "not_applicable", "unknown"]), "How it stands."),
            must("note", Text, "What was found, why it does not apply, or what kept it from being followed."),
        ],
    },
    Kind {
        name: "stop",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "A point where the path leaves the boundary or cannot be followed. Unknown is a result; a guess is not.",
        fields: &[
            must("reason", Choice(STOP_REASONS), "One stop reason."),
            must("at", Text, "Where the path stops, and which object."),
        ],
    },
    Kind {
        name: "no_flow_map",
        stage: 3,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "The recorded reason why no flow map was produced for the use.",
        fields: &[must("reason", Text, "The reason.")],
    },
    // Stage 4
    Kind {
        name: "priority",
        stage: 4,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "X, Y, exposure and class for the use, each with its basis. Give years, or on the reduced path the levels. The server applies the risk test and the deadline test.",
        fields: &[
            may("x_years", Number, "X: how long what it protects must stay protected."),
            may("y_years", Number, "Y: how long migrating this use will take, with waiting outside the team's control."),
            may("x_level", Choice(&["low", "medium", "high"]), "X on the reduced path."),
            may("y_level", Choice(&["low", "medium", "high"]), "Y on the reduced path."),
            must("x_basis", Text, "What X rests on."),
            must("y_basis", Text, "What Y rests on."),
            must("exposure", Text, "How reachable the use is to an attacker, and the damage if it is broken."),
            must("class", Choice(CLASSES), "The priority class."),
        ],
    },
    // Stage 5
    Kind {
        name: "disposition",
        stage: 5,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "What happens to the use. Each disposition needs its own fields; a refusal lists them.",
        fields: &[
            must("disposition", Choice(DISPOSITIONS), "One of the seven."),
            may("target", Text, "Migrate: the target algorithm and parameter set."),
            may("standard", Text, "Migrate: the standard that defines the target."),
            may("hybrid", Choice(YES_NO), "Migrate: whether the target is hybrid."),
            may("hybrid_reason", Text, "Migrate: why hybrid, or why not."),
            may("combination", Text, "Hybrid: the registered combination and its specification."),
            may("both_required", Choice(&["and", "or"]), "Hybrid: whether both parts are always required. `or` permits downgrade."),
            may("exit_policy", Text, "Hybrid: when the classical part would be removed, or that no removal is planned."),
            may("assurance_route", Text, "Migrate: the assurance required of the implementation."),
            may("peer_support", Text, "Migrate: whether peers and platforms support the target, and from which version."),
            may("fallback", Text, "Migrate: the fallback target."),
            may("date", Date, "Retire: the date."),
            may("reason", Text, "Accept: the risk and the reason."),
            may("review_date", Date, "Accept and Await: when it is looked at again."),
            may("awaited_from", Text, "Await: the outside body."),
            may("awaited", Text, "Await: the specific thing awaited."),
            may("watcher", Text, "Await: who watches for it."),
            may("preparatory_steps", Text, "Await: which of R0 to R2 are carried out meanwhile."),
            may("candidate", Text, "Await: the candidate target used for impact analysis, where one can be guessed."),
            may("replaced_by", Text, "Isolate, Delegate, Redesign: what replaces the protection."),
            may("provider", Text, "Isolate, Delegate, Redesign: who provides it."),
            may("owner_approval", Text, "Accept or Await for a class A or B use: the system owner who approved it."),
        ],
    },
    Kind {
        name: "working_assumption",
        stage: 5,
        scope: Scope::Use,
        who: Who::Assumption,
        cites: Cites::May,
        what: "Not a disposition. Supposes Migrate to a target so that impact analysis can go on before a person decides. Every finding that rests on it is Conditional.",
        fields: &[must("target", Text, "A target the sizes tool lists.")],
    },
    // Stage 6
    Kind {
        name: "size_finding",
        stage: 6,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "The object of one step against one constraint. Name the two; the server takes the new size from its table, applies the encoding and the count, and records the size before, the size after, the margin and the status.",
        fields: &[
            must("step", Entry(&["step"]), "The step."),
            must("constraint", Entry(&["constraint"]), "The constraint."),
            must("class", Choice(SIZE_CLASSES), "The impact class the comparison belongs to."),
            must("party", Choice(PARTIES), "Who can fix it."),
        ],
    },
    Kind {
        name: "impact",
        stage: 6,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One impact class checked for the use: a finding, not applicable with a reason, or deferred with a reason and the later stage that will check it.",
        fields: &[
            must("class", Choice(IMPACT_CLASSES), "The impact class."),
            must("result", Choice(&["finding", "no_impact", "not_applicable", "deferred"]), "What the check came to."),
            must("reason", Text, "The finding, or why the class does not apply or is deferred."),
            may("deferred_to", Number, "Deferred: the stage, 7 to 10, that will check it."),
            may("party", Choice(PARTIES), "Finding: who can fix it."),
        ],
    },
    Kind {
        name: "challenge",
        stage: 6,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "The attempt to disprove a finding or a `no impact`: a path that avoids the constraint, a configuration that changes the limit, an object that was missed.",
        fields: &[
            must("finding", Entry(FINDINGS), "The finding challenged."),
            must("attempt", Text, "What was tried."),
            must("outcome", Choice(&["stands", "changed", "withdrawn"]), "How it came out. `changed`: record the corrected finding first and name it in corrected_by. `withdrawn`: the server withdraws the finding."),
            may("corrected_by", Entry(FINDINGS), "Changed: the finding that now holds in place of the one challenged. For a size, record a step or limit with the right value and a size_finding on it."),
        ],
    },
    Kind {
        name: "no_conforming_target",
        stage: 6,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "No target in the required profile satisfies a constraint that cannot be changed. The use returns to stage 5.",
        fields: &[
            must("constraint", Entry(&["constraint"]), "The constraint."),
            must("reason", Text, "Why no target fits and the constraint cannot change."),
        ],
    },
    Kind {
        name: "incidental",
        stage: 6,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::Must,
        what: "A defect met while tracing that has nothing to do with migration. Listed apart and passed to the system owner.",
        fields: &[must("defect", Text, "What it is.")],
    },
    // Stage 7
    Kind {
        name: "plan_step",
        stage: 7,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One step of the plan for the use, in the rollout sequence. A draft until the system owner and the Reviewer sign.",
        fields: &[
            must("rollout_step", Choice(ROLLOUT_STEPS), "R0 prepare, R1 make room, R2 make replaceable, R3 enable, R4 produce, R5 observe, R6 require, R7 retire, R8 remove hybrid."),
            must("change", Text, "What is changed."),
            must("prerequisites", Text, "What must be in place first."),
            must("test_evidence", Text, "The test evidence required."),
            must("rollback_trigger", Text, "A measurable condition."),
            must("rollback_procedure", Text, "How the step is undone."),
            may("covers", Text, "The identifiers of the findings this step answers, separated by spaces."),
        ],
    },
    Kind {
        name: "adoption_gate",
        stage: 7,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "What is measured at R5 and the threshold that permits moving to Require.",
        fields: &[
            must("measured", Text, "What is measured."),
            must("threshold", Text, "The threshold."),
        ],
    },
    Kind {
        name: "downgrade_policy",
        stage: 7,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "Until when classical-only is accepted, and what happens to peers that have not migrated by then.",
        fields: &[
            must("classical_until", Text, "Until when."),
            must("unmigrated_peers", Text, "What happens to them."),
        ],
    },
    Kind {
        name: "stored_data",
        stage: 7,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "How stored data and long-lived artefacts that depend on the old algorithm are handled (I12).",
        fields: &[
            must("handling", Choice(&["re_encrypt", "re_sign", "re_issue", "legacy_allowance", "accept", "none_exists"]), "The handling."),
            must("detail", Text, "What, and why."),
        ],
    },
    Kind {
        name: "outside_party",
        stage: 7,
        scope: Scope::Use,
        who: Who::Analysis,
        cites: Cites::May,
        what: "For a finding that someone else must fix: the party, how they will be engaged, and what happens if they do not act.",
        fields: &[
            must("finding", Entry(FINDINGS), "The finding."),
            must("party", Text, "The party."),
            must("engagement", Text, "How they will be engaged."),
            must("if_no_action", Text, "The fallback."),
        ],
    },
    Kind {
        name: "accepted_risk",
        stage: 7,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "A finding accepted and not planned for, with the deadline it is traded against.",
        fields: &[
            must("finding", Entry(FINDINGS), "The finding accepted."),
            must("reason", Text, "Why."),
            must("traded_against", Text, "The deadline it is traded against."),
        ],
    },
    Kind {
        name: "rehearsal",
        stage: 7,
        scope: Scope::Use,
        who: Who::World,
        cites: Cites::May,
        what: "The sequence exercised in a non-production environment, and the result. Needed before any use passes R3.",
        fields: &[
            must("environment", Text, "Where it was exercised."),
            must("result", Text, "What happened."),
        ],
    },
    Kind {
        name: "disorderly_transition",
        stage: 7,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "What would be done if the old algorithm had to be abandoned at short notice. A draft until signed.",
        fields: &[must("plan", Text, "The section.")],
    },
    // Stage 8
    Kind {
        name: "approval",
        stage: 8,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "The system owner's approval of R6 or R8 before it runs, given against the measured adoption gate.",
        fields: &[
            must("rollout_step", Choice(&["R6", "R8"]), "The step approved."),
            must("against", Text, "The measurement it was given against."),
        ],
    },
    Kind {
        name: "deployment",
        stage: 8,
        scope: Scope::Use,
        who: Who::World,
        cites: Cites::May,
        what: "What was deployed where and when for one rollout step, or that it was rolled back and why.",
        fields: &[
            must("rollout_step", Choice(ROLLOUT_STEPS), "The step."),
            must("plan_step", Entry(&["plan_step"]), "The plan step it carries out."),
            must("deployed", Text, "What was deployed, and where."),
            must("on", Date, "When."),
            must("outcome", Choice(&["deployed", "rolled_back"]), "How the step ended."),
            may("reason", Text, "Rolled back: why."),
        ],
    },
    // Stage 9
    Kind {
        name: "check",
        stage: 9,
        scope: Scope::Use,
        who: Who::World,
        cites: Cites::May,
        what: "One of the twelve checks for one completed rollout step. Undecided is not a pass.",
        fields: &[
            must("rollout_step", Choice(ROLLOUT_STEPS), "The step validated."),
            must("check", Choice(CHECKS), "Which check."),
            must("result", Choice(&["pass", "fail", "undecided", "not_applicable"]), "How it ended."),
            must("evidence", Text, "The evidence, or why the check does not apply or could not be decided."),
        ],
    },
    Kind {
        name: "check_accepted",
        stage: 9,
        scope: Scope::Use,
        who: Who::Decision,
        cites: Cites::May,
        what: "The system owner's acceptance of a failed or undecided check, with the reason.",
        fields: &[
            must("rollout_step", Choice(ROLLOUT_STEPS), "The step."),
            must("check", Choice(CHECKS), "The check."),
            must("reason", Text, "Why it is accepted."),
        ],
    },
    // Stage 10
    Kind {
        name: "schedule",
        stage: 10,
        scope: Scope::System,
        who: Who::Decision,
        cites: Cites::May,
        what: "The stated schedules: refreshing the inventory, and reviewing standards, deadlines, guidance and Z.",
        fields: &[
            must("inventory_refresh", Text, "How often, and on which releases."),
            must("standards_review", Text, "How often."),
        ],
    },
    Kind {
        name: "review",
        stage: 10,
        scope: Scope::System,
        who: Who::World,
        cites: Cites::May,
        what: "A scheduled review that took place, or a lesson recorded after a rollout.",
        fields: &[
            must("reviewed", Text, "What was reviewed, or the lesson."),
            must("on", Date, "When."),
        ],
    },
    Kind {
        name: "agility",
        stage: 10,
        scope: Scope::System,
        who: Who::Analysis,
        cites: Cites::May,
        what: "One question of the agility check, answered with an evidence class.",
        fields: &[
            must("question", Choice(AGILITY_QUESTIONS), "Which question."),
            must("answer", Text, "The answer."),
            must("evidence", Choice(&["E0", "E1", "E2", "E3"]), "How well it is supported. An assistant's own reading is E3."),
        ],
    },
];

/// A question for a person, recorded at any stage in place of a
/// decision the assistant may not make.
pub const QUESTION: Kind = Kind {
    name: "question",
    stage: 0,
    scope: Scope::System,
    who: Who::Analysis,
    cites: Cites::May,
    what: "A question for a person, in place of a decision that is theirs. Say what you found that bears on it. It stays open until an entry of that kind is recorded as decided by a named person.",
    fields: &[
        must("about", Text, "The kind of entry that would answer it, for example `disposition`."),
        must("question", Text, "The question, as you would put it to the person."),
        must("found", Text, "What the assessment has found that bears on the answer."),
        may("proposal", Text, "What you would propose. It is a proposal and decides nothing."),
        may("asked", Choice(YES_NO), "yes once it has been put to the person and they could not answer yet. It then waits behind the others."),
    ],
};

pub fn kind(name: &str) -> Option<&'static Kind> {
    if name == QUESTION.name {
        return Some(&QUESTION);
    }
    KINDS.iter().find(|kind| kind.name == name)
}

pub fn kinds_of(stage: u8) -> impl Iterator<Item = &'static Kind> {
    KINDS.iter().filter(move |kind| kind.stage == stage)
}

pub const STAGES: &[Stage] = &[
    Stage {
        number: 1,
        name: "Scope",
        purpose: "Fix what is being assessed, why, and under what assumptions.",
        activities: &[
            "Record the system name, its repositories and exact revisions.",
            "Record the boundary: components inside, components outside, and every external party the system exchanges cryptographic objects with.",
            "Record the five programme inputs of section 1.3, or that each is missing.",
            "Record the threat assumption, which must not be limited to quantum computers alone.",
            "Record the planning horizon Z as a year, the probability assumed for it, the source and edition, and who chose it; or declare the reduced path.",
            "Record every mandated deadline D apart from Z, with its source.",
        ],
        artefact: "Scope record",
        exit_use: &[],
        exit_system: &[
            "Every external party is named.",
            "Every exclusion has a reason.",
            "Z is recorded, or the reduced path is declared.",
            "Every applicable deadline D is recorded with its source.",
            "Missing programme inputs are listed.",
        ],
        signs: &[Role::SystemOwner],
    },
    Stage {
        number: 2,
        name: "Inventory",
        purpose: "Find every use of cryptography inside the boundary, and what each one protects.",
        activities: &[
            "Examine each of the fourteen asset sources, or record it as not examined. Start with the dependencies where there is a manifest and a lock file.",
            "Record one entry per operation and per side: signer and verifier, each end of a key exchange, are separate.",
            "Split uses whose parts move separately: in TLS, key exchange and certificate verification are separate entries.",
            "For each cryptographic package record which dependency brings it in and whether it is built.",
            "Cross-check static sources against observed ones, and documentation against code; record disagreements as contradictions.",
            "Where the files number no more than the threshold, read every one in full or list it as not read with a reason.",
        ],
        artefact: "Cryptographic inventory",
        exit_use: &["The entry has a role, a negotiated flag, a protected-asset lifetime, a provisional class and an evidence class."],
        exit_system: &[
            "Every asset source is marked examined or not examined.",
            "A completeness estimate is recorded.",
        ],
        signs: &[Role::Assessor],
    },
    Stage {
        number: 3,
        name: "Trace",
        purpose: "For each quantum-vulnerable use, find everywhere its objects travel and every limit they meet.",
        activities: &[
            "Take the uses in order of provisional class, top tier first.",
            "Follow each object type through creation, encoding, validation, transport, persistence, retrieval and verification.",
            "Follow the side paths: logging, replication, backup, caching, queuing, and embedding in URLs, cookies or headers.",
            "At each step record each constraint with operator, value, unit and condition; a fixed length and an upper bound are distinguished.",
            "Record any assumption that the object arrives whole, how many occur per transaction, every place many are held together, and every place the object is embedded in a larger value.",
            "Record each point where the path leaves the boundary or cannot be followed, with one stop reason.",
        ],
        artefact: "Flow map",
        exit_use: &[
            "The use has a flow map, or a recorded reason why none was produced.",
            "Every link has an evidence class.",
            "Side paths are each marked followed, not applicable or unknown.",
        ],
        exit_system: &[],
        signs: &[Role::Assessor],
    },
    Stage {
        number: 4,
        name: "Prioritise",
        purpose: "Decide what must move first.",
        activities: &[
            "For each quantum-vulnerable use estimate X, how long what it protects must stay protected, and Y, how long migrating it will take, with waiting outside the team's control.",
            "Estimate exposure and severity.",
            "Apply the risk test (X + Y against the time to Z) and the deadline test (Y against the time to D). A use is urgent if either says so.",
            "Assign the priority class; within a class, rank by X.",
            "Revise when stages 5 and 6 change the migration-time estimate.",
        ],
        artefact: "Priority register",
        exit_use: &[
            "The use has a class.",
            "X and Y have a stated basis.",
        ],
        exit_system: &[],
        signs: &[Role::SystemOwner],
    },
    Stage {
        number: 5,
        name: "Decide disposition",
        purpose: "Decide what happens to each use. Replacement is one option among several.",
        activities: &[
            "Record one disposition for each use: migrate, retire, isolate or tunnel, delegate, redesign, await or accept.",
            "For Migrate record the target and its standard, hybrid or not and why, the assurance route, peer support and a fallback.",
            "For a hybrid target record the registered combination, whether both parts are always required, and the exit policy.",
            "For Await record the body and the thing awaited, who watches, a review date and the preparatory steps.",
        ],
        artefact: "Disposition register",
        exit_use: &[
            "The use has a disposition.",
            "Every Migrate row has a target, a fallback and, if hybrid, a cited combination and an exit policy.",
            "Every Retire and Accept row has a date.",
            "Every Await row names the awaited condition, its watcher, a review date and the preparatory steps.",
            "Every Isolate, Delegate and Redesign row names what replaces the protection and who provides it.",
            "Every Accept or Await row for a class A or B use is individually approved by the system owner.",
        ],
        exit_system: &[],
        signs: &[Role::SystemOwner],
    },
    Stage {
        number: 6,
        name: "Analyse impact",
        purpose: "Predict what breaks under the chosen disposition.",
        activities: &[
            "Take the new object sizes from the defining standard or Annex C, never from memory. For variable-length objects use the maximum.",
            "Recompute the size at each step of the flow map, applying each encoding and the count per transaction.",
            "Compare against each constraint and record a finding for each violation, with the arithmetic shown.",
            "Check every remaining impact class and record a finding, not applicable with a reason, or deferred with a reason and the later stage.",
            "Give each finding a status and a remediating party.",
            "Before sign-off, try to disprove each Established or Provisional finding and each `no impact found`, and record the attempt.",
            "List defects that have nothing to do with migration apart, as incidental findings.",
        ],
        artefact: "Impact report with coverage statement",
        exit_use: &[
            "All fourteen impact classes are checked, marked not applicable, or deferred to a named stage.",
            "Every Provisional finding lists the lines to be read.",
            "Every Conditional finding lists its assumptions.",
            "Each Established, Provisional and `no impact found` finding has a recorded challenge.",
            "A finding that its challenge changed is replaced by the corrected one.",
        ],
        exit_system: &[],
        signs: &[Role::Reviewer],
    },
    Stage {
        number: 7,
        name: "Plan",
        purpose: "Turn dispositions and findings into an ordered, reversible sequence of changes.",
        activities: &[
            "Place each use's changes in the rollout sequence, R0 to R8.",
            "For each step state the change, its prerequisites, the test evidence required, a measurable rollback trigger and the rollback procedure.",
            "Define the adoption gate for R5 and the downgrade policy.",
            "Cover stored data and long-lived artefacts.",
            "For each finding someone else must fix, name the party, how they will be engaged, and the fallback.",
            "Rehearse the sequence outside production before any use passes R3.",
            "Write the disorderly-transition section.",
        ],
        artefact: "Migration plan",
        exit_use: &[
            "Every finding maps to a plan step or a recorded acceptance.",
            "Every step has its required test evidence, a rollback trigger and a rollback procedure.",
            "For a use going beyond R2: the adoption gate and the downgrade policy are defined, stored data has a stated handling, every finding with an outside remediating party names that party and a fallback, and the rehearsal has been run.",
        ],
        exit_system: &["The disorderly-transition section exists."],
        signs: &[Role::SystemOwner, Role::Reviewer],
    },
    Stage {
        number: 8,
        name: "Execute",
        purpose: "Make the changes, one rollout step at a time.",
        activities: &[
            "Follow the rollout sequence; pilot on non-critical systems first; deploy to a limited population before the whole.",
            "Make each step observable: log the algorithm used and the object lengths; surface truncation, rejection and fallback as errors.",
            "Record what was deployed where and when.",
            "Stop and roll back if a rollback trigger fires.",
        ],
        artefact: "Change log",
        exit_use: &["The step is fully deployed, or rolled back with the reason recorded."],
        exit_system: &[],
        signs: &[Role::Implementer],
    },
    Stage {
        number: 9,
        name: "Validate",
        purpose: "Prove that the step did what the plan said and nothing else broke.",
        activities: &[
            "For each completed step carry out the twelve checks, or mark each not applicable with a reason.",
            "End each check as pass, fail or undecided. Undecided is not a pass.",
        ],
        artefact: "Validation record",
        exit_use: &["Every check passes. A failed or undecided check blocks the step unless the system owner records acceptance of it, with the reason."],
        exit_system: &[],
        signs: &[Role::Reviewer],
    },
    Stage {
        number: 10,
        name: "Sustain",
        purpose: "Keep the system migrated and ready for the next change.",
        activities: &[
            "Refresh the inventory on a stated schedule and on every release that touches cryptography.",
            "Review changes to standards, deadlines, guidance and Z on a stated schedule.",
            "Revisit Accept and Retire dispositions on their dates.",
            "Record lessons after each rollout.",
            "Record the agility check: six questions, each answered with an evidence class.",
        ],
        artefact: "Sustainment record",
        exit_use: &[],
        exit_system: &["None; the stage is continuous. It is conformant while the schedule is being met."],
        signs: &[Role::SystemOwner],
    },
];

pub fn stage(number: u8) -> Option<&'static Stage> {
    STAGES.iter().find(|stage| stage.number == number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn there_are_ten_stages_in_order_each_signed_by_someone() {
        let numbers: Vec<u8> = STAGES.iter().map(|stage| stage.number).collect();
        assert_eq!(numbers, (1..=10).collect::<Vec<u8>>());
        for stage in STAGES {
            assert!(!stage.signs.is_empty(), "stage {}", stage.number);
            assert!(!stage.activities.is_empty(), "stage {}", stage.number);
            assert!(
                !(stage.exit_use.is_empty() && stage.exit_system.is_empty()),
                "stage {} has no exit criteria",
                stage.number
            );
        }
    }

    #[test]
    fn the_signing_roles_are_those_of_section_3() {
        let signed_by = |role: Role| -> Vec<u8> {
            STAGES
                .iter()
                .filter(|stage| stage.signs.contains(&role))
                .map(|stage| stage.number)
                .collect()
        };
        assert_eq!(signed_by(Role::SystemOwner), [1, 4, 5, 7, 10]);
        assert_eq!(signed_by(Role::Assessor), [2, 3]);
        assert_eq!(signed_by(Role::Implementer), [8]);
        assert_eq!(signed_by(Role::Reviewer), [6, 7, 9]);
    }

    #[test]
    fn every_kind_belongs_to_a_stage_and_names_are_not_repeated() {
        let mut names = BTreeSet::new();
        for kind in KINDS {
            assert!(stage(kind.stage).is_some(), "{}", kind.name);
            assert!(names.insert(kind.name), "{} is listed twice", kind.name);
            let mut fields = BTreeSet::new();
            for field in kind.fields {
                assert!(fields.insert(field.name), "{}.{}", kind.name, field.name);
                // Names the server itself reads on every entry.
                for taken in [
                    "kind",
                    "use",
                    "cite",
                    "decided_by",
                    "reported_by",
                    "replaces",
                ] {
                    assert_ne!(field.name, taken, "{}.{}", kind.name, field.name);
                }
                if let Type::Entry(kinds) = field.is {
                    for name in kinds {
                        assert!(
                            kind_exists(name),
                            "{}.{} refers to {name}",
                            kind.name,
                            field.name
                        );
                    }
                }
            }
        }
        for stage in STAGES {
            assert!(
                kinds_of(stage.number).next().is_some(),
                "stage {} records nothing",
                stage.number
            );
        }
    }

    fn kind_exists(name: &str) -> bool {
        kind(name).is_some()
    }

    #[test]
    fn judgements_are_decisions_and_analysis_is_not() {
        // Method 3.1: dispositions, accepting risk and the criteria are
        // a person's.
        for name in [
            "threat_assumption",
            "planning_horizon",
            "reduced_path",
            "priority",
            "disposition",
            "adoption_gate",
            "downgrade_policy",
            "accepted_risk",
            "approval",
            "check_accepted",
        ] {
            assert_eq!(kind(name).unwrap().who, Who::Decision, "{name}");
        }
        for name in [
            "use",
            "step",
            "constraint",
            "size_finding",
            "impact",
            "plan_step",
        ] {
            assert_eq!(kind(name).unwrap().who, Who::Analysis, "{name}");
        }
        assert_eq!(kind("working_assumption").unwrap().who, Who::Assumption);
    }

    #[test]
    fn the_lists_have_the_method_s_counts() {
        assert_eq!(ASSET_SOURCES.len(), 14);
        assert_eq!(IMPACT_CLASSES.len(), 14);
        assert_eq!(IMPACT_QUESTIONS.len(), 14);
        assert_eq!(STOP_REASONS.len(), 8);
        assert_eq!(DISPOSITIONS.len(), 7);
        assert_eq!(CHECKS.len(), 12);
        assert_eq!(SIDE_PATHS.len(), 6);
        assert_eq!(AGILITY_QUESTIONS.len(), 6);
        assert_eq!(ROLLOUT_STEPS.len(), 9);
        for path in SIDE_PATHS {
            assert!(STEPS.contains(path));
        }
    }
}
