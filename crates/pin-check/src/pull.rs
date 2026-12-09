//! Resolves a CamCraft pull request to the commits pin-check needs: the merge
//! commit on main, the base commit (the PR's fork point, the "parent" the
//! tests must fail on) and the head commit. Original design; no outside
//! source.

use std::path::Path;

use crate::git;

/// The commits of one pull request.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pull {
    pub pr: u32,
    /// The merge commit on main (or the one given with `--merge`).
    pub merge: String,
    /// The PR's fork point from main: the base commit the test changes are
    /// replayed on.
    pub base: String,
    /// The PR's head commit: the test files are taken from here.
    pub head: String,
    /// The ref the merge commit was found on, when it was looked up.
    pub found_on: Option<String>,
}

/// Where the merge commit is looked for, in order. CamCraft rewrites main and
/// the maintainer's local main can differ from upstream, so `upstream/main`
/// comes first; an explicit `--ref` replaces the whole list.
pub fn default_ref_candidates() -> &'static [&'static str] {
    &[
        "refs/remotes/upstream/main",
        "refs/remotes/origin/main",
        "refs/heads/main",
    ]
}

fn ref_candidates(explicit: Option<&str>) -> Vec<String> {
    match explicit {
        Some(r) => vec![r.to_string()],
        None => default_ref_candidates()
            .iter()
            .map(|s| s.to_string())
            .collect(),
    }
}

/// Brings the scratch clone up to date: clones it from `source` when missing,
/// then fetches the main ref into `refs/pin/main`.
pub fn prepare(
    source: &Path,
    scratch: &Path,
    explicit_ref: Option<&str>,
) -> Result<String, String> {
    git::ensure_clone(source, scratch)?;
    let candidates = ref_candidates(explicit_ref);
    let names: Vec<&str> = candidates.iter().map(String::as_str).collect();
    let src = git::resolve_ref(source, &names).ok_or_else(|| {
        format!(
            "none of these refs exist in {}: {}",
            source.display(),
            names.join(", ")
        )
    })?;
    git::fetch_ref(source, scratch, &src, "refs/pin/main")?;
    Ok(src)
}

/// Looks the merge commit up on `refs/pin/main` by the subject CamCraft's
/// merge commits carry.
fn lookup_merge(scratch: &Path, pr: u32) -> Result<(String, Vec<String>, String), String> {
    let grep = format!("pull request #{pr} from");
    let merges = git::log_merges(scratch, "refs/pin/main", &grep)?;
    for (sha, parents, subject) in merges {
        if merge_subject_matches(pr, &subject) {
            return Ok((sha, parents, subject));
        }
    }
    Err(format!(
        "no `Merge pull request #{pr} from ...` commit on refs/pin/main; CamCraft rewrites \
         main, so pass the merge commit with --merge <sha>"
    ))
}

/// True when a merge commit's subject is CamCraft's merge subject for this
/// PR: `Merge pull request #<pr> from ...` (the shape CamCraft's merge
/// commits carry). The lookup guard of `lookup_merge`.
fn merge_subject_matches(pr: u32, subject: &str) -> bool {
    subject
        .to_lowercase()
        .starts_with(&format!("merge pull request #{pr} from "))
}

/// Resolves the pull request: the merge commit (looked up or given), its two
/// parents, and the base as the merge base of the main-side parent and the
/// head (the PR's fork point, not the main tip at merge time).
pub fn resolve(
    source: &Path,
    scratch: &Path,
    pr: u32,
    merge: Option<&str>,
    base: Option<&str>,
    explicit_ref: Option<&str>,
) -> Result<(Pull, String), String> {
    let found_on = prepare(source, scratch, explicit_ref)?;
    let (merge_sha, parents, subject) = match merge {
        Some(sha) => {
            if !git::has_commit(scratch, sha) {
                git::fetch_commit(source, scratch, sha)?;
            }
            let out = git::git(scratch, &["log", "-1", "--format=%H%x1f%P%x1f%s", sha])?;
            let mut parts = out.split('\x1f');
            let full = parts.next().unwrap_or(sha).to_string();
            let ps: Vec<String> = parts
                .next()
                .unwrap_or("")
                .split(' ')
                .filter(|p| !p.is_empty())
                .map(String::from)
                .collect();
            let subj = parts.next().unwrap_or("").to_string();
            if ps.len() != 2 {
                return Err(format!(
                    "merge commit {sha} has {} parents, expected 2 (`{subj}`)",
                    ps.len()
                ));
            }
            (full, ps, subj)
        }
        None => lookup_merge(scratch, pr)?,
    };
    let (main_side, head) = (parents[0].clone(), parents[1].clone());
    let base = match base {
        Some(b) => b.to_string(),
        None => git::merge_base(scratch, &main_side, &head)?,
    };
    Ok((
        Pull {
            pr,
            merge: merge_sha,
            base,
            head,
            found_on: merge.is_none().then(|| found_on.clone()),
        },
        subject,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_ref_replaces_the_candidates() {
        assert_eq!(ref_candidates(Some("refs/heads/x"))[0], "refs/heads/x");
        assert_eq!(ref_candidates(None).len(), 3);
        assert_eq!(ref_candidates(None)[0], "refs/remotes/upstream/main");
    }

    #[test]
    fn merge_subject_must_match_the_pr_number() {
        // The lookup guard is `merge_subject_matches` itself (N1): a change
        // to the guard fails here.
        assert!(merge_subject_matches(42, "Merge pull request #42 from a/b"));
        assert!(merge_subject_matches(42, "merge pull request #42 from a/b"));
        assert!(!merge_subject_matches(
            42,
            "Merge pull request #420 from a/b"
        ));
        assert!(!merge_subject_matches(42, "fix: thing (#42)"));
    }
}
