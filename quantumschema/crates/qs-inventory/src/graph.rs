//! Who depends on whom, according to the lock file.

use crate::{DepRef, LockFile, LockPackage};
use std::collections::BTreeSet;

impl LockFile {
    /// Every locked version of a package name.
    pub fn versions_of(&self, name: &str) -> Vec<&LockPackage> {
        self.packages.iter().filter(|p| p.name == name).collect()
    }

    /// The package a dependency reference points at. `None` if it names a
    /// package that is not locked, or is ambiguous.
    pub fn resolve(&self, dep: &DepRef) -> Option<&LockPackage> {
        let candidates = self.versions_of(&dep.name);
        match &dep.version {
            Some(version) => candidates.into_iter().find(|p| &p.version == version),
            None if candidates.len() == 1 => Some(candidates[0]),
            None => None,
        }
    }

    /// Packages that list `package` as a dependency, in file order.
    pub fn parents_of(&self, package: &LockPackage) -> Vec<&LockPackage> {
        self.packages
            .iter()
            .filter(|parent| {
                parent
                    .dependencies
                    .iter()
                    .any(|dep| self.resolve(dep).is_some_and(|p| std::ptr::eq(p, package)))
            })
            .collect()
    }

    /// Packages of the workspace itself: those with no source.
    pub fn roots(&self) -> Vec<&LockPackage> {
        self.packages
            .iter()
            .filter(|p| p.source.is_none())
            .collect()
    }

    /// Labels of every package reachable from `from`, itself included.
    pub fn reachable_from(&self, from: &LockPackage) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut queue = vec![from];
        while let Some(package) = queue.pop() {
            if seen.insert(package.label()) {
                queue.extend(package.dependencies.iter().filter_map(|d| self.resolve(d)));
            }
        }
        seen
    }

    /// One shortest chain of labels from `from` down to `to`, both included.
    /// Shows why a package is in the lock file.
    pub fn path(&self, from: &LockPackage, to: &LockPackage) -> Option<Vec<String>> {
        self.path_through(from, to, |_| true)
    }

    /// As [`LockFile::path`], passing only through packages that `allowed`
    /// accepts. The two ends are not tested.
    pub fn path_through(
        &self,
        from: &LockPackage,
        to: &LockPackage,
        allowed: impl Fn(&LockPackage) -> bool,
    ) -> Option<Vec<String>> {
        let mut seen = BTreeSet::from([from.label()]);
        let mut frontier = vec![(from, vec![from.label()])];
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for (package, chain) in frontier {
                if std::ptr::eq(package, to) {
                    return Some(chain);
                }
                for child in package.dependencies.iter().filter_map(|d| self.resolve(d)) {
                    if !std::ptr::eq(child, to) && !allowed(child) {
                        continue;
                    }
                    if seen.insert(child.label()) {
                        let mut longer = chain.clone();
                        longer.push(child.label());
                        next.push((child, longer));
                    }
                }
            }
            frontier = next;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::parse_lock;

    const SAMPLE: &str = r#"
[[package]]
name = "app"
version = "0.1.0"
dependencies = [
 "db",
 "tls 0.21.0",
]

[[package]]
name = "db"
version = "0.8.0"
source = "registry"
dependencies = [
 "db-mysql",
 "tls 0.23.0",
]

[[package]]
name = "db-mysql"
version = "0.8.0"
source = "registry"
dependencies = [
 "rsa",
]

[[package]]
name = "rsa"
version = "0.9.0"
source = "registry"

[[package]]
name = "tls"
version = "0.21.0"
source = "registry"

[[package]]
name = "tls"
version = "0.23.0"
source = "registry"

[[package]]
name = "orphan"
version = "1.0.0"
source = "registry"
"#;

    #[test]
    fn the_root_is_the_package_without_a_source() {
        let lock = parse_lock(SAMPLE).unwrap();
        let roots: Vec<&str> = lock.roots().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(roots, ["app"]);
    }

    #[test]
    fn parents_are_per_version() {
        let lock = parse_lock(SAMPLE).unwrap();
        let tls = lock.versions_of("tls");
        let parents = |i: usize| -> Vec<&str> {
            lock.parents_of(tls[i])
                .iter()
                .map(|p| p.name.as_str())
                .collect()
        };
        assert_eq!(parents(0), ["app"]);
        assert_eq!(parents(1), ["db"]);
    }

    #[test]
    fn reachability_and_path() {
        let lock = parse_lock(SAMPLE).unwrap();
        let app = lock.roots()[0];
        let reach = lock.reachable_from(app);
        assert!(reach.contains("rsa 0.9.0"));
        assert!(!reach.contains("orphan 1.0.0"));
        let rsa = lock.versions_of("rsa")[0];
        assert_eq!(
            lock.path(app, rsa).unwrap(),
            ["app 0.1.0", "db 0.8.0", "db-mysql 0.8.0", "rsa 0.9.0"]
        );
        assert_eq!(lock.path(app, lock.versions_of("orphan")[0]), None);
        assert_eq!(lock.path_through(app, rsa, |p| p.name != "db-mysql"), None);
    }

    #[test]
    fn an_unversioned_reference_to_a_name_with_two_versions_does_not_resolve() {
        let lock = parse_lock(SAMPLE).unwrap();
        let dep = crate::DepRef {
            name: "tls".into(),
            version: None,
        };
        assert!(lock.resolve(&dep).is_none());
    }
}
