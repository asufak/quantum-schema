//! Builds findings from sites and constraints (PQ-Trace stage 6).
//!
//! One finding per site and constraint. A finding is never established
//! here: the best it can be is provisional, and it is conditional as soon
//! as it rests on anything that is not in the pinned inputs.

use crate::{
    compare, comparison_text, encoded_size, encoding_word, grouped, parsed_bytes,
    postgres_btree_entry, postgres_btree_entry_text, signed, unit_word, Reference,
    POSTGRES_ENTRY_ASSUMPTIONS,
};
use qs_data::{pq_sizes, PqAlgorithm};
use qs_model::{
    Action, Constraint, ConstraintSource, Encoding, Finding, Location, Object, Operator,
    RemediatingParty, Site, SizeRow, Status, StopReason, Target, Unit,
};

/// A stop to add to the record. The caller gives it an id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewStop {
    pub reason: StopReason,
    pub location: Option<Location>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub stops: Vec<NewStop>,
}

/// How the object's size turns into the size that meets the limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The encoded object is compared directly.
    Direct,
    /// The object is the data of a PostgreSQL b-tree index entry, with
    /// this many characters of other text in the same value.
    PostgresEntry(u64),
    /// The object is the data of a MySQL index key.
    MySqlKey,
    /// The object follows a prefix of this many characters in a URL.
    Url(u64),
    /// The object is one part of a value whose whole length is checked,
    /// with this many characters of separators. The other parts are not
    /// counted, and the size today is not given: which algorithm signs
    /// such a value is chosen when the system runs.
    Part(u64),
    /// The object, followed from the call that makes it, sits inside a
    /// longer text: this many characters are written around it.
    Inside(u64),
}

fn object_word(object: Object) -> &'static str {
    match object {
        Object::PublicKey => "public key",
        Object::PrivateKey => "private key",
        Object::Signature => "signature",
        Object::Ciphertext => "ciphertext",
        Object::KeyShare => "key share",
        Object::SharedSecret => "shared secret",
        Object::Certificate => "certificate",
        Object::Container => "container",
    }
}

fn source_word(source: ConstraintSource) -> &'static str {
    match source {
        ConstraintSource::Code => "code",
        ConstraintSource::Schema => "schema",
        ConstraintSource::Config => "configuration",
        ConstraintSource::Documentation => "documentation",
        ConstraintSource::KnownTypesTable => "known-types table",
        ConstraintSource::DefaultLimitsTable => "default-limits table",
    }
}

fn mode_of(site: &Site, constraint: &Constraint) -> Mode {
    match constraint.table_row.as_deref() {
        Some("postgresql/btree_index_entry") => {
            Mode::PostgresEntry(site.multiplicity.overhead_per_entry.unwrap_or(0))
        }
        Some("mysql/innodb_index_key") => Mode::MySqlKey,
        // The engine records an embedding only where it read a URL. An
        // assistant may state one anywhere, and says what surrounds it.
        _ if site.action == Action::Embed && site.evidence.origin == qs_model::Origin::Engine => {
            Mode::Url(site.multiplicity.overhead_per_entry.unwrap_or(0))
        }
        _ if site.today.is_some()
            && site.multiplicity.collection.is_none()
            && site
                .multiplicity
                .overhead_per_entry
                .is_some_and(|extra| extra > 0) =>
        {
            Mode::Inside(site.multiplicity.overhead_per_entry.unwrap_or(0))
        }
        _ if site.action == Action::Validate
            && site.object != Object::Container
            && site.multiplicity.collection.is_none() =>
        {
            match site.multiplicity.overhead_per_entry {
                Some(separators) => Mode::Part(separators),
                None => Mode::Direct,
            }
        }
        _ => Mode::Direct,
    }
}

fn apply(mode: Mode, data: u64) -> u64 {
    match mode {
        Mode::Direct | Mode::MySqlKey => data,
        Mode::PostgresEntry(extra) => postgres_btree_entry(extra + data),
        Mode::Url(prefix) | Mode::Part(prefix) | Mode::Inside(prefix) => prefix + data,
    }
}

fn list(ids: &[String]) -> String {
    ids.join(", ")
}

/// A finding that could not be computed, saying what is missing.
fn unresolved(id: String, site: &Site, constraint: &Constraint, missing: String) -> Finding {
    Finding {
        id,
        use_id: site.use_id.clone(),
        site: site.id.clone(),
        constraints: vec![constraint.id.clone()],
        impact_class: "I1".to_string(),
        summary: Some(format!(
            "A {} meets a limit here, but its size at this site could not be computed.",
            object_word(site.object)
        )),
        sizes: Vec::new(),
        arithmetic: format!("Not computed: {missing}"),
        status: Status::Unresolved,
        lines_to_read: lines_to_read(site, &[constraint]),
        assumptions: Vec::new(),
        remediating_party: RemediatingParty::OwnSystem,
    }
}

fn lines_to_read(site: &Site, constraints: &[&Constraint]) -> Vec<Location> {
    let mut lines = vec![site.location.clone()];
    // The way the object came: a reader checks the site by walking it.
    for location in site.route.iter().flat_map(|route| &route.lines) {
        if !lines.contains(location) {
            lines.push(location.clone());
        }
    }
    for constraint in constraints {
        if let Some(location) = &constraint.location {
            if !lines.contains(location) {
                lines.push(location.clone());
            }
        }
    }
    lines
}

fn object_finding(
    id: String,
    site: &Site,
    constraint: &Constraint,
    all_constraints: &[Constraint],
    targets: &[&PqAlgorithm],
    reference: Option<&Reference>,
) -> Option<Finding> {
    // A target without this kind of object has nothing to say about the site.
    targets.first()?.size_of(site.object)?;

    let mut assumptions = Vec::new();
    let own_row = parsed_bytes(site, all_constraints);

    let encoding = match (site.encoding, reference.and_then(|r| r.text_encoding)) {
        (Encoding::Unknown, Some(borrowed)) => Some((borrowed, true)),
        (Encoding::Unknown, None) => None,
        (known, _) => Some((known, false)),
    };
    let part = matches!(mode_of(site, constraint), Mode::Part(_));
    let reference = if part { None } else { reference };
    // The call that makes the object says what it is today; a parse
    // elsewhere in the system is not consulted then.
    let reference = if site.today.is_some() {
        None
    } else {
        reference
    };
    let before_bytes = match (own_row, reference) {
        _ if part => Some((0, false)),
        (None, _) if site.today.is_some() => site.today.as_ref().map(|t| (t.bytes, false)),
        (Some(row), _) => Some((row.bytes, false)),
        (None, Some(r)) => Some((r.bytes, true)),
        (None, None) => None,
    };
    let ((encoding, borrowed_encoding), (before_bytes, borrowed_size)) = match (
        encoding,
        before_bytes,
    ) {
        (Some(e), Some(b)) => (e, b),
        (None, _) => {
            return Some(unresolved(
                    id,
                    site,
                    constraint,
                    "how the value is encoded at this site is not known, and the system's parse sites do not settle it".to_string(),
                ));
        }
        (_, None) => {
            return Some(unresolved(
                    id,
                    site,
                    constraint,
                    format!(
                        "the size of the {} today is not known: the system parses none into a known library type, or parses several sizes",
                        object_word(site.object)
                    ),
                ));
        }
    };
    if encoding == Encoding::Raw && constraint.unit == Unit::Characters {
        return Some(unresolved(
            id,
            site,
            constraint,
            "the limit is counted in characters but the value is held as raw bytes".to_string(),
        ));
    }

    if let Some(basis) = &site.basis {
        // A site tied to a use was reached by tracing, and so was a part
        // of a checked value; its basis says how.
        // So was a site an assistant stated: its basis is what it said.
        if site.use_id.is_some()
            || part
            || site.today.is_some()
            || site.evidence.origin == qs_model::Origin::Assistant
        {
            assumptions.push(format!("How the site was found. {basis}"));
        } else {
            assumptions.push(format!("Found by name and not traced. {basis}"));
        }
    }
    if let (true, Some(r)) = (borrowed_encoding || borrowed_size, reference) {
        let mut what = Vec::new();
        if borrowed_size {
            what.push(format!(
                "its size today ({} bytes, {})",
                r.bytes, r.algorithm
            ));
        }
        if borrowed_encoding {
            what.push(format!("its text encoding ({})", encoding_word(encoding)));
        }
        assumptions.push(format!(
            "The value at this site is taken to be the {} parsed at {}: {} come from there",
            object_word(site.object),
            list(&r.sites),
            what.join(" and ")
        ));
    }
    if constraint.table_row_verified == Some(false) {
        assumptions.push(format!(
            "Row {} of the {} ({} {} {}) is not verified against its primary source",
            constraint.table_row.as_deref().unwrap_or("?"),
            source_word(constraint.source),
            crate::operator_word(constraint.operator),
            grouped(constraint.value as i64),
            unit_word(constraint.unit)
        ));
    }

    let mode = mode_of(site, constraint);
    match mode {
        Mode::PostgresEntry(extra) => {
            assumptions.extend(POSTGRES_ENTRY_ASSUMPTIONS.iter().map(|s| s.to_string()));
            if extra > 0 {
                assumptions.push(format!(
                    "The value is counted in its shortest form: {extra} characters besides the {}. A longer value leaves less room, or none",
                    object_word(site.object)
                ));
            }
        }
        Mode::MySqlKey => assumptions.push(
            "The MySQL index key is counted as the length of the data only; row format and character set are not taken into account".to_string(),
        ),
        Mode::Url(_) => assumptions.push(
            "Only the path and query as written are counted; scheme, host and other values filled at run time are not".to_string(),
        ),
        Mode::Part(_) => {
            assumptions.push(format!(
                "Only the {} and the separators are counted. The margin is the room left for the other parts of the value; whether they fit in it is not computed",
                object_word(site.object)
            ));
            assumptions.push(format!(
                "The size today is not given: the algorithm that makes the {} is chosen when the system runs, and this is not read from the code",
                object_word(site.object)
            ));
        }
        Mode::Inside(_) => assumptions.push(
            "Only the text written around the object in the code is counted; values put next to it at run time are not".to_string(),
        ),
        Mode::Direct => {}
    }
    if constraint.source == ConstraintSource::DefaultLimitsTable && site.today.is_some() {
        assumptions.push(
            "The limit is not this system's: it is a common default of the servers and proxies the value is sent through or to. No limit on it was found in the system".to_string(),
        );
    }

    let before = match mode {
        Mode::Part(_) => None,
        _ => Some(apply(mode, encoded_size(before_bytes, encoding)?.value)),
    };
    let mut sizes = Vec::new();
    let mut arithmetic = match mode {
        Mode::Direct => String::new(),
        Mode::PostgresEntry(0) => {
            "Index entry = 8 header + length prefix + data, rounded up to a multiple of 8. "
                .to_string()
        }
        Mode::PostgresEntry(extra) => format!(
            "Index entry = 8 header + length prefix + data, rounded up to a multiple of 8. The data is the {} and at least {extra} more characters of the same value. ",
            object_word(site.object)
        ),
        Mode::MySqlKey => "Index key = length of the data. ".to_string(),
        Mode::Url(prefix) => format!("Path and query before the value: {prefix} characters. "),
        Mode::Part(separators) => format!(
            "The {} is one part of the value; the separators between the parts take {separators} characters. ",
            object_word(site.object)
        ),
        Mode::Inside(extra) => format!("Text written around the {}: {extra} characters. ", object_word(site.object)),
    };
    let mut unverified_targets = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        let Some(bytes) = target.size_of(site.object) else {
            continue;
        };
        let data = encoded_size(bytes, encoding)?;
        let after = apply(mode, data.value);
        let result = compare(constraint.operator, constraint.value, after);
        if !target.verified {
            unverified_targets.push(target.name.clone());
        }
        sizes.push(SizeRow {
            target: target.name.clone(),
            constraint: constraint.id.clone(),
            before: before.map(|b| b as i64),
            after: after as i64,
            unit: constraint.unit,
            margin: result.margin,
            violated: Some(result.violated),
        });
        if index == 0 {
            let encoded = if encoding == Encoding::Raw {
                format!(
                    "{} {} {} bytes",
                    target.name,
                    object_word(site.object),
                    grouped(bytes as i64)
                )
            } else {
                format!(
                    "{} {} {} bytes in {} = {} characters",
                    target.name,
                    object_word(site.object),
                    grouped(bytes as i64),
                    encoding_word(encoding),
                    grouped(data.value as i64)
                )
            };
            let step = match mode {
                Mode::Direct | Mode::MySqlKey => String::new(),
                Mode::PostgresEntry(0) => format!(": {}", postgres_btree_entry_text(data.value)),
                Mode::PostgresEntry(extra) => format!(
                    ": data {} + {extra} = {}: {}",
                    grouped(data.value as i64),
                    grouped((data.value + extra) as i64),
                    postgres_btree_entry_text(data.value + extra)
                ),
                Mode::Url(prefix) | Mode::Part(prefix) | Mode::Inside(prefix) => format!(
                    ": {prefix} + {} = {}",
                    grouped(data.value as i64),
                    grouped(after as i64)
                ),
            };
            let today = match before {
                Some(before) => format!(
                    " Today: {} {}.",
                    grouped(before as i64),
                    unit_word(constraint.unit)
                ),
                None => " Today: not known.".to_string(),
            };
            arithmetic.push_str(&format!(
                "{encoded}{step}. {}{today}",
                comparison_text(constraint.operator, constraint.value, after),
            ));
        } else {
            arithmetic.push_str(&format!(
                " {}: {}, margin {}.",
                target.name,
                grouped(after as i64),
                signed(result.margin)
            ));
        }
    }
    if !unverified_targets.is_empty() {
        assumptions.push(format!(
            "Post-quantum sizes for {} come from table rows not verified against the standard",
            list(&unverified_targets)
        ));
    }

    let where_ = site.enclosing.clone().unwrap_or_else(|| match site.action {
        Action::Parse => "a fixed-size library type".to_string(),
        _ => "this site".to_string(),
    });
    let summary = match mode {
        Mode::Direct if constraint.operator == Operator::Exactly => format!(
            "The {} is parsed into a type that accepts exactly one size; any other size is rejected.",
            object_word(site.object)
        ),
        Mode::Direct => format!("The {} must fit within {where_}.", object_word(site.object)),
        Mode::PostgresEntry(_) | Mode::MySqlKey => format!(
            "The {} is indexed ({where_}); a larger one may not fit in an index entry.",
            object_word(site.object)
        ),
        Mode::Url(_) => format!(
            "The {} is placed in a URL; servers, proxies and clients limit URL length.",
            object_word(site.object)
        ),
        Mode::Part(_) => format!(
            "The {} is one part of a value whose whole length is limited ({where_}); a larger one leaves less room for the rest, or does not fit.",
            object_word(site.object)
        ),
        Mode::Inside(_) => format!("The {} is sent inside a longer text ({where_}).", object_word(site.object)),
    };

    Some(Finding {
        id,
        use_id: site.use_id.clone(),
        site: site.id.clone(),
        constraints: vec![constraint.id.clone()],
        impact_class: if matches!(mode, Mode::Url(_) | Mode::Part(_) | Mode::Inside(_))
            || site.action == Action::Transport && site.today.is_some()
        {
            "I4"
        } else {
            "I1"
        }
        .to_string(),
        summary: Some(summary),
        sizes,
        arithmetic,
        status: if assumptions.is_empty() {
            Status::Provisional
        } else {
            Status::Conditional
        },
        lines_to_read: lines_to_read(site, &[constraint]),
        assumptions,
        remediating_party: RemediatingParty::OwnSystem,
    })
}

/// A place an object was followed to where nothing bounds it: what it
/// is today and what it becomes. Not a margin, since there is no limit;
/// the method wants the growth on record (stage 6).
fn growth_finding(id: String, site: &Site, targets: &[&PqAlgorithm]) -> Option<Finding> {
    // The call that makes an object is where it starts, not a place it
    // goes to.
    if site.action == Action::Create {
        return None;
    }
    // Nor is a source an assistant stated: it owes a place the object
    // goes to, and the growth is reported there.
    if site.evidence.origin == qs_model::Origin::Assistant && site.route.is_none() {
        return None;
    }
    let today = site.today.as_ref()?;
    let extra = site.multiplicity.overhead_per_entry.unwrap_or(0);
    let before = encoded_size(today.bytes, site.encoding)?.value + extra;
    let unit = if site.encoding == Encoding::Raw {
        "bytes"
    } else {
        "characters"
    };
    let mut parts = Vec::new();
    for target in targets {
        let Some(bytes) = target.size_of(site.object) else {
            continue;
        };
        let after = encoded_size(bytes, site.encoding)?.value + extra;
        parts.push(format!(
            "{}: {} {unit}, {} times",
            target.name,
            grouped(after as i64),
            // One decimal is enough to say how much larger.
            format_factor(after, before)
        ));
    }
    if parts.is_empty() {
        return None;
    }
    let each = if site.multiplicity.collection.is_some() {
        " each; how many there are at once was not bounded"
    } else {
        ""
    };
    let mut assumptions = Vec::new();
    if let Some(basis) = &site.basis {
        assumptions.push(format!("How the site was found. {basis}"));
    }
    assumptions.push(
        "No limit was found at this place in the system. One outside the code that was read (a receiver, a database, a log pipeline) may apply and is not known".to_string(),
    );
    Some(Finding {
        id,
        use_id: site.use_id.clone(),
        site: site.id.clone(),
        constraints: Vec::new(),
        impact_class: "I7".to_string(),
        summary: Some(format!(
            "The {} grows here and nothing in the system bounds it.",
            object_word(site.object)
        )),
        sizes: Vec::new(),
        arithmetic: format!(
            "Today ({}): {} {unit}{}. {}{each}.",
            today.algorithm,
            grouped(before as i64),
            if extra > 0 {
                format!(", with {extra} characters written around it")
            } else {
                String::new()
            },
            parts.join("; ")
        ),
        status: Status::Conditional,
        lines_to_read: lines_to_read(site, &[]),
        assumptions,
        remediating_party: RemediatingParty::OwnSystem,
    })
}

/// `after / before` to one decimal: `37.8`.
fn format_factor(after: u64, before: u64) -> String {
    if before == 0 {
        return "many".to_string();
    }
    let tenths = (after * 10 + before / 2) / before;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Two different upper bounds on one container, if there are any.
fn contradiction<'a>(bounds: &[&'a Constraint]) -> Option<(&'a Constraint, &'a Constraint)> {
    let first = bounds.first()?;
    bounds
        .iter()
        .find(|other| other.unit == first.unit && other.value != first.value)
        .map(|other| (*first, *other))
}

fn side(constraint: &Constraint) -> String {
    let place = constraint
        .location
        .as_ref()
        .map_or("no location".to_string(), Location::display);
    let note = if constraint.source == ConstraintSource::Documentation {
        ", a commented-out line: it documents a value and sets nothing"
    } else {
        ""
    };
    format!(
        "{} {} at {place} ({}{note})",
        grouped(constraint.value as i64),
        unit_word(constraint.unit),
        source_word(constraint.source)
    )
}

/// Builds every finding the sites and constraints support.
pub fn build_findings(sites: &[Site], constraints: &[Constraint], target: &Target) -> Outcome {
    build_findings_given(sites, constraints, target, &[])
}

/// As [`build_findings`], with sizes of today that a protocol defines,
/// for kinds of object the system's parse sites say nothing about.
pub fn build_findings_given(
    sites: &[Site],
    constraints: &[Constraint],
    target: &Target,
    given: &[Reference],
) -> Outcome {
    let mut outcome = Outcome::default();
    let table = pq_sizes();
    let targets: Vec<&PqAlgorithm> = std::iter::once(&target.algorithm)
        .chain(target.also.iter())
        .filter_map(|name| table.find(name))
        .collect();
    let refs = crate::references_with(sites, constraints, given);

    for site in sites {
        let own: Vec<&Constraint> = constraints.iter().filter(|c| c.site == site.id).collect();
        if site.object == Object::Container {
            let bounds: Vec<&Constraint> = own
                .iter()
                .copied()
                .filter(|c| c.operator == Operator::AtMost)
                .collect();
            if let Some((a, b)) = contradiction(&bounds) {
                outcome.findings.push(Finding {
                    id: format!("F-{}", outcome.findings.len() + 1),
                    use_id: None,
                    site: site.id.clone(),
                    constraints: vec![a.id.clone(), b.id.clone()],
                    impact_class: "I4".to_string(),
                    summary: Some(
                        "Two sources give different values for the same size limit.".to_string(),
                    ),
                    sizes: Vec::new(),
                    arithmetic: format!("{}; {}.", side(a), side(b)),
                    status: Status::Contradictory,
                    lines_to_read: lines_to_read(site, &[a, b]),
                    assumptions: Vec::new(),
                    remediating_party: RemediatingParty::OwnSystem,
                });
            }
            // Tied to a list by tracing: the list's finding does the sums.
            let tied = own.iter().any(|limit| {
                constraints.iter().any(|c| {
                    c.site != site.id
                        && c.basis.is_some()
                        && c.value == limit.value
                        && c.location == limit.location
                })
            });
            if !own.is_empty() && !tied {
                outcome.stops.push(NewStop {
                    reason: StopReason::GenericContainer,
                    location: Some(site.location.clone()),
                    note: format!(
                        "A size limit of {} {} was found, but what it bounds was not traced: how many keys or signatures fit under it is not computed",
                        grouped(own[0].value as i64),
                        unit_word(own[0].unit)
                    ),
                });
            }
            continue;
        }
        // A list tied to the limit that bounds it: how many entries fit.
        if site.multiplicity.collection.is_some()
            && site.multiplicity.bounded_by == qs_model::BoundedBy::Bytes
        {
            for constraint in own {
                let id = format!("F-{}", outcome.findings.len() + 1);
                if let Some(finding) =
                    crate::capacity_finding(id, site, constraint, sites, &refs, &targets)
                {
                    outcome.findings.push(finding);
                } else {
                    // Never silent: a tied list with no sums says why.
                    outcome.stops.push(NewStop {
                        reason: StopReason::NotAttempted,
                        location: Some(site.location.clone()),
                        note: format!(
                            "List {} is bounded by a limit of {} {}, but how many entries fit was not computed: the size of an entry today is not known, because no cryptographic package the system uses gives the algorithm, or the limit is not an upper bound in bytes",
                            site.multiplicity.collection.as_deref().unwrap_or("?"),
                            grouped(constraint.value as i64),
                            unit_word(constraint.unit)
                        ),
                    });
                }
            }
            continue;
        }
        if own.is_empty() {
            if let Some(finding) =
                growth_finding(format!("F-{}", outcome.findings.len() + 1), site, &targets)
            {
                outcome.findings.push(finding);
            }
            continue;
        }
        let reference = refs.iter().find(|r| r.object == site.object);
        for constraint in own {
            let id = format!("F-{}", outcome.findings.len() + 1);
            if let Some(finding) =
                object_finding(id, site, constraint, constraints, &targets, reference)
            {
                outcome.findings.push(finding);
            }
        }
    }
    outcome
        .stops
        .extend(crate::list_capacity_stops(sites, constraints, &targets));
    outcome
}
