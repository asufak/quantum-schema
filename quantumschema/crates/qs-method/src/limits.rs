//! The limits that break, each with the findings under it.
//!
//! One buffer is met by several objects at several steps, and each
//! meeting is a finding. A count of findings is then not a count of
//! problems. Here findings are put together when they break the same
//! limit: the same value in the same place.

use crate::gate::is_violation;
use crate::state::{Entry, Work};
use serde_json::{json, Value};

/// One limit, and every finding that does not satisfy it.
pub struct Broken<'a> {
    pub findings: Vec<&'a Entry>,
    limits: Vec<&'a Entry>,
}

fn limit_of<'a>(work: &'a Work, finding: &Entry) -> Option<&'a Entry> {
    work.state.entry(finding.text("constraint"))
}

fn computed<'a>(finding: &'a Entry, name: &str) -> &'a Value {
    finding.computed.as_ref().map_or(&Value::Null, |c| &c[name])
}

/// Whether two findings break one limit. The value, the unit and the
/// operator agree, and both limits cite a line in common or are the same
/// default. An exact length is the length of one kind of object, so there
/// the object agrees as well: two fields of 64 bytes checked by one
/// function are two limits.
fn same(a: (&Entry, &Entry), b: (&Entry, &Entry)) -> bool {
    let ((finding, limit), (other, its)) = (a, b);
    if computed(finding, "limit") != computed(other, "limit") {
        return false;
    }
    let exact = computed(finding, "limit")["operator"] == "exactly";
    if exact && computed(finding, "object") != computed(other, "object") {
        return false;
    }
    if limit.id == its.id {
        return true;
    }
    let row = limit.text("default_row");
    if !row.is_empty() {
        return row == its.text("default_row");
    }
    limit.cites.iter().any(|here| {
        its.cites.iter().any(|there| {
            here.file == there.file
                && here.line_start <= there.line_end
                && there.line_start <= here.line_end
        })
    })
}

/// The limits that some finding says do not hold, in the order met.
pub fn broken(work: &Work) -> Vec<Broken<'_>> {
    let mut groups: Vec<Broken> = Vec::new();
    for finding in work
        .state
        .of_kind("size_finding")
        .filter(|finding| is_violation(work, finding))
    {
        let Some(limit) = limit_of(work, finding) else {
            continue;
        };
        let (mut joined, apart): (Vec<Broken>, Vec<Broken>) =
            groups.into_iter().partition(|group| {
                group
                    .findings
                    .iter()
                    .zip(&group.limits)
                    .any(|(other, its)| same((finding, limit), (other, its)))
            });
        // A finding can tie together groups that had no line in common.
        let mut group = if joined.is_empty() {
            Broken {
                findings: Vec::new(),
                limits: Vec::new(),
            }
        } else {
            joined.remove(0)
        };
        for other in joined {
            group.findings.extend(other.findings);
            group.limits.extend(other.limits);
        }
        group.findings.push(finding);
        group.limits.push(limit);
        groups = apart;
        groups.push(group);
    }
    let place = |group: &Broken| {
        work.state
            .entries
            .iter()
            .position(|entry| group.findings.iter().any(|f| f.id == entry.id))
    };
    groups.sort_by_key(place);
    groups
}

impl Broken<'_> {
    /// `at most 1,023 characters`.
    pub fn limit(&self) -> String {
        let limit = computed(self.findings[0], "limit");
        format!(
            "{} {} {}",
            crate::sizes::operator_words(limit["operator"].as_str().unwrap_or("")),
            crate::sizes::grouped(limit["value"].as_u64().unwrap_or(0)),
            limit["unit"].as_str().unwrap_or("")
        )
    }

    /// Where the limit is stated: the lines cited for it, or the default.
    pub fn places(&self) -> Vec<String> {
        let mut places: Vec<String> = Vec::new();
        for limit in &self.limits {
            let row = limit.text("default_row");
            let cited = limit.cites.iter().map(|cite| cite.display());
            let default = (!row.is_empty()).then(|| format!("default {row}"));
            for place in cited.chain(default) {
                if !places.contains(&place) {
                    places.push(place);
                }
            }
        }
        places
    }

    fn distinct(&self, of: impl Fn(&Entry) -> String) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for finding in &self.findings {
            let said = of(finding);
            if !said.is_empty() && !out.contains(&said) {
                out.push(said);
            }
        }
        out
    }

    pub fn objects(&self) -> Vec<String> {
        self.distinct(|f| {
            computed(f, "object")
                .as_str()
                .unwrap_or("")
                .replace('_', " ")
        })
    }

    pub fn uses(&self) -> Vec<String> {
        self.distinct(|f| f.use_id.clone().unwrap_or_default())
    }

    /// The sum that misses the limit by most.
    pub fn worst(&self) -> &str {
        self.findings
            .iter()
            .max_by_key(|f| computed(f, "margin").as_i64().unwrap_or(0).unsigned_abs())
            .and_then(|f| computed(f, "arithmetic").as_str())
            .unwrap_or("")
    }

    /// Whether a private key under this limit would satisfy it as its
    /// seed. `None` when no private key meets the limit.
    pub fn seed_fits(&self) -> Option<bool> {
        self.findings
            .iter()
            .filter_map(|f| computed(f, "as_seed")["fits"].as_bool())
            .reduce(|all, fits| all && fits)
    }

    pub fn ids(&self) -> Vec<&str> {
        self.findings.iter().map(|f| f.id.as_str()).collect()
    }

    pub fn said(&self) -> Value {
        let mut said = json!({
            "limit": self.limit(),
            "stated_at": self.places(),
            "broken_by": self.objects(),
            "uses": self.uses(),
            "worst": self.worst(),
            "findings": self.ids(),
        });
        if let Some(fits) = self.seed_fits() {
            said["private_key_as_seed_fits"] = json!(fits);
        }
        said
    }
}
