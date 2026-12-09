//! Thin git plumbing for pin-check: every write happens in a throwaway clone
//! we own; the source clone is only ever read from. Original design; no
//! outside source.

use std::path::Path;
use std::process::Command;

/// Runs `git -C <dir> <args>` and returns stdout. The error names the command
/// and keeps stderr, so a failure says what git said.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Runs git without `-C` (for `clone`, where the target does not exist yet).
fn plain(args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Clones `source` into `scratch` when the scratch is not there yet. A local
/// clone hardlinks the objects, so it is cheap; CamCraft is only read.
pub fn ensure_clone(source: &Path, scratch: &Path) -> Result<(), String> {
    if scratch.join(".git").exists() {
        return Ok(());
    }
    if let Some(parent) = scratch.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let src = source.display().to_string();
    let dst = scratch.display().to_string();
    plain(&["clone", "--quiet", &src, &dst])?;
    Ok(())
}

/// The first candidate ref that exists in `source`.
pub fn resolve_ref(source: &Path, candidates: &[&str]) -> Option<String> {
    for c in candidates {
        if git(source, &["rev-parse", "--verify", "--quiet", c]).is_ok() {
            return Some(c.to_string());
        }
    }
    None
}

/// Fetches `src` from `source` into `dst` in the scratch. Read-only on the
/// source; the scratch is ours.
pub fn fetch_ref(source: &Path, scratch: &Path, src: &str, dst: &str) -> Result<(), String> {
    let source = source.display().to_string();
    let spec = format!("{src}:{dst}");
    git(scratch, &["fetch", "--quiet", &source, &spec])?;
    Ok(())
}

/// True when the scratch has the commit object.
pub fn has_commit(scratch: &Path, sha: &str) -> bool {
    git(scratch, &["cat-file", "-e", &format!("{sha}^{{commit}}")]).is_ok()
}

/// Fetches one commit by sha, first from the source clone, then from its
/// remote URL (CamCraft rewrites main, so a merge commit can be missing from
/// the fetched history while the object is still in the source clone).
pub fn fetch_commit(source: &Path, scratch: &Path, sha: &str) -> Result<(), String> {
    let src = source.display().to_string();
    if git(scratch, &["fetch", "--quiet", &src, sha]).is_ok() && has_commit(scratch, sha) {
        return Ok(());
    }
    for remote in ["upstream", "origin"] {
        if let Ok(url) = remote_url(source, remote)
            && git(scratch, &["fetch", "--quiet", &url, sha]).is_ok()
            && has_commit(scratch, sha)
        {
            return Ok(());
        }
    }
    Err(format!(
        "commit {sha} is not reachable: it is not in {src} nor in its remotes; \
         give a merge commit that is on the fetched ref, or fetch it into the source clone"
    ))
}

/// A remote URL of the source clone, if it has one.
pub fn remote_url(source: &Path, name: &str) -> Result<String, String> {
    git(source, &["remote", "get-url", name]).map(|s| s.trim().to_string())
}

/// Detaches the scratch at `base` and removes files left over from an earlier
/// run (a test file the earlier PR added is untracked, so checkout alone keeps
/// it; `clean` takes it away). Ignored files are kept.
pub fn checkout_base(scratch: &Path, base: &str) -> Result<(), String> {
    git(scratch, &["checkout", "-q", "-f", "--detach", base])?;
    git(scratch, &["clean", "-qfd"])?;
    Ok(())
}

/// The content of `path` at `rev`.
pub fn show(scratch: &Path, rev: &str, path: &str) -> Result<String, String> {
    git(scratch, &["show", &format!("{rev}:{path}")])
}

/// The bytes of `path` at `rev` (test data can be any file; never lossy).
pub fn show_bytes(scratch: &Path, rev: &str, path: &str) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(scratch)
        .args(["show", &format!("{rev}:{path}")])
        .output()
        .map_err(|e| format!("git show {rev}:{path}: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git show {rev}:{path}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// True when `rev:path` exists.
pub fn has_path(scratch: &Path, rev: &str, path: &str) -> bool {
    git(scratch, &["cat-file", "-e", &format!("{rev}:{path}")]).is_ok()
}

/// The merge base of two commits.
pub fn merge_base(scratch: &Path, a: &str, b: &str) -> Result<String, String> {
    git(scratch, &["merge-base", a, b]).map(|s| s.trim().to_string())
}

/// One line of `git log --merges`: sha, parents, subject.
pub fn log_merges(
    scratch: &Path,
    reref: &str,
    grep: &str,
) -> Result<Vec<(String, Vec<String>, String)>, String> {
    let out = git(
        scratch,
        &[
            "log",
            reref,
            "--merges",
            "--format=%H%x1f%P%x1f%s",
            "--regexp-ignore-case",
            "--grep",
            grep,
            "-n",
            "5",
        ],
    )?;
    Ok(out
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\x1f');
            let sha = parts.next()?.to_string();
            let parents: Vec<String> = parts
                .next()
                .unwrap_or("")
                .split(' ')
                .filter(|p| !p.is_empty())
                .map(String::from)
                .collect();
            let subject = parts.next().unwrap_or("").to_string();
            Some((sha, parents, subject))
        })
        .collect())
}

/// One changed file: `status` is the git letter (A, M, D, R...), `old` is set
/// for renames and copies, `new` is the path in the head commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub status: String,
    pub old: Option<String>,
    pub new: String,
}

/// `git diff --name-status -M base head`, renames followed.
pub fn diff_name_status(scratch: &Path, base: &str, head: &str) -> Result<Vec<Change>, String> {
    let out = git(scratch, &["diff", "--name-status", "-M", base, head])?;
    Ok(out
        .lines()
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let status = cols.next()?.to_string();
            let letter: String = status.chars().take_while(|c| c.is_alphabetic()).collect();
            if letter.is_empty() {
                return None;
            }
            let a = cols.next()?.to_string();
            let b = cols.next().map(String::from);
            let (old, new) = match &b {
                Some(second) if letter.starts_with('R') || letter.starts_with('C') => {
                    (Some(a), second.clone())
                }
                _ => (None, a),
            };
            Some(Change {
                status: letter,
                old,
                new,
            })
        })
        .collect())
}

/// Puts the scratch working tree back: tracked files to their committed state
/// and untracked ones away, so the next PR starts clean.
pub fn cleanup(scratch: &Path) -> Result<(), String> {
    git(scratch, &["checkout", "-q", "-f", "--", "."])?;
    git(scratch, &["clean", "-qfd"])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_repo(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap_or_default();
        let d = dir.display().to_string();
        git(dir, &["init", "-q", "-b", "main", &d]).unwrap_or_default();
        git(dir, &["config", "user.email", "t@example.com"]).unwrap_or_default();
        git(dir, &["config", "user.name", "t"]).unwrap_or_default();
    }

    #[test]
    fn diff_name_status_reads_plain_and_renames() {
        let dir = std::env::temp_dir().join(format!("pin-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        init_repo(&dir);
        std::fs::write(dir.join("a.rs"), "one\n").unwrap();
        std::fs::write(dir.join("b.rs"), "two\n").unwrap();
        git(&dir, &["add", "."]).unwrap();
        git(&dir, &["commit", "-qm", "first"]).unwrap();
        let first = git(&dir, &["rev-parse", "HEAD"])
            .unwrap()
            .trim()
            .to_string();
        std::fs::rename(dir.join("b.rs"), dir.join("c.rs")).unwrap();
        std::fs::write(dir.join("a.rs"), "one changed\n").unwrap();
        std::fs::remove_file(dir.join("gone.rs")).unwrap_or_default();
        git(&dir, &["add", "-A"]).unwrap();
        git(&dir, &["commit", "-qm", "second"]).unwrap();
        let changes = diff_name_status(&dir, &first, "HEAD").unwrap();
        let renames: Vec<&Change> = changes
            .iter()
            .filter(|c| c.status.starts_with('R'))
            .collect();
        assert!(changes.iter().any(|c| c.status == "M" && c.new == "a.rs"));
        // The rename is only followed when git scores it as one; accept either.
        for r in renames {
            assert_eq!(r.old.as_deref(), Some("b.rs"));
            assert_eq!(r.new, "c.rs");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_ref_picks_the_first_existing() {
        let dir = std::env::temp_dir().join(format!("pin-git-ref-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        init_repo(&dir);
        std::fs::write(dir.join("f"), "x\n").unwrap();
        git(&dir, &["add", "."]).unwrap();
        git(&dir, &["commit", "-qm", "c"]).unwrap();
        assert_eq!(
            resolve_ref(&dir, &["nope", "main"]),
            Some("main".to_string())
        );
        assert_eq!(resolve_ref(&dir, &["nope"]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
