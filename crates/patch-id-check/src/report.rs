//! The report of one check and its wording (CamCraftLabs#117): the three
//! verdicts, the transition, the evidence fields, and the sentences the label
//! file and the replay table quote. Source: our own design; the verdict
//! wording names git's own patch-id and range-diff.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::rangediff::RangeDiffLine;

/// The issue's three answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// The PR's own diff did not change: the patch-id multisets are equal and
    /// every range-diff line is `=`.
    Unchanged,
    /// The PR's own diff changed: a patch-id differs, or a range-diff line is
    /// `!`, `>` or `<`.
    Changed,
    /// The check cannot decide: a head or the base is not in the clone, a
    /// range holds a merge or an empty commit, a diff is missing, or the
    /// range-diff printed no line.
    CannotTell,
}

impl Verdict {
    /// The word the report and the table use.
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Unchanged => "unchanged",
            Verdict::Changed => "changed",
            Verdict::CannotTell => "cannot-tell",
        }
    }
}

/// How the head moved between the two reviews, the check's own reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Transition {
    /// The new head is a descendant of the old one: commits were added, or
    /// main was merged in.
    Forward,
    /// The new head is not a descendant: the history was rewritten (a rebase
    /// or a force-push).
    Rewrite,
}

/// One of the PR's own commits and its patch-id fingerprint.
#[derive(Debug, Clone, Serialize)]
pub struct CommitInfo {
    pub sha: String,
    pub subject: String,
    pub patch_id: String,
}

/// The whole report of one check, and the content of the label-suggestion
/// file's `report` field.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub verdict: Verdict,
    pub reason: String,
    pub old_head: String,
    pub new_head: String,
    pub base: String,
    pub fork_old: String,
    pub fork_new: String,
    pub transition: Option<Transition>,
    pub commits_old: Vec<CommitInfo>,
    pub commits_new: Vec<CommitInfo>,
    pub range_diff: Vec<RangeDiffLine>,
    /// None when the check stopped before comparing.
    pub patch_ids_equal: Option<bool>,
    /// None when the check stopped before comparing.
    pub range_diff_all_equal: Option<bool>,
}

/// A report for the answers that stop before the comparison.
pub fn skeleton(verdict: Verdict, reason: String, old: &str, new: &str, base: &str) -> Report {
    Report {
        verdict,
        reason,
        old_head: old.to_string(),
        new_head: new.to_string(),
        base: base.to_string(),
        fork_old: String::new(),
        fork_new: String::new(),
        transition: None,
        commits_old: Vec::new(),
        commits_new: Vec::new(),
        range_diff: Vec::new(),
        patch_ids_equal: None,
        range_diff_all_equal: None,
    }
}

fn counts(infos: &[CommitInfo]) -> BTreeMap<&str, usize> {
    let mut m = BTreeMap::new();
    for i in infos {
        *m.entry(i.patch_id.as_str()).or_insert(0) += 1;
    }
    m
}

pub fn multiset_equal(a: &[CommitInfo], b: &[CommitInfo]) -> bool {
    counts(a) == counts(b)
}

pub fn reason_text(
    verdict: Verdict,
    transition: Transition,
    old: &[CommitInfo],
    new: &[CommitInfo],
    pids_equal: bool,
    lines: &[RangeDiffLine],
    all_equal: bool,
) -> String {
    match verdict {
        Verdict::Unchanged => {
            let moved = match transition {
                Transition::Forward => "the head moved forward (commits added or main merged in)",
                Transition::Rewrite => "the history was rewritten (a rebase or a force-push)",
            };
            format!(
                "{moved}, but the PR's own diff did not change: {} own commits on each side, the patch-id multisets are equal and every range-diff line is `=`",
                old.len()
            )
        }
        Verdict::Changed => {
            let mut why = Vec::new();
            if !pids_equal {
                let a = counts(old);
                let b = counts(new);
                let only_old = a
                    .iter()
                    .filter(|(k, v)| b.get(*k).copied().unwrap_or(0) < **v)
                    .count();
                let only_new = b
                    .iter()
                    .filter(|(k, v)| a.get(*k).copied().unwrap_or(0) < **v)
                    .count();
                why.push(format!(
                    "the patch-id multisets differ ({} own commits old, {} new; {only_old} id(s) only in the old range, {only_new} only in the new)",
                    old.len(),
                    new.len()
                ));
            }
            if !all_equal {
                let n = |m: &str| lines.iter().filter(|l| l.mark == m).count();
                why.push(format!(
                    "the range-diff shows {} changed (`!`), {} added (`>`) and {} dropped (`<`) commit(s)",
                    n("!"),
                    n(">"),
                    n("<")
                ));
            }
            format!("the PR's own diff changed: {}", why.join("; "))
        }
        Verdict::CannotTell => "the check cannot decide".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rangediff;

    fn info(pid: &str) -> CommitInfo {
        CommitInfo {
            sha: pid.to_string(),
            subject: String::new(),
            patch_id: pid.to_string(),
        }
    }

    #[test]
    fn multiset_counts_duplicates() {
        let a = vec![info("p"), info("q")];
        let b = vec![info("p"), info("p")];
        assert!(!multiset_equal(&a, &b));
        assert!(multiset_equal(&a, &[info("q"), info("p")]));
        assert!(multiset_equal(&a, &a));
    }

    #[test]
    fn reason_names_the_transition() {
        let lines = rangediff::parse("1:  abc1234 = 1:  def5678 s");
        let r = reason_text(
            Verdict::Unchanged,
            Transition::Rewrite,
            &[info("p")],
            &[info("p")],
            true,
            &lines,
            true,
        );
        assert!(r.contains("rewritten"));
        assert!(r.contains("did not change"));
    }
}
