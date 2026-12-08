//! Sites (PQ-Trace stage 3): places a cryptographic object is parsed,
//! stored, indexed, embedded, queued or sent.

use crate::{Evidence, Location};
use serde::{Deserialize, Serialize};

/// What travels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Object {
    PublicKey,
    PrivateKey,
    Signature,
    Ciphertext,
    KeyShare,
    SharedSecret,
    Certificate,
    /// A message, document or record that may carry cryptographic objects;
    /// which, and how many, is not established.
    Container,
}

/// What happens to the object at the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Create,
    Parse,
    Validate,
    Transport,
    Store,
    Index,
    Retrieve,
    Verify,
    Log,
    Queue,
    Cache,
    Embed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Encoding {
    Raw,
    Hex,
    Base64,
    /// Base64 with the URL-safe alphabet and no padding, as JOSE uses it
    /// (RFC 7515, section 2). Written `base64url`.
    #[serde(rename = "base64url")]
    Base64Url,
    Base32,
    Bech32,
    Pem,
    Der,
    Unknown,
}

/// What bounds a collection of objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundedBy {
    /// One object, not a collection.
    Single,
    /// A maximum number of entries: memory grows with object size.
    Count,
    /// A maximum number of bytes: capacity shrinks with object size.
    Bytes,
    Unbounded,
    Unknown,
}

/// How many of the object occur together (PQ-Trace stage 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Multiplicity {
    /// How many of the object per enclosing item; 1 for a single object.
    pub per_item: u32,
    /// Name of the list, queue or filter the object repeats in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    /// Bytes or characters added around each object in the collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overhead_per_entry: Option<u64>,
    pub bounded_by: BoundedBy,
}

impl Multiplicity {
    pub fn single() -> Self {
        Multiplicity {
            per_item: 1,
            collection: None,
            overhead_per_entry: None,
            bounded_by: BoundedBy::Single,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub id: String,
    /// The use the site belongs to, when the engine has tied it to one.
    #[serde(rename = "use", default, skip_serializing_if = "Option::is_none")]
    pub use_id: Option<String>,
    /// Why the site was recorded when it is not tied to a use: for example
    /// the name of a column or setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    pub object: Object,
    /// What the action is applied to, as written in the source: the
    /// expression parsed, for a parse. Absent where the engine has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    pub location: Location,
    pub action: Action,
    pub encoding: Encoding,
    pub multiplicity: Multiplicity,
    /// The larger value the object is embedded in, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enclosing: Option<String>,
    /// The object's size today at this site, where the call that makes
    /// it was found and fixes it. Absent where the size has to come from
    /// elsewhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today: Option<Today>,
    /// How the object gets here, for a site reached by following it
    /// from where it is made or parsed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<Route>,
    pub evidence: Evidence,
}

/// The way an object takes to a site: where it starts and the lines it
/// passes through, in order. Each line is cited, so that a reader can
/// walk the route and a finding can list it among the lines to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// The site the object comes from.
    pub from: String,
    /// The lines between that site and this one. Empty when the two are
    /// next to each other.
    pub lines: Vec<Location>,
}

/// What an object is today, known from the call that makes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Today {
    /// Raw bytes.
    pub bytes: u64,
    pub algorithm: String,
}
