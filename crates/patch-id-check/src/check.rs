//! The deterministic check of CamCraftLabs#117: does the PR's own diff still
//! stand between its two heads? git patch-id and git range-diff only, nothing
//! else. Source: our own design; the two fingerprints are git's documented
//! patch-id and range-diff, run as external programs.

use std::path::Path;

use crate::git;
use crate::rangediff;
use crate::report::{
    CommitInfo, Report, Transition, Verdict, multiset_equal, reason_text, skeleton,
};

/// Runs the check on one PR's two heads. `base` is a commit on the PR's base
/// branch (for a merged PR, the merge commit's first parent); each head's own
/// commits are the ones between its fork point on that branch and the head.
/// Ok holds a report for all three verdicts; Err is a tool failure (the path
/// is not a readable git repository), not a review answer.
pub fn check(repo: &Path, old: &str, new: &str, base: &str) -> Result<Report, String> {
    git::git(repo, &["rev-parse", "--git-dir"]).map_err(|e| {
        format!(
            "repo `{}` is not a readable git repository: {e}",
            repo.display()
        )
    })?;
    let old_sha = resolve(repo, "old head", old);
    let new_sha = resolve(repo, "new head", new);
    let base_sha = resolve(repo, "base", base);
    let mut errors: Vec<&str> = Vec::new();
    if let Err(e) = old_sha.as_ref() {
        errors.push(e);
    }
    if let Err(e) = new_sha.as_ref() {
        errors.push(e);
    }
    if let Err(e) = base_sha.as_ref() {
        errors.push(e);
    }
    if !errors.is_empty() {
        return Ok(skeleton(
            Verdict::CannotTell,
            errors.join("; "),
            old,
            new,
            base,
        ));
    }
    let (old_sha, new_sha, base_sha) = (old_sha?, new_sha?, base_sha?);
    let fork_old = match git::merge_base(repo, &old_sha, &base_sha)? {
        Some(s) => s,
        None => {
            return Ok(skeleton(
                Verdict::CannotTell,
                format!(
                    "the old head `{old_sha}` and the base `{base_sha}` share no common ancestor: is the base on the PR's base branch?"
                ),
                &old_sha,
                &new_sha,
                &base_sha,
            ));
        }
    };
    let fork_new = match git::merge_base(repo, &new_sha, &base_sha)? {
        Some(s) => s,
        None => {
            return Ok(skeleton(
                Verdict::CannotTell,
                format!(
                    "the new head `{new_sha}` and the base `{base_sha}` share no common ancestor: is the base on the PR's base branch?"
                ),
                &old_sha,
                &new_sha,
                &base_sha,
            ));
        }
    };
    let transition = if git::is_ancestor(repo, &old_sha, &new_sha)? {
        Transition::Forward
    } else {
        Transition::Rewrite
    };
    let range_old = format!("{fork_old}..{old_sha}");
    let range_new = format!("{fork_new}..{new_sha}");
    // A merge of the base branch (a refresh of main into the branch) keeps
    // the own-commits list intact, and git range-diff skips merge commits;
    // a merge that brings in commits the base branch does not have is not a
    // linear series of own commits, so the check refuses it, and so it does a
    // merge of more than two parents. A merge that is new since the reviewed
    // head must also be exactly the merge git builds by itself: range-diff and
    // the patch-ids never see a merge's own changes (an amended merge, a
    // resolved conflict), so such a change is a cannot-tell, never an
    // unchanged. A merge the old head already has is part of the reviewed
    // head and the same commit on the new head.
    let mut merges = git::merge_commits(repo, &[&range_old])?;
    merges.extend(git::merge_commits(repo, &[&range_new])?);
    let not_old = format!("^{old_sha}");
    let not_fork = format!("^{fork_new}");
    let unreviewed = git::merge_commits(repo, &[&new_sha, &not_old, &not_fork])?;
    for m in &merges {
        if let Some(why) = merge_not_plain(repo, m, unreviewed.contains(m))? {
            return Ok(skeleton(
                Verdict::CannotTell,
                why,
                &old_sha,
                &new_sha,
                &base_sha,
            ));
        }
        match git::rev_parse_commit(repo, &format!("{m}^2")) {
            Ok(brought) => {
                if !git::is_ancestor(repo, &brought, &base_sha)? {
                    let shown: String = brought.chars().take(8).collect();
                    return Ok(skeleton(
                        Verdict::CannotTell,
                        format!(
                            "the merge commit `{m}` brings in commits the base branch does not have (`{shown}` is not on the base): the check compares a linear series of own commits"
                        ),
                        &old_sha,
                        &new_sha,
                        &base_sha,
                    ));
                }
            }
            Err(e) => {
                return Ok(skeleton(
                    Verdict::CannotTell,
                    format!("the merge commit `{m}` has no readable second parent: {e}"),
                    &old_sha,
                    &new_sha,
                    &base_sha,
                ));
            }
        }
    }
    let subjects_old = git::log_subjects(repo, &range_old)?;
    let subjects_new = git::log_subjects(repo, &range_new)?;
    if subjects_old.is_empty() || subjects_new.is_empty() {
        let side = if subjects_old.is_empty() {
            "the old head"
        } else {
            "the new head"
        };
        return Ok(skeleton(
            Verdict::CannotTell,
            format!("{side} has no own commits in its range: the head sits on the base branch"),
            &old_sha,
            &new_sha,
            &base_sha,
        ));
    }
    let fingerprints = fingerprint(repo, &subjects_old)
        .and_then(|o| fingerprint(repo, &subjects_new).map(|n| (o, n)));
    let (commits_old, commits_new) = match fingerprints {
        Ok(pair) => pair,
        Err(e) => {
            return Ok(skeleton(
                Verdict::CannotTell,
                e,
                &old_sha,
                &new_sha,
                &base_sha,
            ));
        }
    };
    let rd_out = match git::range_diff(repo, &range_old, &range_new) {
        Ok(s) => s,
        Err(e) => {
            return Ok(skeleton(
                Verdict::CannotTell,
                format!("git range-diff failed: {e}"),
                &old_sha,
                &new_sha,
                &base_sha,
            ));
        }
    };
    let lines = rangediff::parse(&rd_out);
    if lines.is_empty() {
        return Ok(skeleton(
            Verdict::CannotTell,
            "git range-diff printed no line for two non-empty ranges; the output is not what the check expects".to_string(),
            &old_sha, &new_sha, &base_sha,
        ));
    }
    let pids_equal = multiset_equal(&commits_old, &commits_new);
    let all_equal = lines.iter().all(|l| l.mark == "=");
    let verdict = if pids_equal && all_equal {
        Verdict::Unchanged
    } else {
        Verdict::Changed
    };
    let reason = reason_text(
        verdict,
        transition,
        &commits_old,
        &commits_new,
        pids_equal,
        &lines,
        all_equal,
    );
    Ok(Report {
        verdict,
        reason,
        old_head: old_sha,
        new_head: new_sha,
        base: base_sha,
        fork_old,
        fork_new,
        transition: Some(transition),
        commits_old,
        commits_new,
        range_diff: lines,
        patch_ids_equal: Some(pids_equal),
        range_diff_all_equal: Some(all_equal),
    })
}

/// Why a merge commit is not a plain two-parent merge (and, when `new` says
/// it is new since the reviewed head, one that git builds by itself), or
/// None when it is one.
fn merge_not_plain(repo: &Path, m: &str, new: bool) -> Result<Option<String>, String> {
    let parents = git::parent_count(repo, m)?;
    if parents != 2 {
        return Ok(Some(format!(
            "the merge commit `{m}` has {parents} parents: the check reads two-parent merges only"
        )));
    }
    if !new {
        return Ok(None);
    }
    let rd = match git::remerge_diff(repo, m) {
        Ok(s) => s,
        Err(e) => {
            return Ok(Some(format!(
                "cannot re-do the merge commit `{m}` (git show --remerge-diff): {e}"
            )));
        }
    };
    if rd.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(format!(
            "the merge commit `{m}` is not the merge git builds by itself (an amended merge or a resolved conflict): range-diff and patch-id do not see a merge's own changes, so a person must read it"
        )))
    }
}

fn resolve(repo: &Path, what: &str, rev: &str) -> Result<String, String> {
    git::rev_parse_commit(repo, rev)
        .map_err(|e| format!("the {what} `{rev}` is not a commit in this clone: {e}"))
}

/// One (sha, subject, patch-id) per commit; an Err message for the cannot-tell
/// cases (a missing parent object, an empty commit).
fn fingerprint(repo: &Path, subjects: &[(String, String)]) -> Result<Vec<CommitInfo>, String> {
    let mut out = Vec::new();
    for (sha, subject) in subjects {
        let diff = git::commit_diff(repo, sha)
            .map_err(|e| format!("cannot take the diff of `{sha}`: {e}"))?;
        let pids = git::patch_ids(repo, &diff)
            .map_err(|e| format!("git patch-id failed for `{sha}`: {e}"))?;
        match pids.as_slice() {
            [one] => out.push(CommitInfo {
                sha: sha.clone(),
                subject: subject.clone(),
                patch_id: one.clone(),
            }),
            [] => {
                return Err(format!(
                    "commit `{sha}` has an empty diff; git patch-id gives it no patch-id"
                ));
            }
            many => {
                return Err(format!(
                    "git patch-id gave `{sha}` {} ids, expected one",
                    many.len()
                ));
            }
        }
    }
    Ok(out)
}
