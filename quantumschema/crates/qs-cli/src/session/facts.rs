//! Steps 2 to 4: sites, limits and stops stated by the assistant
//! (`docs/assisted-assessment.md`, section 5).
//!
//! The assistant says what an object is, what is done to it, how it is
//! encoded and which way it came, each with lines the session checks.
//! It never gives a size after the change and never does a sum: the
//! engine's tables and arithmetic do that when the record is made.

use super::packages::sentence;
use super::{args, citation, Answer, Session, SessionTool};
use qs_data::{classical_sizes, default_limits};
use qs_model::{
    Action, BoundedBy, Constraint, ConstraintKind, ConstraintSource, Encoding, Evidence, Location,
    Multiplicity, Object, Operator, Origin, Route, Site, StopReason, Today, Unit,
};
use serde::de::DeserializeOwned;
use serde_json::{json, Map, Value};

const OBJECTS: &[&str] = &[
    "public_key",
    "private_key",
    "signature",
    "ciphertext",
    "key_share",
    "shared_secret",
    "certificate",
    "container",
];
const ACTIONS: &[&str] = &[
    "create",
    "parse",
    "validate",
    "transport",
    "store",
    "index",
    "retrieve",
    "verify",
    "log",
    "queue",
    "cache",
    "embed",
];
const ENCODINGS: &[&str] = &[
    "raw",
    "hex",
    "base64",
    "base64url",
    "base32",
    "bech32",
    "pem",
    "der",
    "unknown",
];
const BOUNDS: &[&str] = &["count", "bytes", "unbounded", "unknown"];
const OPERATORS: &[&str] = &["exactly", "at_most", "at_least"];
const UNITS: &[&str] = &["bytes", "characters", "bits", "items"];
const WRITTEN_IN: &[&str] = &["code", "schema", "config", "documentation"];
const REASONS: &[&str] = &[
    "boundary",
    "external_party",
    "opaque_component",
    "run_time_choice",
    "unsupported_form",
    "generic_container",
    "effort_limit",
    "not_attempted",
];
/// Most lines of a route.
const LONGEST_ROUTE: usize = 20;

/// Actions at which an object starts in the system or is checked: a
/// site with one of these needs no site to come from.
pub(super) fn starts_here(action: Action) -> bool {
    matches!(
        action,
        Action::Create | Action::Parse | Action::Verify | Action::Validate | Action::Retrieve
    )
}

/// One of the method's fixed words, as the record writes it.
fn word<T: DeserializeOwned>(
    arguments: &Map<String, Value>,
    name: &str,
    allowed: &[&str],
) -> Result<Option<T>, String> {
    let Some(given) = args::text(arguments, name)? else {
        return Ok(None);
    };
    if !allowed.contains(&given) {
        return Err(format!(
            "{name} must be one of: {}; got {given}",
            allowed.join(", ")
        ));
    }
    serde_json::from_value(Value::String(given.to_string()))
        .map(Some)
        .map_err(|e| format!("{name}: {e}"))
}

fn part<'a>(
    arguments: &'a Map<String, Value>,
    name: &str,
    known: &[&str],
    required: &[&str],
) -> Result<Option<&'a Map<String, Value>>, String> {
    match arguments.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(fields)) => {
            let properties: Map<String, Value> =
                known.iter().map(|k| (k.to_string(), json!(0))).collect();
            args::check_names(name, &Value::Object(properties), required, fields)?;
            Ok(Some(fields))
        }
        Some(other) => Err(format!("{name} must be an object; got {other}")),
    }
}

/// What Annex B says of a size the assistant gave for today.
fn annex_b(bytes: u64) -> String {
    let rows: Vec<&str> = classical_sizes()
        .sizes
        .iter()
        .filter(|row| (row.bytes..=row.bytes_to.unwrap_or(row.bytes)).contains(&bytes))
        .map(|row| row.may_be.as_str())
        .collect();
    if rows.is_empty() {
        "Annex B does not list that size".to_string()
    } else {
        format!("Annex B lists that size as: {}", rows.join("; "))
    }
}

/// True when a number is written on the cited lines, in decimal with or
/// without separators, or in hex.
fn written_there(value: u64, text: &str) -> bool {
    let clean: String = text.chars().filter(|c| *c != '_' && *c != ',').collect();
    let decimal = value.to_string();
    let found = |needle: &str, digit: fn(char) -> bool| {
        clean.match_indices(needle).any(|(at, _)| {
            let before = clean[..at].chars().next_back();
            let after = clean[at + needle.len()..].chars().next();
            !before.is_some_and(digit) && !after.is_some_and(digit)
        })
    };
    found(&decimal, |c| c.is_ascii_digit())
        || found(&format!("0x{value:x}"), |c| c.is_ascii_hexdigit())
        || found(&format!("0x{value:X}"), |c| c.is_ascii_hexdigit())
}

impl Session {
    /// A site of the record so far, the engine's or a stated one.
    pub(super) fn site(&self, id: &str) -> Option<&Site> {
        self.gathered
            .inventory
            .sites
            .iter()
            .chain(&self.added.sites)
            .find(|site| site.id == id)
    }

    fn known_use(&self, id: &str) -> Result<(), String> {
        let known = self
            .gathered
            .inventory
            .uses
            .iter()
            .chain(&self.added.uses)
            .any(|u| u.id == id);
        if known {
            Ok(())
        } else {
            Err(format!("no use {id}; the inventory tool lists the uses"))
        }
    }

    /// The text of cited lines, for a check on what they hold.
    fn cited_text(&self, location: &Location) -> String {
        let text = self.text_of(&location.file).unwrap_or_default();
        super::reading::lines_of(&text)
            [(location.line_start - 1) as usize..location.line_end as usize]
            .join("\n")
    }
}

fn add_site(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let object: Object = word(arguments, "object", OBJECTS)?.unwrap_or(Object::Container);
    let action: Action = word(arguments, "action", ACTIONS)?.unwrap_or(Action::Validate);
    let encoding: Encoding = word(arguments, "encoding", ENCODINGS)?.unwrap_or(Encoding::Unknown);
    let shows = sentence(arguments, "shows")?.to_string();
    let location = session.cite(&arguments["cite"], "cite")?;
    let from = args::text(arguments, "from")?.map(str::to_string);
    let mut use_id = args::text(arguments, "use")?.map(str::to_string);
    if let Some(id) = &use_id {
        session.known_use(id)?;
    }
    let stated_today = match part(
        arguments,
        "today",
        &["bytes", "algorithm"],
        &["bytes", "algorithm"],
    )? {
        None => None,
        Some(fields) => {
            let algorithm = args::text(fields, "algorithm")?.unwrap_or_default().trim();
            if algorithm.is_empty() {
                return Err("today.algorithm must name the algorithm".to_string());
            }
            Some(Today {
                bytes: args::number(fields, "bytes", 1, 1_000_000)?.unwrap_or(1),
                algorithm: algorithm.to_string(),
            })
        }
    };

    let mut basis = format!("Stated by an assistant: {}", shows.trim_end_matches('.'));
    let mut today = stated_today.clone();
    let mut route = None;
    match &from {
        None => {
            if arguments.contains_key("route") {
                return Err(
                    "route is given with from: it is the way from that site to this one"
                        .to_string(),
                );
            }
            if object != Object::Container {
                if !starts_here(action) {
                    return Err(format!(
                        "a site where an object is sent, stored, indexed, logged, queued, cached or embedded must say where the object comes from: give from, the id of the site where it is made, parsed or retrieved, and the route. Without from, action must be one of: create, parse, verify, validate, retrieve; got {}",
                        args::text(arguments, "action")?.unwrap_or_default()
                    ));
                }
                if use_id.is_none() {
                    return Err("a site where an object is made, parsed or verified must name its use (declare_use, or inventory for the uses the engine found)".to_string());
                }
                if today.is_none() {
                    return Err("give today: the object's size in bytes today and the algorithm. The size after the change comes from the engine's table, never from you".to_string());
                }
            }
        }
        Some(id) => {
            let Some(origin) = session.site(id) else {
                return Err(format!("from: no site {id}; list_sites gives the sites"));
            };
            let mut lines = Vec::new();
            if let Some(Value::Array(steps)) = arguments.get("route") {
                if steps.len() > LONGEST_ROUTE {
                    return Err(format!(
                        "route has {} lines; at most {LONGEST_ROUTE}. Cite the lines where the value is handed on",
                        steps.len()
                    ));
                }
                for (index, step) in steps.iter().enumerate() {
                    lines.push(session.cite(step, &format!("route[{index}]"))?);
                }
            } else if arguments.get("route").is_some_and(|r| !r.is_null()) {
                return Err("route must be a list of citations".to_string());
            }
            basis.push_str(&format!(". Followed from {id}"));
            if today.is_none() {
                if origin.object != object {
                    return Err(format!(
                        "{id} is a {} and this site is a {}: give today for the object at this site",
                        serde_json::to_value(origin.object)
                            .ok()
                            .and_then(|v| v.as_str().map(str::to_string))
                            .unwrap_or_default(),
                        args::text(arguments, "object")?.unwrap_or_default()
                    ));
                }
                today = origin.today.clone();
                if today.is_none() && object != Object::Container {
                    return Err(format!(
                        "{id} carries no size of today; give today for the object at this site"
                    ));
                }
                basis.push_str("; the size of today is that site's");
            }
            if use_id.is_none() {
                use_id = origin.use_id.clone();
            }
            route = Some(Route {
                from: id.clone(),
                lines,
            });
        }
    }
    if let Some(stated) = &stated_today {
        basis.push_str(&format!(
            ". Size today: {} bytes ({}), as the assistant states it; {}",
            stated.bytes,
            stated.algorithm,
            annex_b(stated.bytes)
        ));
    }

    let around = args::number(arguments, "around", 0, 1_000_000)?;
    let multiplicity = match part(
        arguments,
        "list",
        &["name", "bounded_by", "per_item", "around_each"],
        &["name", "bounded_by"],
    )? {
        None => Multiplicity {
            overhead_per_entry: around,
            ..Multiplicity::single()
        },
        Some(_) if around.is_some() => {
            return Err(
                "give around for a single object, or list.around_each for a list, not both"
                    .to_string(),
            );
        }
        Some(fields) => {
            let name = args::text(fields, "name")?.unwrap_or_default().trim();
            if name.is_empty() {
                return Err("list.name must name the list".to_string());
            }
            Multiplicity {
                per_item: args::number(fields, "per_item", 1, 1_000_000)?.unwrap_or(1) as u32,
                collection: Some(name.to_string()),
                overhead_per_entry: args::number(fields, "around_each", 0, 1_000_000)?,
                bounded_by: word(fields, "bounded_by", BOUNDS)?.unwrap_or(BoundedBy::Unknown),
            }
        }
    };

    let id = format!(
        "S-{}",
        session.gathered.inventory.sites.len() + session.added.sites.len() + 1
    );
    let owes = if from.is_some() {
        "The limits step owes this site a limit (add_limit), or the statement that none was found."
    } else if object != Object::Container
        && matches!(action, Action::Create | Action::Parse | Action::Retrieve)
    {
        "The trace step owes this source at least one site the object goes to (add_site with from), or a stop at it (add_stop with site)."
    } else {
        "Nothing more is owed for this site."
    };
    session.added.sites.push(Site {
        id: id.clone(),
        use_id,
        basis: Some(basis),
        object,
        subject: None,
        location: location.clone(),
        action,
        encoding,
        multiplicity,
        enclosing: args::text(arguments, "enclosing")?.map(str::to_string),
        today,
        route,
        evidence: Evidence::stated(),
    });
    Ok(json!({
        "recorded": id,
        "cited": location.display(),
        "graded": "That the cited text is there: E1, checked by the engine. What it means: E3, your assertion, for a person to check.",
        "next": owes,
    }))
}

fn add_limit(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let site_id = args::text(arguments, "site")?
        .unwrap_or_default()
        .to_string();
    let Some(site) = session.site(&site_id) else {
        return Err(format!("no site {site_id}; list_sites gives the sites"));
    };
    if site.evidence.origin != Origin::Assistant {
        return Err(format!(
            "{site_id} was found by the engine, which ties its own limits; a limit can be stated only for a site stated in this session"
        ));
    }
    let why = sentence(arguments, "why")?.to_string();
    let row = args::text(arguments, "default_row")?;
    let none_found = args::flag(arguments, "none_found")?.unwrap_or(false);
    let has_value = arguments.contains_key("value");
    if [row.is_some(), none_found, has_value]
        .iter()
        .filter(|given| **given)
        .count()
        != 1
    {
        return Err("give exactly one of: value (a limit written in the system, with operator, unit, written_in and cite), default_row (a row of the engine's default-limits table), none_found (true)".to_string());
    }
    let has_limit = session.added.constraints.iter().any(|c| c.site == site_id);
    if none_found {
        if has_limit {
            return Err(format!("{site_id} already has a limit"));
        }
        session.no_limit.insert(site_id.clone(), why);
        return Ok(json!({
            "recorded": format!("no limit found at {site_id}"),
            "next": "The engine reports how much the object grows here. A limit outside the code that was read may still apply; the finding says so.",
        }));
    }
    let id = format!(
        "C-{}",
        session.gathered.inventory.constraints.len() + session.added.constraints.len() + 1
    );
    let constraint = if let Some(row_id) = row {
        for name in ["operator", "unit", "written_in", "cite"] {
            if arguments.contains_key(name) {
                return Err(format!(
                    "{name} is not given with default_row: the row supplies the limit"
                ));
            }
        }
        let Some(row) = default_limits().get(row_id) else {
            let known: Vec<&str> = default_limits()
                .limits
                .iter()
                .map(|l| l.id.as_str())
                .collect();
            return Err(format!(
                "no row {row_id} in the default-limits table; rows: {}",
                known.join(", ")
            ));
        };
        Constraint {
            id: id.clone(),
            site: site_id.clone(),
            basis: Some(format!("Row chosen by an assistant: {why}")),
            operator: Operator::AtMost,
            value: row.value,
            unit: row.unit,
            kind: ConstraintKind::UpperBound,
            source: ConstraintSource::DefaultLimitsTable,
            location: None,
            table_row: Some(row.id.clone()),
            table_row_verified: Some(row.verified),
            evidence: Evidence {
                origin: Origin::Assistant,
                ..Evidence::from_table()
            },
        }
    } else {
        let operator: Operator = word(arguments, "operator", OPERATORS)?
            .ok_or("a limit written in the system needs operator")?;
        let unit: Unit =
            word(arguments, "unit", UNITS)?.ok_or("a limit written in the system needs unit")?;
        let source: ConstraintSource = word(arguments, "written_in", WRITTEN_IN)?
            .ok_or("a limit written in the system needs written_in")?;
        let value = args::number(arguments, "value", 0, u64::MAX)?.unwrap_or(0);
        let Some(cite) = arguments.get("cite") else {
            return Err(
                "a limit written in the system needs cite: the lines that set or check it"
                    .to_string(),
            );
        };
        let location = session.cite(cite, "cite")?;
        let mut basis = format!("Stated by an assistant: {}", why.trim_end_matches('.'));
        if !written_there(value, &session.cited_text(&location)) {
            basis.push_str(&format!(
                ". The value {value} is not written on the cited lines; the assistant worked it out from them"
            ));
        }
        Constraint {
            id: id.clone(),
            site: site_id.clone(),
            basis: Some(basis),
            operator,
            value,
            unit,
            kind: match operator {
                Operator::Exactly => ConstraintKind::Fixed,
                Operator::AtMost => ConstraintKind::UpperBound,
                Operator::AtLeast => ConstraintKind::LowerBound,
            },
            source,
            location: Some(location),
            table_row: None,
            table_row_verified: None,
            evidence: Evidence::stated(),
        }
    };
    session.no_limit.remove(&site_id);
    let answer = json!({
        "recorded": id,
        "site": site_id,
        "limit": format!("{:?} {} {:?}", constraint.operator, constraint.value, constraint.unit).to_lowercase(),
        "note": constraint.basis,
        "next": "The engine computes the size after the change at this site and the margin; list_findings shows the result.",
    });
    session.added.constraints.push(constraint);
    Ok(answer)
}

fn add_stop(session: &mut Session, arguments: &Map<String, Value>) -> Answer {
    let reason: StopReason =
        word(arguments, "reason", REASONS)?.unwrap_or(StopReason::NotAttempted);
    let mut note = sentence(arguments, "note")?.to_string();
    let use_id = args::text(arguments, "use")?.map(str::to_string);
    if let Some(id) = &use_id {
        session.known_use(id)?;
    }
    let site_id = args::text(arguments, "site")?.map(str::to_string);
    let mut location = match arguments.get("cite") {
        None | Some(Value::Null) => None,
        Some(cite) => Some(session.cite(cite, "cite")?),
    };
    if let Some(id) = &site_id {
        let Some(site) = session.site(id) else {
            return Err(format!("no site {id}; list_sites gives the sites"));
        };
        if location.is_none() {
            location = Some(site.location.clone());
        }
        note = format!("From {id}: {note}");
    }
    let id = session.add_stop(reason, location, use_id, note);
    if let Some(site) = site_id {
        session.stopped_at.insert(id.clone(), site);
    }
    Ok(json!({
        "recorded": id,
        "next": "A stop says this was not followed. It is in the record with your note, and the absence of a finding beyond it proves nothing.",
    }))
}

pub(super) fn tools() -> Vec<SessionTool> {
    vec![
        SessionTool {
            name: "add_site",
            description: "Steps 2 and 3. Records a place where a key, signature or other cryptographic object is made, parsed or verified (a source: give use and today), or a place such an object goes to: sent, stored, indexed, logged, queued, cached or embedded (give from, the source's id, and route, the lines the value passes through in order). Say in `shows` what the cited lines show. Give the encoding the object has at this site. For many objects held together give `list`; for one object inside a longer text give `around`, the characters written around it. Never give a post-quantum size: the engine supplies it.",
            properties: || {
                json!({
                    "object": { "type": "string", "enum": OBJECTS, "description": "`container` is a message, frame or record that may carry objects, where a size limit on the whole is set." },
                    "action": { "type": "string", "enum": ACTIONS },
                    "encoding": { "type": "string", "enum": ENCODINGS, "description": "How the object is written at this site: raw bytes, or a text form." },
                    "cite": citation::schema("The lines where this happens."),
                    "shows": { "type": "string", "description": "What the cited lines show, in a sentence a reviewer can check against them." },
                    "use": { "type": "string", "description": "The use the object belongs to, for example U-3. Needed for a source." },
                    "today": {
                        "type": "object", "additionalProperties": false, "required": ["bytes", "algorithm"],
                        "description": "The object's size today in raw bytes and its algorithm. Needed for a source. Recorded as your statement: findings that rest on it are conditional.",
                        "properties": { "bytes": { "type": "integer", "minimum": 1 }, "algorithm": { "type": "string" } },
                    },
                    "from": { "type": "string", "description": "The site the object comes from, for example S-12. The size of today is taken from it." },
                    "route": { "type": "array", "maxItems": LONGEST_ROUTE, "items": citation::schema("One line the value passes through."), "description": "The lines between that site and this one, in order: each call, return, assignment or field that hands the value on." },
                    "enclosing": { "type": "string", "description": "The larger value the object sits in, for example `header x-signature` or `column events.sig`." },
                    "around": { "type": "integer", "minimum": 0, "description": "Characters or bytes written around a single object in the same value, for example 4 for the prefix `v1a,`." },
                    "list": {
                        "type": "object", "additionalProperties": false, "required": ["name", "bounded_by"],
                        "description": "When many of the object are held or sent together.",
                        "properties": {
                            "name": { "type": "string", "description": "The list, queue or filter, as the system names it." },
                            "bounded_by": { "type": "string", "enum": BOUNDS, "description": "What bounds the list: a number of entries, a number of bytes, nothing, or not known." },
                            "per_item": { "type": "integer", "minimum": 1, "description": "How many of the object per entry. Default 1." },
                            "around_each": { "type": "integer", "minimum": 0, "description": "Bytes or characters added around each entry." },
                        },
                    },
                })
            },
            required: &["object", "action", "encoding", "cite", "shows"],
            reads_only: false,
            kept: true,
            run: add_site,
        },
        SessionTool {
            name: "add_limit",
            description: "Step 4. Records the limit an object meets at a site stated in this session. Exactly one of three forms. A limit written in the system: value, operator, unit, written_in and cite (the lines that set or check it). Another party's default, when the object leaves in a header, a URL, a cookie or meets a database index: default_row, a row of the engine's table (http/header, http/url-low, http/url-high, http/cookie, postgresql/btree_index_entry, mysql/innodb_index_key, dns/udp, tcp/initial-flight, net/tcp-segment-ipv4, net/ipv6-minimum-link, qr/binary-low-correction); the row supplies the value. Or none_found: true, with what you searched in `why`. The engine does the arithmetic.",
            properties: || {
                json!({
                    "site": { "type": "string", "description": "The site, for example S-14." },
                    "why": { "type": "string", "description": "Why this limit applies to the object at this site; or, with none_found, what was searched." },
                    "value": { "type": "integer", "minimum": 0, "description": "The limit as a number, in `unit`." },
                    "operator": { "type": "string", "enum": OPERATORS, "description": "`exactly` for a fixed length, `at_most` for an upper bound. They are never the same thing." },
                    "unit": { "type": "string", "enum": UNITS },
                    "written_in": { "type": "string", "enum": WRITTEN_IN },
                    "cite": citation::schema("The lines that set or check the limit."),
                    "default_row": { "type": "string", "description": "Row id of the engine's default-limits table." },
                    "none_found": { "type": "boolean", "description": "True when no limit on the object was found at this site." },
                })
            },
            required: &["site", "why"],
            reads_only: false,
            kept: true,
            run: add_limit,
        },
        SessionTool {
            name: "add_stop",
            description: "Records that something was not followed, with one of the method's eight reasons and a note saying what and why. Use it where a path leaves the system (boundary, external_party), enters something that cannot be read (opaque_component, unsupported_form, generic_container), is chosen at run time (run_time_choice), or was not traced (effort_limit, not_attempted). Give `site` for a stop at a source that was not followed further, `use` for a use whose objects were not located. A stop is honest; a silent gap is not.",
            properties: || {
                json!({
                    "reason": { "type": "string", "enum": REASONS },
                    "note": { "type": "string", "description": "What was not followed and why." },
                    "cite": citation::schema("The line where the path could not be followed, where there is one."),
                    "use": { "type": "string", "description": "The use this concerns, for example U-3." },
                    "site": { "type": "string", "description": "The site the path was not followed from, for example S-12." },
                })
            },
            required: &["reason", "note"],
            reads_only: false,
            kept: true,
            run: add_stop,
        },
    ]
}
