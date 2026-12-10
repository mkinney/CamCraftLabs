//! Workflow runs on the default branch, from the GitHub REST API
//! (`GET /repos/{owner}/{repo}/actions/runs`), one UTC day per query because
//! GitHub returns at most 1,000 runs for a filtered query. Only runs of the
//! repository itself count (a fork's branch named like the default branch
//! does not). Only the workflow id and file, the conclusion, and the creation
//! and end times are kept.
//! Original design; field names from GitHub's public REST documentation.

use serde::Deserialize;

use super::rest_get;
use crate::RunRecord;
use crate::time::{format_date, parse_timestamp};

/// GitHub's cap on the runs of one filtered query.
const CAP: u64 = 1000;

#[derive(Deserialize)]
struct RunsPage {
    total_count: u64,
    workflow_runs: Vec<RunJson>,
}

#[derive(Deserialize)]
struct RunJson {
    workflow_id: u64,
    #[serde(default)]
    path: String,
    status: Option<String>,
    conclusion: Option<String>,
    created_at: String,
    updated_at: String,
    head_repository: Option<HeadRepo>,
}

#[derive(Deserialize)]
struct HeadRepo {
    full_name: String,
}

#[derive(Deserialize)]
struct RepoJson {
    default_branch: String,
}

/// Reads one page of runs: the completed runs of `repo` itself, and the total
/// count GitHub reports for the query.
pub fn parse_runs_page(text: &str, repo: &str) -> Result<(Vec<RunRecord>, u64, usize), String> {
    let page: RunsPage = serde_json::from_str(text).map_err(|e| format!("workflow runs: {e}"))?;
    let seen = page.workflow_runs.len();
    let mut out = Vec::new();
    for r in page.workflow_runs {
        let own = r
            .head_repository
            .as_ref()
            .is_some_and(|h| h.full_name.eq_ignore_ascii_case(repo));
        if !own || r.status.as_deref() != Some("completed") {
            continue;
        }
        let Some(conclusion) = r.conclusion else {
            continue;
        };
        out.push(RunRecord {
            workflow_id: r.workflow_id,
            workflow: r.path,
            created_at: parse_timestamp(&r.created_at).map_err(|e| format!("workflow run: {e}"))?,
            conclusion,
            completed_at: parse_timestamp(&r.updated_at)
                .map_err(|e| format!("workflow run: {e}"))?,
        });
    }
    Ok((out, page.total_count, seen))
}

/// Percent-encodes a branch name for a query string.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Reads the completed runs on the default branch created from `from` to
/// `to`, one day at a time. A day with more runs than GitHub returns is an
/// error, not a silent cut.
pub fn read_runs(repo: &str, from: i64, to: i64) -> Result<Vec<RunRecord>, String> {
    let meta: RepoJson = serde_json::from_str(&rest_get(&format!("repos/{repo}"))?)
        .map_err(|e| format!("repository {repo}: {e}"))?;
    let branch = encode(&meta.default_branch);
    let mut out = Vec::new();
    let mut day = from.div_euclid(86_400) * 86_400;
    while day <= to {
        let date = format_date(day);
        let mut page = 1;
        loop {
            let path = format!(
                "repos/{repo}/actions/runs?branch={branch}&created={date}&per_page=100&page={page}"
            );
            let (runs, total, seen) = parse_runs_page(&rest_get(&path)?, repo)?;
            if total > CAP {
                return Err(format!(
                    "{date}: {total} runs on {} but GitHub returns at most {CAP} per query",
                    meta.default_branch
                ));
            }
            out.extend(runs);
            if seen < 100 {
                break;
            }
            page += 1;
        }
        day += 86_400;
    }
    Ok(out)
}
