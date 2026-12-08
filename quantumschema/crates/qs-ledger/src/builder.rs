//! Builds the ledger as readers report what they examined.

use crate::{sha256_hex, walk, Entry};
use qs_model::{Examined, Ledger, LedgerFile, LedgerTotals};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Reason recorded for a file no reader looked at.
pub const NO_READER: &str = "No reader for this kind of file in this version";

/// Tracks every file inside the boundary.
///
/// Every file starts as not examined. Readers call [`LedgerBuilder::mark`]
/// as they work. A file's state only ever moves towards "read in full".
pub struct LedgerBuilder {
    root: PathBuf,
    files: BTreeMap<String, LedgerFile>,
}

fn rank(examined: Examined) -> u8 {
    match examined {
        Examined::NotExamined => 0,
        Examined::Skipped => 1,
        Examined::Searched => 2,
        Examined::ReadPart => 3,
        Examined::ReadFull => 4,
    }
}

impl LedgerBuilder {
    /// Walks `root` and hashes every file.
    pub fn scan(root: &Path) -> io::Result<Self> {
        let mut files = BTreeMap::new();
        for entry in walk(root)? {
            let file = match entry {
                Entry::File(path) => {
                    let bytes = fs::read(root.join(&path))?;
                    LedgerFile {
                        sha256: sha256_hex(&bytes),
                        examined: Examined::NotExamined,
                        reason: Some(NO_READER.to_string()),
                        path,
                    }
                }
                Entry::Symlink(path) => LedgerFile {
                    // A link has no contents of its own; hash its path so the
                    // entry is still well-formed.
                    sha256: sha256_hex(path.as_bytes()),
                    examined: Examined::Skipped,
                    reason: Some(
                        "Symbolic link: not followed, its target may be outside the boundary"
                            .to_string(),
                    ),
                    path,
                },
            };
            files.insert(file.path.clone(), file);
        }
        Ok(LedgerBuilder {
            root: root.to_path_buf(),
            files,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Paths of all regular files, in order.
    pub fn paths(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    /// Reads a file inside the boundary. Fails for paths the walk did not find.
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        if !self.files.contains_key(path) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("{path} is not inside the boundary"),
            ));
        }
        fs::read(self.root.join(path))
    }

    /// Records how a file was examined. A weaker state never replaces a
    /// stronger one. Returns false if the path is not in the ledger.
    pub fn mark(&mut self, path: &str, examined: Examined, reason: Option<&str>) -> bool {
        let Some(file) = self.files.get_mut(path) else {
            return false;
        };
        if rank(examined) >= rank(file.examined) {
            file.examined = examined;
            file.reason = reason.map(str::to_string);
        }
        true
    }

    /// The finished ledger. Its totals are counted from the entries, so they
    /// always add up.
    pub fn finish(self) -> Ledger {
        self.snapshot()
    }

    /// The ledger as it stands, for a run that goes on reading after it.
    pub fn snapshot(&self) -> Ledger {
        let files: Vec<LedgerFile> = self.files.values().cloned().collect();
        let totals = LedgerTotals::count(&files);
        Ledger { files, totals }
    }

    /// How a file stands in the ledger, if it is in it.
    pub fn file(&self, path: &str) -> Option<&LedgerFile> {
        self.files.get(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::testdir::TestDir;

    fn sample() -> TestDir {
        let dir = TestDir::new(&format!("builder-{:?}", std::thread::current().id()));
        dir.write("Cargo.toml", "[package]\n");
        dir.write("src/main.rs", "fn main() {}\n");
        dir.write("README.md", "hello\n");
        dir
    }

    #[test]
    fn every_file_starts_not_examined_with_a_reason() {
        let dir = sample();
        let ledger = LedgerBuilder::scan(&dir.0).unwrap().finish();
        assert_eq!(ledger.totals.in_scope, 3);
        assert_eq!(ledger.totals.not_examined, 3);
        assert!(ledger
            .files
            .iter()
            .all(|f| f.reason.as_deref() == Some(NO_READER)));
        assert!(ledger.totals.adds_up());
    }

    #[test]
    fn marking_moves_a_file_and_totals_follow() {
        let dir = sample();
        let mut builder = LedgerBuilder::scan(&dir.0).unwrap();
        assert!(builder.mark("src/main.rs", Examined::ReadFull, None));
        let ledger = builder.finish();
        assert_eq!(
            (ledger.totals.read_full, ledger.totals.not_examined),
            (1, 2)
        );
        let main = ledger
            .files
            .iter()
            .find(|f| f.path == "src/main.rs")
            .unwrap();
        assert_eq!(main.reason, None);
    }

    #[test]
    fn a_weaker_mark_does_not_undo_a_stronger_one() {
        let dir = sample();
        let mut builder = LedgerBuilder::scan(&dir.0).unwrap();
        builder.mark("README.md", Examined::ReadFull, None);
        builder.mark("README.md", Examined::Searched, None);
        let ledger = builder.finish();
        assert_eq!(ledger.totals.read_full, 1);
    }

    #[test]
    fn a_snapshot_leaves_the_builder_usable() {
        let dir = sample();
        let mut builder = LedgerBuilder::scan(&dir.0).unwrap();
        builder.mark("README.md", Examined::Searched, None);
        let before = builder.snapshot();
        assert_eq!(before.totals.searched, 1);
        builder.mark("README.md", Examined::ReadFull, None);
        assert_eq!(
            builder.file("README.md").unwrap().examined,
            Examined::ReadFull
        );
        assert_eq!(builder.file("nope.rs"), None);
        // The earlier snapshot is a copy: it did not move.
        assert_eq!(before.totals.searched, 1);
        assert_eq!(builder.finish().totals.read_full, 1);
    }

    #[test]
    fn unknown_paths_are_refused() {
        let dir = sample();
        let mut builder = LedgerBuilder::scan(&dir.0).unwrap();
        assert!(!builder.mark("nope.rs", Examined::ReadFull, None));
        assert!(builder.read("../outside").is_err());
    }

    #[test]
    fn hashes_are_of_the_contents() {
        let dir = sample();
        let ledger = LedgerBuilder::scan(&dir.0).unwrap().finish();
        let readme = ledger.files.iter().find(|f| f.path == "README.md").unwrap();
        assert_eq!(readme.sha256, sha256_hex(b"hello\n"));
    }
}
