//! The replay of CamCraftLabs#117 over a pinned case list: one JSON object per
//! line, each a re-review transition of a merged PR ({pr, merge, old, new}).
//! The case file is data; the clone is only read; the results stay here,
//! nothing is posted on CamCraft PRs. Our own design.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::check;
use crate::git;
use crate::label::LABEL_CLEAN_HEAD;
use crate::report::{Report, Transition, Verdict};

/// One re-review transition: the PR, its merge commit (the anchor is the
/// merge commit's first parent, main at the merge), and the two heads the
/// reviews were posted on.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Case {
    pub pr: u32,
    pub merge: String,
    pub old: String,
    pub new: String,
    #[serde(default)]
    pub note: Option<String>,
}

/// One case's result. `report` is None only when the case itself did not
/// resolve (the merge commit is not in the clone).
#[derive(Debug, Serialize)]
pub struct CaseResult {
    pub case: Case,
    pub verdict: Verdict,
    pub reason: String,
    pub transition: Option<Transition>,
    pub report: Option<Report>,
}

/// The counts of one replay run.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub cases: usize,
    pub unchanged: usize,
    pub changed: usize,
    pub cannot_tell: usize,
    pub forward: usize,
    pub rewrite: usize,
}

/// Reads the case file, one JSON object per line.
pub fn read_cases(path: &Path) -> Result<Vec<Case>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read the case file `{}`: {e}", path.display()))?;
    let mut cases = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let case: Case = serde_json::from_str(line)
            .map_err(|e| format!("case file line {} is not a case: {e}", i + 1))?;
        cases.push(case);
    }
    Ok(cases)
}

/// Runs the check on every case. A case whose merge commit is not in the
/// clone, or whose check fails, is a cannot-tell row, not a stop.
pub fn run(repo: &Path, cases: &[Case]) -> Result<(Vec<CaseResult>, Summary), String> {
    let mut results = Vec::new();
    for case in cases {
        let anchor = git::rev_parse_commit(repo, &format!("{}^1", case.merge));
        match anchor {
            Ok(anchor) => {
                let report = match check::check(repo, &case.old, &case.new, &anchor) {
                    Ok(r) => r,
                    Err(e) => {
                        results.push(CaseResult {
                            verdict: Verdict::CannotTell,
                            reason: format!("the check failed: {e}"),
                            transition: None,
                            report: None,
                            case: case.clone(),
                        });
                        continue;
                    }
                };
                results.push(CaseResult {
                    verdict: report.verdict,
                    reason: report.reason.clone(),
                    transition: report.transition,
                    report: Some(report),
                    case: case.clone(),
                });
            }
            Err(e) => results.push(CaseResult {
                verdict: Verdict::CannotTell,
                reason: format!(
                    "the merge commit `{}` is not a commit in this clone: {e}",
                    case.merge
                ),
                transition: None,
                report: None,
                case: case.clone(),
            }),
        }
    }
    let count = |v: Verdict| results.iter().filter(|r| r.verdict == v).count();
    let moved = |t: Transition| results.iter().filter(|r| r.transition == Some(t)).count();
    let summary = Summary {
        cases: results.len(),
        unchanged: count(Verdict::Unchanged),
        changed: count(Verdict::Changed),
        cannot_tell: count(Verdict::CannotTell),
        forward: moved(Transition::Forward),
        rewrite: moved(Transition::Rewrite),
    };
    Ok((results, summary))
}

/// The markdown table of one run: one row per re-review transition.
pub fn table_markdown(results: &[CaseResult], summary: &Summary) -> String {
    let mut out = String::new();
    out.push_str("| PR | transition | old head | new head | patch-ids equal | range-diff all `=` | verdict | label |\n");
    out.push_str("|---|---|---|---|---|---|---|---|\n");
    for r in results {
        let report = r.report.as_ref();
        let pids = match report.and_then(|p| p.patch_ids_equal) {
            Some(true) => "yes",
            Some(false) => "no",
            None => "—",
        };
        let rde = match report.and_then(|p| p.range_diff_all_equal) {
            Some(true) => "yes",
            Some(false) => "no",
            None => "—",
        };
        let trans = match r.transition {
            Some(Transition::Forward) => "forward",
            Some(Transition::Rewrite) => "rewrite",
            None => "—",
        };
        let label = if r.verdict == Verdict::Unchanged {
            LABEL_CLEAN_HEAD
        } else {
            "—"
        };
        out.push_str(&format!(
            "| {} | {trans} | `{}` | `{}` | {pids} | {rde} | {} | {label} |\n",
            r.case.pr,
            short(&r.case.old),
            short(&r.case.new),
            r.verdict.word(),
        ));
    }
    out.push_str(&format!(
        "\n{} cases: {} unchanged, {} changed, {} cannot-tell. {} forward, {} rewrite.\n",
        summary.cases,
        summary.unchanged,
        summary.changed,
        summary.cannot_tell,
        summary.forward,
        summary.rewrite
    ));
    out
}

fn short(sha: &str) -> String {
    sha.chars().take(8).collect()
}

/// Writes `results.json` and `table.md` under `dir`, creating it.
pub fn write_outputs(dir: &Path, results: &[CaseResult], summary: &Summary) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create `{}`: {e}", dir.display()))?;
    let json = serde_json::to_string_pretty(results)
        .map_err(|e| format!("cannot encode the results: {e}"))?;
    std::fs::write(dir.join("results.json"), format!("{json}\n"))
        .map_err(|e| format!("cannot write `{}`: {e}", dir.display()))?;
    std::fs::write(dir.join("table.md"), table_markdown(results, summary))
        .map_err(|e| format!("cannot write `{}`: {e}", dir.display()))?;
    Ok(())
}
