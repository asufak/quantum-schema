//! Stage 2 of PQ-Trace, as far as files alone allow: which packages that
//! perform cryptography the system depends on.

use qs_data::{crypto_packages, feature_gates};
use qs_inventory::{crypto_dependencies, parse_lock, parse_manifest, Manifest};
use qs_ledger::{locate, LedgerBuilder};
use qs_model::{
    Constraint, Evidence, Examined, Incidental, Lead, Location, Negotiated, Package, Side, Site,
    Stop, StopReason, Use,
};

pub const LOCK_FILE: &str = "Cargo.lock";
pub const MANIFEST_FILE: &str = "Cargo.toml";

/// What the dependency inventory produced.
#[derive(Default)]
pub struct Inventory {
    pub uses: Vec<Use>,
    pub stops: Vec<Stop>,
    pub sites: Vec<Site>,
    pub constraints: Vec<Constraint>,
    pub leads: Vec<Lead>,
    pub incidental: Vec<Incidental>,
    /// For the coverage statement; `None` if nothing could be read.
    pub note: Option<String>,
    /// Source name of each crate the system depends on directly, with the
    /// index in `uses` of the version it resolves to.
    pub direct: Vec<(String, usize)>,
    /// Every package in the lock file, cryptographic or not: name and
    /// version.
    pub locked: Vec<(String, String)>,
    /// Every column found in a primary key, unique constraint or index,
    /// whether or not its name says it holds a key.
    pub indexed: Vec<IndexedColumn>,
}

/// A column in a primary key, unique constraint or index, as the SQL
/// detector met it.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedColumn {
    /// The file the definition is in; its path says the database.
    pub path: String,
    pub table: String,
    pub column: String,
    /// The column's type, if the table's definition is in the same file.
    pub type_name: Option<String>,
    pub location: Location,
    /// "index tag_value_idx on table tag (value)".
    pub enclosing: String,
    /// Row of the default-limits table for an entry of this index, if
    /// the database limits one.
    pub limit_row: Option<String>,
    /// The site recorded for it, when the column's name says it holds a
    /// key or signature.
    pub site: Option<String>,
}

impl Inventory {
    /// Adds a site, giving it the next id, and returns that id.
    pub fn add_site(&mut self, mut site: Site) -> String {
        site.id = format!("S-{}", self.sites.len() + 1);
        self.sites.push(site);
        self.sites[self.sites.len() - 1].id.clone()
    }

    /// Adds a constraint, giving it the next id.
    pub fn add_constraint(&mut self, mut constraint: Constraint) {
        constraint.id = format!("C-{}", self.constraints.len() + 1);
        self.constraints.push(constraint);
    }

    pub fn add_lead(&mut self, mut lead: Lead) {
        lead.id = format!("L-{}", self.leads.len() + 1);
        self.leads.push(lead);
    }

    pub fn add_incidental(&mut self, location: Location, description: String) {
        self.incidental.push(Incidental {
            id: format!("X-{}", self.incidental.len() + 1),
            location,
            description,
            evidence: Evidence::located(),
        });
    }

    pub fn add_stop(&mut self, reason: StopReason, location: Option<Location>, note: String) {
        self.stops.push(Stop {
            id: format!("T-{}", self.stops.len() + 1),
            use_id: None,
            location,
            reason,
            note,
        });
    }
}

fn stop(inventory: &mut Inventory, reason: StopReason, note: String) {
    let id = format!("T-{}", inventory.stops.len() + 1);
    inventory.stops.push(Stop {
        id,
        use_id: None,
        location: None,
        reason,
        note,
    });
}

fn read_text(builder: &LedgerBuilder, path: &str) -> Option<String> {
    builder
        .read(path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
}

/// Reads the manifest and the lock file at the root of the system.
pub fn inventory_dependencies(builder: &mut LedgerBuilder) -> Inventory {
    let mut inventory = Inventory::default();
    let Some(lock_text) = read_text(builder, LOCK_FILE) else {
        stop(
            &mut inventory,
            StopReason::NotAttempted,
            format!("No readable {LOCK_FILE} at the root of the system; dependencies were not inventoried"),
        );
        return inventory;
    };
    let lock = match parse_lock(&lock_text) {
        Ok(lock) => lock,
        Err(error) => {
            stop(&mut inventory, StopReason::UnsupportedForm, error);
            return inventory;
        }
    };
    builder.mark(LOCK_FILE, Examined::ReadFull, None);
    inventory.locked = lock
        .packages
        .iter()
        .map(|p| (p.name.clone(), p.version.clone()))
        .collect();

    let manifest = match read_text(builder, MANIFEST_FILE).map(|text| parse_manifest(&text)) {
        Some(Ok(manifest)) => {
            builder.mark(MANIFEST_FILE, Examined::ReadFull, None);
            manifest
        }
        Some(Err(error)) => {
            stop(&mut inventory, StopReason::UnsupportedForm, error);
            Manifest {
                package_name: None,
                dependencies: Vec::new(),
                workspace: None,
            }
        }
        None => {
            stop(
                &mut inventory,
                StopReason::NotAttempted,
                format!("No readable {MANIFEST_FILE} at the root; whether packages are built is unknown"),
            );
            Manifest {
                package_name: None,
                dependencies: Vec::new(),
                workspace: None,
            }
        }
    };

    let direct_labels: Vec<String> = lock
        .roots()
        .iter()
        .flat_map(|root| root.dependencies.iter())
        .filter_map(|dep| lock.resolve(dep))
        .map(|package| package.label())
        .collect();

    for dependency in crypto_dependencies(&lock, &manifest) {
        let package = dependency.package;
        let index = inventory.uses.len();
        if direct_labels.contains(&package.label()) {
            inventory
                .direct
                .push((dependency.entry.rust_ident(), index));
        }
        inventory.uses.push(Use {
            id: format!("U-{}", index + 1),
            operation: format!("Depends on {} {}", package.name, package.version),
            side: Side::Unknown,
            algorithm: dependency.entry.algorithm.clone(),
            role: dependency.entry.role,
            negotiated: Negotiated::Unknown,
            package: Package {
                name: package.name.clone(),
                version: package.version.clone(),
                parents: dependency.parents,
                built: dependency.status.built,
                built_reason: Some(dependency.status.reason),
            },
            locations: locate(
                LOCK_FILE,
                lock_text.as_bytes(),
                package.line_start,
                package.line_end,
            )
            .into_iter()
            .collect(),
            // The lock entry is in the pinned inputs; what the package does
            // comes from the table and is an assertion.
            evidence: Evidence::located(),
        });
    }
    inventory.note = Some(format!(
        "{MANIFEST_FILE} and {LOCK_FILE} read in full: {} packages locked, {} perform cryptography according to table {} (unverified); built status uses table {} (unverified)",
        lock.packages.len(),
        inventory.uses.len(),
        crypto_packages().version,
        feature_gates().version
    ));
    inventory
}
