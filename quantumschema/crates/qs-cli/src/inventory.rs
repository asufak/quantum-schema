//! Stage 2 of PQ-Trace, as far as files alone allow: which packages that
//! perform cryptography the system depends on.

use qs_data::{crypto_packages, feature_gates};
use qs_inventory::{crypto_dependencies, parse_lock, parse_manifest, Manifest};
use qs_ledger::{locate, LedgerBuilder};
use qs_model::{Evidence, Examined, Negotiated, Package, Side, Stop, StopReason, Use};

pub const LOCK_FILE: &str = "Cargo.lock";
pub const MANIFEST_FILE: &str = "Cargo.toml";

/// What the dependency inventory produced.
#[derive(Default)]
pub struct Inventory {
    pub uses: Vec<Use>,
    pub stops: Vec<Stop>,
    /// For the coverage statement; `None` if nothing could be read.
    pub note: Option<String>,
    /// Source name of each crate the system depends on directly, with the
    /// index in `uses` of the version it resolves to.
    pub direct: Vec<(String, usize)>,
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
