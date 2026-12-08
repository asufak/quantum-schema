//! Reads the checked-out commit id from `.git`, without running git.

use std::fs;
use std::path::Path;

/// The commit id checked out in `root`, if `root` is a git work tree whose
/// HEAD can be resolved by reading files.
pub fn git_revision(root: &Path) -> Option<String> {
    let git = root.join(".git");
    let head = fs::read_to_string(git.join("HEAD")).ok()?;
    let head = head.trim();
    let Some(reference) = head.strip_prefix("ref: ") else {
        return is_commit_id(head).then(|| head.to_string());
    };
    if let Ok(direct) = fs::read_to_string(git.join(reference)) {
        let id = direct.trim();
        if is_commit_id(id) {
            return Some(id.to_string());
        }
    }
    let packed = fs::read_to_string(git.join("packed-refs")).ok()?;
    packed.lines().find_map(|line| {
        let (id, name) = line.split_once(' ')?;
        (name == reference && is_commit_id(id)).then(|| id.to_string())
    })
}

/// As [`git_revision`], looking also in the directories above `root`:
/// a system is often one directory of a repository. Returns the commit
/// and where `root` lies inside the work tree, empty when `root` is the
/// work tree itself. The nearest `.git` decides; if its commit cannot be
/// read, nothing further up is tried.
pub fn git_revision_above(root: &Path) -> Option<(String, String)> {
    let root = root.canonicalize().ok()?;
    let mut dir = root.as_path();
    loop {
        if dir.join(".git").exists() {
            let inside = root.strip_prefix(dir).ok()?;
            let inside = inside
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            return git_revision(dir).map(|id| (id, inside));
        }
        dir = dir.parent()?;
    }
}

fn is_commit_id(text: &str) -> bool {
    (text.len() == 40 || text.len() == 64) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::testdir::TestDir;

    const ID: &str = "dbf922f5c13b44e96b8509e111a96db37784b9e1";

    #[test]
    fn a_directory_inside_a_work_tree() {
        let dir = TestDir::new("rev-above");
        dir.write(".git/HEAD", &format!("{ID}\n"));
        dir.write("server/app/Cargo.toml", "");
        let inside = dir.0.join("server/app");
        assert_eq!(git_revision(&inside), None);
        assert_eq!(
            git_revision_above(&inside),
            Some((ID.to_string(), "server/app".to_string()))
        );
        assert_eq!(
            git_revision_above(&dir.0.canonicalize().unwrap()),
            Some((ID.to_string(), String::new()))
        );
    }

    /// A nearer `.git` that cannot be read is not passed over for one
    /// further up: that would name the wrong repository.
    #[test]
    fn the_nearest_repository_decides() {
        let dir = TestDir::new("rev-nearest");
        dir.write(".git/HEAD", &format!("{ID}\n"));
        dir.write("vendored/.git/HEAD", "ref: refs/heads/gone\n");
        assert_eq!(git_revision_above(&dir.0.join("vendored")), None);
    }

    #[test]
    fn detached_head() {
        let dir = TestDir::new("rev-detached");
        dir.write(".git/HEAD", &format!("{ID}\n"));
        assert_eq!(git_revision(&dir.0).as_deref(), Some(ID));
    }

    #[test]
    fn branch_with_a_loose_ref() {
        let dir = TestDir::new("rev-loose");
        dir.write(".git/HEAD", "ref: refs/heads/master\n");
        dir.write(".git/refs/heads/master", &format!("{ID}\n"));
        assert_eq!(git_revision(&dir.0).as_deref(), Some(ID));
    }

    #[test]
    fn branch_with_a_packed_ref() {
        let dir = TestDir::new("rev-packed");
        dir.write(".git/HEAD", "ref: refs/heads/master\n");
        dir.write(
            ".git/packed-refs",
            &format!("# pack-refs with: peeled fully-peeled sorted\n{ID} refs/heads/master\n"),
        );
        assert_eq!(git_revision(&dir.0).as_deref(), Some(ID));
    }

    #[test]
    fn not_a_repository() {
        let dir = TestDir::new("rev-none");
        assert_eq!(git_revision(&dir.0), None);
    }
}
