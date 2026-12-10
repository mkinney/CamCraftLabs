//! Reads a snapshot through the `gh` CLI, run as an external program (as in
//! pr-lint): the GitHub GraphQL API for pull requests and their timelines,
//! the REST API for workflow runs on the default branch. Every call is a
//! query or a GET; nothing is posted. The queries ask for no login, name or
//! text: only times, labels, review states and author associations (roles).
//! Original design; field names from GitHub's public API documentation.

use serde::Deserialize;

use crate::time::{format_date, parse_timestamp};
use crate::{Event, EventKind, PullRecord, SNAPSHOT_SCHEMA, Snapshot};

const ITEMS: &str = "itemTypes:[READY_FOR_REVIEW_EVENT,CONVERT_TO_DRAFT_EVENT,LABELED_EVENT,UNLABELED_EVENT,PULL_REQUEST_REVIEW]";
const ITEM_FIELDS: &str = "pageInfo{hasNextPage endCursor} nodes{__typename \
... on ReadyForReviewEvent{createdAt} ... on ConvertToDraftEvent{createdAt} \
... on LabeledEvent{createdAt label{name}} ... on UnlabeledEvent{createdAt label{name}} \
... on PullRequestReview{submittedAt state authorAssociation}}";

/// The GraphQL query of one page of pull requests, newest update first;
/// `open_only` limits it to open PRs.
pub fn pulls_query(open_only: bool) -> String {
    let states = if open_only { "states:OPEN," } else { "" };
    format!(
        "query($owner:String!,$name:String!,$cursor:String){{repository(owner:$owner,name:$name){{\
pullRequests(first:25,after:$cursor,{states}orderBy:{{field:UPDATED_AT,direction:DESC}}){{\
pageInfo{{hasNextPage endCursor}} nodes{{number createdAt updatedAt closedAt mergedAt isDraft state \
authorAssociation timelineItems(first:100,{ITEMS}){{{ITEM_FIELDS}}}}}}}}}}}"
    )
}

/// The GraphQL query of the next timeline page of one pull request.
pub fn timeline_query() -> String {
    format!(
        "query($owner:String!,$name:String!,$number:Int!,$cursor:String){{repository(owner:$owner,name:$name){{\
pullRequest(number:$number){{timelineItems(first:100,after:$cursor,{ITEMS}){{{ITEM_FIELDS}}}}}}}}}"
    )
}

/// Runs `gh` with the arguments and `input` on its standard input.
fn run_gh(args: &[&str], input: Option<&str>) -> Result<String, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("gh")
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("gh: {e} (is the gh CLI installed and logged in?)"))?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("gh: writing the query: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| format!("gh: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("gh {}: {err}", args.join(" ")));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("gh: output is not UTF-8: {e}"))
}

fn graphql(query: &str, variables: serde_json::Value) -> Result<String, String> {
    let body = serde_json::json!({ "query": query, "variables": variables }).to_string();
    run_gh(&["api", "graphql", "--input", "-"], Some(&body))
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: Option<T>,
    #[serde(default)]
    errors: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct RepoData<T> {
    repository: Option<T>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullsRepo {
    pull_requests: Connection<PullNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimelineRepo {
    pull_request: Option<TimelineHolder>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TimelineHolder {
    timeline_items: Connection<ItemNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection<T> {
    page_info: PageInfo,
    nodes: Vec<Option<T>>,
}

/// GitHub's page information of a connection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullNode {
    number: u64,
    created_at: String,
    updated_at: String,
    closed_at: Option<String>,
    merged_at: Option<String>,
    is_draft: bool,
    state: String,
    author_association: String,
    timeline_items: Connection<ItemNode>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItemNode {
    #[serde(rename = "__typename", default)]
    typename: String,
    created_at: Option<String>,
    submitted_at: Option<String>,
    label: Option<LabelNode>,
    state: Option<String>,
    author_association: Option<String>,
}

#[derive(Deserialize)]
struct LabelNode {
    name: String,
}

fn ts(field: &Option<String>, what: &str) -> Result<Option<i64>, String> {
    field
        .as_deref()
        .map(parse_timestamp)
        .transpose()
        .map_err(|e| format!("{what}: {e}"))
}

fn event(item: ItemNode) -> Result<Option<Event>, String> {
    let label = || {
        item.label
            .as_ref()
            .map(|l| l.name.clone())
            .unwrap_or_default()
    };
    let (at, kind) = match item.typename.as_str() {
        "ReadyForReviewEvent" => (ts(&item.created_at, "ready event")?, EventKind::Ready),
        "ConvertToDraftEvent" => (ts(&item.created_at, "draft event")?, EventKind::Draft),
        "LabeledEvent" => (
            ts(&item.created_at, "label event")?,
            EventKind::Labeled { label: label() },
        ),
        "UnlabeledEvent" => (
            ts(&item.created_at, "unlabel event")?,
            EventKind::Unlabeled { label: label() },
        ),
        "PullRequestReview" => {
            let state = item.state.clone().unwrap_or_default();
            if state == "PENDING" {
                return Ok(None);
            }
            let role = item.author_association.clone().unwrap_or_default();
            (
                ts(&item.submitted_at, "review")?,
                EventKind::Review { state, role },
            )
        }
        _ => return Ok(None),
    };
    Ok(at.map(|at| Event { at, kind }))
}

fn events(nodes: Vec<Option<ItemNode>>) -> Result<Vec<Event>, String> {
    let mut out = Vec::new();
    for item in nodes.into_iter().flatten() {
        out.extend(event(item)?);
    }
    Ok(out)
}

fn envelope<T: for<'de> Deserialize<'de>>(text: &str, what: &str) -> Result<T, String> {
    let env: Envelope<RepoData<T>> =
        serde_json::from_str(text).map_err(|e| format!("{what}: {e}"))?;
    if !env.errors.is_empty() {
        return Err(format!("{what}: GitHub answered {:?}", env.errors));
    }
    env.data
        .and_then(|d| d.repository)
        .ok_or_else(|| format!("{what}: no repository in the answer"))
}

/// One page of pull requests: the records, the page information, and the
/// numbers (with cursors) of PRs whose timeline has more pages. A PR last
/// updated before `since` ends the list (`stop` is true).
pub struct PullPage {
    pub pulls: Vec<PullRecord>,
    pub page: PageInfo,
    pub more_timeline: Vec<(u64, String)>,
    pub stop: bool,
}

/// Reads one page of the pull request query.
pub fn parse_pull_page(text: &str, since: Option<i64>) -> Result<PullPage, String> {
    let repo: PullsRepo = envelope(text, "pull requests")?;
    let mut page = PullPage {
        pulls: Vec::new(),
        page: repo.pull_requests.page_info,
        more_timeline: Vec::new(),
        stop: false,
    };
    for node in repo.pull_requests.nodes.into_iter().flatten() {
        let what = format!("PR {}", node.number);
        let updated = parse_timestamp(&node.updated_at).map_err(|e| format!("{what}: {e}"))?;
        if since.is_some_and(|s| updated < s) {
            page.stop = true;
            continue;
        }
        let tl = node.timeline_items;
        if tl.page_info.has_next_page
            && let Some(c) = tl.page_info.end_cursor
        {
            page.more_timeline.push((node.number, c));
        }
        let open = node.state == "OPEN";
        page.pulls.push(PullRecord {
            number: node.number,
            author_role: node.author_association,
            created_at: parse_timestamp(&node.created_at).map_err(|e| format!("{what}: {e}"))?,
            closed_at: if open {
                None
            } else {
                ts(&node.closed_at, &what)?
            },
            merged_at: ts(&node.merged_at, &what)?,
            is_draft: node.is_draft,
            events: events(tl.nodes)?,
        });
    }
    Ok(page)
}

/// Reads one page of the timeline query: the events and the page information.
pub fn parse_timeline_page(text: &str) -> Result<(Vec<Event>, PageInfo), String> {
    let repo: TimelineRepo = envelope(text, "timeline")?;
    let tl = repo
        .pull_request
        .ok_or("timeline: no pull request in the answer")?
        .timeline_items;
    Ok((events(tl.nodes)?, tl.page_info))
}

fn split_repo(repo: &str) -> Result<(&str, &str), String> {
    repo.split_once('/')
        .filter(|(o, n)| !o.is_empty() && !n.is_empty() && !n.contains('/'))
        .ok_or_else(|| format!("`{repo}` is not owner/name"))
}

fn read_pulls(repo: &str, open_only: bool, since: i64) -> Result<Vec<PullRecord>, String> {
    let (owner, name) = split_repo(repo)?;
    let query = pulls_query(open_only);
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let vars = serde_json::json!({ "owner": owner, "name": name, "cursor": cursor });
        let page = parse_pull_page(&graphql(&query, vars)?, (!open_only).then_some(since))?;
        for (number, c) in &page.more_timeline {
            let more = read_timeline(owner, name, *number, c.clone())?;
            if let Some(p) = page.pulls.iter().find(|p| p.number == *number) {
                let mut p = p.clone();
                p.events.extend(more);
                out.push(p);
            }
        }
        let rest = page
            .pulls
            .into_iter()
            .filter(|p| !page.more_timeline.iter().any(|(n, _)| *n == p.number));
        out.extend(rest);
        if page.stop || !page.page.has_next_page {
            return Ok(out);
        }
        cursor = page.page.end_cursor;
    }
}

fn read_timeline(
    owner: &str,
    name: &str,
    number: u64,
    mut cursor: String,
) -> Result<Vec<Event>, String> {
    let query = timeline_query();
    let mut out = Vec::new();
    loop {
        let vars =
            serde_json::json!({ "owner": owner, "name": name, "number": number, "cursor": cursor });
        let (events, page) = parse_timeline_page(&graphql(&query, vars)?)?;
        out.extend(events);
        match page.end_cursor {
            Some(c) if page.has_next_page => cursor = c,
            _ => return Ok(out),
        }
    }
}

#[path = "gh_runs.rs"]
mod runs;
pub use runs::{parse_runs_page, read_runs};

/// Reads a snapshot of `repo`: every PR updated at or after `since`, every
/// open PR, and the completed runs on the default branch from three days
/// before `since` (so a red spell that began just before is seen).
pub fn read_snapshot(repo: &str, since: i64, now: i64) -> Result<Snapshot, String> {
    let mut pulls = read_pulls(repo, false, since)?;
    for p in read_pulls(repo, true, since)? {
        if !pulls.iter().any(|q| q.number == p.number) {
            pulls.push(p);
        }
    }
    pulls.sort_by_key(|p| p.number);
    for p in &mut pulls {
        p.events.sort_by_key(|e| e.at);
    }
    let runs = read_runs(repo, since - 3 * 86_400, now)?;
    eprintln!(
        "flow-telemetry: read {} PRs and {} runs of {repo} since {}",
        pulls.len(),
        runs.len(),
        format_date(since)
    );
    Ok(Snapshot {
        schema: SNAPSHOT_SCHEMA,
        repo: repo.to_string(),
        fetched_at: now,
        since,
        pulls,
        runs,
    })
}

/// Runs a `gh api` GET of a REST path (used by the runs reader).
fn rest_get(path: &str) -> Result<String, String> {
    run_gh(&["api", path], None)
}

#[cfg(test)]
#[path = "gh_tests.rs"]
mod gh_tests;
