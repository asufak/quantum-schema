//! Lists the files inside the boundary in a fixed order.

use std::fs;
use std::io;
use std::path::Path;

/// Directory names never entered. `.git` holds history, not the system.
pub const ALWAYS_IGNORED: &[&str] = &[".git"];

/// What the walk found at one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A regular file, with its path relative to the root, using `/`.
    File(String),
    /// A symbolic link. Not followed: its target may lie outside the boundary.
    Symlink(String),
}

/// Walks `root` and returns every file and symbolic link below it, sorted by
/// path, so that two runs give the same order on any platform.
pub fn walk(root: &Path) -> io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    visit(root, "", &mut out)?;
    out.sort_by(|a, b| path_of(a).cmp(path_of(b)));
    Ok(out)
}

fn path_of(entry: &Entry) -> &str {
    match entry {
        Entry::File(p) | Entry::Symlink(p) => p,
    }
}

fn visit(dir: &Path, prefix: &str, out: &mut Vec<Entry>) -> io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name().to_string_lossy().into_owned();
        let relative = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let kind = item.file_type()?;
        if kind.is_symlink() {
            out.push(Entry::Symlink(relative));
        } else if kind.is_dir() {
            if !ALWAYS_IGNORED.contains(&name.as_str()) {
                visit(&item.path(), &relative, out)?;
            }
        } else if kind.is_file() {
            out.push(Entry::File(relative));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod testdir {
    use std::fs;
    use std::path::PathBuf;

    /// A scratch directory removed when dropped.
    pub struct TestDir(pub PathBuf);

    impl TestDir {
        pub fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("qs-ledger-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TestDir(dir)
        }

        pub fn write(&self, relative: &str, contents: &str) {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testdir::TestDir;
    use super::*;

    #[test]
    fn files_are_sorted_and_git_is_not_entered() {
        let dir = TestDir::new("walk");
        dir.write("src/b.rs", "");
        dir.write("src/a.rs", "");
        dir.write("Cargo.toml", "");
        dir.write(".git/HEAD", "ref: refs/heads/main\n");
        dir.write(".github/ci.yml", "");
        let found = walk(&dir.0).unwrap();
        let paths: Vec<&str> = found.iter().map(path_of).collect();
        assert_eq!(
            paths,
            [".github/ci.yml", "Cargo.toml", "src/a.rs", "src/b.rs"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn symbolic_links_are_reported_and_not_followed() {
        let dir = TestDir::new("walk-link");
        dir.write("real.txt", "x");
        std::os::unix::fs::symlink("/", dir.0.join("outside")).unwrap();
        let found = walk(&dir.0).unwrap();
        assert_eq!(
            found,
            [
                Entry::Symlink("outside".into()),
                Entry::File("real.txt".into())
            ]
        );
    }
}
