//! Thin read-only git plumbing for the check (CamCraftLabs#117). git runs as
//! an external program; its code is never vendored or linked here. The diff
//! settings are pinned so a fingerprint does not depend on the user's config.
//! Source: our own design; the behaviour is git's documented diff, patch-id
//! and range-diff.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// The config pinned for every git call, so two runs on the same commits give
/// the same patch text: no path quoting, the myers diff algorithm, the default
/// rename limit.
const PINNED_CONFIG: &[&str] = &[
    "-c",
    "core.quotepath=false",
    "-c",
    "diff.algorithm=myers",
    "-c",
    "diff.renameLimit=1000",
];

struct Run {
    stdout: String,
    code: i32,
    stderr: String,
}

/// Runs `git -C <dir> <pinned config> <args>`; the result keeps the exit code
/// and stderr for the callers where a non-zero exit is an answer.
fn run(dir: &Path, args: &[&str]) -> Result<Run, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(PINNED_CONFIG).args(args);
    let out = cmd
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    Ok(Run {
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        code: out.status.code().unwrap_or(-1),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

/// Runs git and returns stdout; a non-zero exit is an error that names the
/// command and keeps what git said on stderr.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let r = run(dir, args)?;
    if r.code == 0 {
        Ok(r.stdout)
    } else {
        Err(format!(
            "git {} failed (exit {}): {}",
            args.join(" "),
            r.code,
            r.stderr.trim()
        ))
    }
}

/// The commit a revision names, as a full sha; an error when it names none.
pub fn rev_parse_commit(dir: &Path, rev: &str) -> Result<String, String> {
    let out = git(
        dir,
        &["rev-parse", "--verify", &format!("{rev}^{{commit}}")],
    )?;
    Ok(out.trim().to_string())
}

/// True when `a` is an ancestor of `b` (the new head of a PR is a descendant
/// of the reviewed one when only commits were added).
pub fn is_ancestor(dir: &Path, a: &str, b: &str) -> Result<bool, String> {
    let r = run(dir, &["merge-base", "--is-ancestor", a, b])?;
    match r.code {
        0 => Ok(true),
        1 => Ok(false),
        _ => Err(format!(
            "git merge-base --is-ancestor {a} {b} failed (exit {}): {}",
            r.code,
            r.stderr.trim()
        )),
    }
}

/// The best common ancestor of two commits; None when they share none.
pub fn merge_base(dir: &Path, a: &str, b: &str) -> Result<Option<String>, String> {
    let r = run(dir, &["merge-base", a, b])?;
    match r.code {
        0 => {
            let s = r.stdout.trim();
            Ok(if s.is_empty() {
                None
            } else {
                Some(s.to_string())
            })
        }
        1 => Ok(None),
        _ => Err(format!(
            "git merge-base {a} {b} failed (exit {}): {}",
            r.code,
            r.stderr.trim()
        )),
    }
}

/// The merge commits of a revision set (`a..b`, or `b ^a ^c`), oldest first.
pub fn merge_commits(dir: &Path, revs: &[&str]) -> Result<Vec<String>, String> {
    let mut args = vec!["rev-list", "--merges", "--reverse"];
    args.extend_from_slice(revs);
    let out = git(dir, &args)?;
    Ok(out
        .lines()
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .collect())
}

/// The number of parents of a commit.
pub fn parent_count(dir: &Path, commit: &str) -> Result<usize, String> {
    let out = git(dir, &["rev-list", "--parents", "-n", "1", commit])?;
    Ok(out.split_whitespace().count().saturating_sub(1))
}

/// The remerge diff of a two-parent merge: git re-does the merge of the two
/// parents by itself and diffs that result against the recorded merge
/// (`git show --remerge-diff`, git 2.36 or later). Empty when the merge is
/// exactly what git builds alone; text when the merge was amended, had a
/// conflict resolved, or carries any change of its own. git keeps the
/// re-merge objects in a temporary store, so the clone stays unwritten.
/// Source: git's documented `--remerge-diff`.
pub fn remerge_diff(dir: &Path, merge: &str) -> Result<String, String> {
    git(
        dir,
        &[
            "show",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--format=",
            "--remerge-diff",
            merge,
        ],
    )
}

/// One commit's diff for the patch-id: pinned config, no color, no external
/// diff or textconv, renames on, binary payloads included, context 3. The
/// binary payloads are what lets a changed binary file change the fingerprint.
/// Source: git's documented diff and patch-id behaviour.
pub fn commit_diff(dir: &Path, commit: &str) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(PINNED_CONFIG).args([
        "diff",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--find-renames",
        "--binary",
        "--unified=3",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        &format!("{commit}^"),
        commit,
    ]);
    let out = cmd
        .output()
        .map_err(|e| format!("git diff {commit}: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git diff {commit}^ {commit} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The patch-id(s) of a patch text: `git patch-id --stable`, the first field
/// of each line. Source: git's documented patch-id.
pub fn patch_ids(dir: &Path, patch: &[u8]) -> Result<Vec<String>, String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(PINNED_CONFIG)
        .args(["patch-id", "--stable"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git patch-id: {e}"))?;
    let mut pipe = child
        .stdin
        .take()
        .ok_or_else(|| "git patch-id: no stdin pipe".to_string())?;
    let data = patch.to_vec();
    let writer = std::thread::spawn(move || pipe.write_all(&data));
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git patch-id: {e}"))?;
    writer
        .join()
        .map_err(|_| "git patch-id: the stdin writer failed".to_string())?
        .map_err(|e| format!("git patch-id: writing the patch: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git patch-id failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    Ok(text
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect())
}

/// The range-diff of two ranges: git's own range-diff, no color.
pub fn range_diff(dir: &Path, old_range: &str, new_range: &str) -> Result<String, String> {
    git(dir, &["range-diff", "--no-color", old_range, new_range])
}

/// One (sha, subject) per commit of a range, oldest first, merges left out.
pub fn log_subjects(dir: &Path, range: &str) -> Result<Vec<(String, String)>, String> {
    let out = git(
        dir,
        &[
            "log",
            "--no-merges",
            "--reverse",
            "--no-color",
            "--format=%H%x09%s",
            range,
        ],
    )?;
    let mut v = Vec::new();
    for line in out.lines() {
        let (sha, subject) = line
            .split_once('\t')
            .ok_or_else(|| format!("git log gave a line without a tab: `{line}`"))?;
        v.push((sha.to_string(), subject.to_string()));
    }
    Ok(v)
}
