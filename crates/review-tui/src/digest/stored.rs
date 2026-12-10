//! The digest inputs that `review-card build` stores beside a card, read the
//! way `coor digest` reads them from GitHub: a port of the parsing in
//! `cli/src/digest_github.rs` (NeoTech/agent-swarm#351, commit 3081f9d0,
//! Apache-2.0): `linked_issues`, `ci_state`, the PR fields and the
//! collect step (draft, diff word test, unread issue as P1, merge word).
//! Changed from upstream: the inputs are files, not `gh` calls; the notes
//! come from the `reviews` and `comments` of the stored `gh pr view` JSON; the
//! names of a PR with 100 files come from the stored diff (coor: `gh pr diff
//! --name-only`); a missing PR JSON or collaborators file, or a PR JSON for
//! another PR or head, leaves the card unread (it stays in the queue).

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use super::eval::{
    Ci, DiffCheck, Entry, Note, Pr, Word, best_priority, evaluate, reasons, safety_path_hit,
};
use super::rules::DigestRules;
use super::text::diff_hits;
use crate::post::parse_iso;

/// The files that `review-card build` keeps beside the card: `gh pr view
/// --json` of the head, `gh pr diff`, `gh api repos/<repo>/collaborators
/// --paginate` and the labels of the linked issues (`{number, labels}`).
pub use review_card::stored::{COLLABORATORS, ISSUES, PR_DIFF, PR_JSON};
/// gh gives at most this many files of a PR; coor then reads the name list.
const FILES_LIMIT: usize = 100;
/// The PR fields that the digest needs; a stored JSON without one is unread.
const NEEDED: [&str; 8] = [
    "number",
    "headRefOid",
    "isDraft",
    "mergeable",
    "body",
    "files",
    "labels",
    "statusCheckRollup",
];

/// Where a card stands in the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Queue {
    /// The PR waits for the maintainer's word. `notes` are the digest notes
    /// (an unread issue that counts as P1).
    Waits {
        entry: Box<Entry>,
        notes: Vec<String>,
    },
    /// The PR does not wait for the maintainer's word: it leaves the queue.
    Leaves(String),
    /// The digest inputs are missing or bad: the card stays, without a mark.
    Unread(String),
}

/// The issue numbers that a PR body names with Fixes, Closes, Resolves or
/// Refs, as `#N` or `<repo>#N` of this repository.
pub fn linked_issues(body: &str, repo: &str) -> Vec<u64> {
    const KEYS: [&str; 9] = [
        "fixes", "fixed", "fix", "closes", "closed", "close", "resolves", "resolved", "refs",
    ];
    let mut found = Vec::new();
    let words: Vec<&str> = body.split_whitespace().collect();
    for pair in words.windows(2) {
        let key = pair[0].trim_end_matches(':').to_ascii_lowercase();
        if !KEYS.contains(&key.as_str()) {
            continue;
        }
        let rest = match pair[1].split_once('#') {
            Some(("", rest)) => rest,
            Some((name, rest)) if name.eq_ignore_ascii_case(repo) => rest,
            _ => continue,
        };
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(number) = digits.parse::<u64>()
            && !found.contains(&number)
        {
            found.push(number);
        }
    }
    found
}

/// The CI state of the status check rollup.
pub fn ci_state(rollup: &Value) -> Ci {
    let Some(items) = rollup.as_array().filter(|items| !items.is_empty()) else {
        return Ci::Unknown;
    };
    let failed = [
        "FAILURE",
        "CANCELLED",
        "TIMED_OUT",
        "ACTION_REQUIRED",
        "STARTUP_FAILURE",
        "ERROR",
    ];
    let mut pending = false;
    for item in items {
        let text = |key: &str| item[key].as_str().unwrap_or("").to_ascii_uppercase();
        let (conclusion, status, state) = (text("conclusion"), text("status"), text("state"));
        if failed.contains(&conclusion.as_str()) || failed.contains(&state.as_str()) {
            return Ci::Fail;
        }
        let open_run = !status.is_empty() && status != "COMPLETED";
        if open_run || state == "PENDING" || state == "EXPECTED" {
            pending = true;
        }
    }
    if pending { Ci::Pending } else { Ci::Pass }
}

fn names(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item[key].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or("").to_string()
}

/// The PR of a stored `gh pr view --json` object.
pub fn parse_pr(item: &Value, repo: &str) -> Result<Pr, String> {
    let lacking: Vec<&str> = NEEDED
        .iter()
        .copied()
        .filter(|k| item.get(k).is_none())
        .collect();
    if !lacking.is_empty() {
        return Err(format!("{PR_JSON} lacks {}", lacking.join(", ")));
    }
    let number = item["number"]
        .as_u64()
        .ok_or(format!("{PR_JSON}: number is not a number"))?;
    let body = text(item, "body");
    let mut linked = linked_issues(&body, repo);
    for issue in item["closingIssuesReferences"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let owner = issue["repository"]["owner"]["login"].as_str();
        let name = issue["repository"]["name"].as_str();
        if let (Some(owner), Some(name)) = (owner, name)
            && !format!("{owner}/{name}").eq_ignore_ascii_case(repo)
        {
            continue;
        }
        if let Some(n) = issue["number"].as_u64()
            && !linked.contains(&n)
        {
            linked.push(n);
        }
    }
    Ok(Pr {
        number,
        title: text(item, "title"),
        author: item["author"]["login"].as_str().unwrap_or("").to_string(),
        draft: item["isDraft"].as_bool().unwrap_or(false),
        head: text(item, "headRefOid"),
        mergeable: item["mergeable"].as_str().unwrap_or("UNKNOWN").to_string(),
        labels: names(&item["labels"], "name"),
        created_at: parse_iso(&text(item, "createdAt")).unwrap_or(u64::MAX),
        body,
        files: names(&item["files"], "path"),
        ci: ci_state(&item["statusCheckRollup"]),
        linked,
    })
}

/// The notes of a stored `gh pr view --json` object: the comments, then the
/// reviews, in time order (a stable sort, as coor reads them).
pub fn parse_notes(item: &Value) -> Vec<Note> {
    let mut notes = Vec::new();
    for (key, at_key, with_state) in [
        ("comments", "createdAt", false),
        ("reviews", "submittedAt", true),
    ] {
        for n in item[key].as_array().into_iter().flatten() {
            notes.push(Note {
                author: n["author"]["login"].as_str().unwrap_or("").to_string(),
                body: text(n, "body"),
                url: text(n, "url"),
                state: if with_state {
                    text(n, "state")
                } else {
                    String::new()
                },
                at: parse_iso(&text(n, at_key)).unwrap_or(0),
            });
        }
    }
    notes.sort_by_key(|note| note.at);
    notes
}

/// The collaborators with push access. The file is a stream of JSON lists
/// (`gh api --paginate` prints one list per page). A login string counts; a
/// user object counts only with `permissions.push` true, as coor selects.
pub fn parse_collaborators(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for page in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
        let page = page.map_err(|e| format!("{COLLABORATORS}: {e}"))?;
        let items = page
            .as_array()
            .ok_or(format!("{COLLABORATORS}: not a JSON list"))?;
        for item in items {
            match item {
                Value::String(login) => out.push(login.clone()),
                Value::Object(_) if item["permissions"]["push"] == Value::Bool(true) => {
                    if let Some(login) = item["login"].as_str() {
                        out.push(login.to_string());
                    }
                }
                Value::Object(_) => {}
                _ => return Err(format!("{COLLABORATORS}: an entry is not a login")),
            }
        }
    }
    Ok(out)
}

/// The labels of each issue of a stream of JSON lists of `{number, labels}`
/// (the recording appends one list per linked issue).
pub fn parse_issues(text: &str) -> Result<HashMap<u64, Vec<String>>, String> {
    let mut out = HashMap::new();
    for page in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
        let page = page.map_err(|e| format!("{ISSUES}: {e}"))?;
        let items = page
            .as_array()
            .ok_or(format!("{ISSUES}: not a JSON list"))?;
        for i in items {
            if let Some(n) = i["number"].as_u64() {
                out.insert(n, names(&i["labels"], "name"));
            }
        }
    }
    Ok(out)
}

/// The file names of a `git diff`: the `b/` path of each `diff --git` line,
/// once each, in order (what `gh pr diff --name-only` lists).
pub fn diff_files(diff: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git a/")
            && let Some((_, name)) = rest.rsplit_once(" b/")
            && !out.iter().any(|n| n == name)
        {
            out.push(name.to_string());
        }
    }
    out
}

/// The raw inputs of one PR.
pub struct Inputs<'a> {
    pub pr_json: &'a str,
    pub diff: Option<&'a str>,
    pub collaborators: &'a str,
    pub issues: Option<&'a str>,
}

/// The queue state of one PR by the digest rules (coor's collect step).
pub fn judge(inp: &Inputs, rules: &DigestRules, repo: &str) -> Result<Queue, String> {
    let item: Value = serde_json::from_str(inp.pr_json).map_err(|e| format!("{PR_JSON}: {e}"))?;
    let mut pr = parse_pr(&item, repo)?;
    // gh lists at most 100 files; coor then reads `gh pr diff --name-only`.
    // The card has the diff itself: the names are its `diff --git` lines.
    // Without the diff the names are unread: in doubt, a safety PR.
    let mut names_unread = false;
    if pr.files.len() >= FILES_LIMIT {
        match inp.diff {
            Some(d) => pr.files = diff_files(d),
            None => names_unread = true,
        }
    }
    let notes = parse_notes(&item);
    let collaborators = parse_collaborators(inp.collaborators)?;
    let mut issue_labels = inp
        .issues
        .map(parse_issues)
        .transpose()?
        .unwrap_or_default();
    let mut digest_notes = Vec::new();
    let p1 = rules.p1.clone().unwrap_or_default();
    for n in &pr.linked {
        if !issue_labels.contains_key(n) {
            digest_notes.push(format!("issue #{n} could not be read; it counts as {p1}"));
            issue_labels.insert(*n, vec![p1.clone()]);
        }
    }
    if pr.draft {
        return Ok(Queue::Leaves("a draft: the digest lists no draft".into()));
    }
    let diff = if names_unread {
        DiffCheck::Failed
    } else if rules.safety_words.is_empty() || safety_path_hit(&pr, rules) {
        DiffCheck::Skipped
    } else {
        match inp.diff {
            Some(d) if diff_hits(d, &rules.safety_words) => DiffCheck::Hit,
            Some(_) => DiffCheck::Clean,
            None => DiffCheck::Failed,
        }
    };
    let why = reasons(&pr, rules, &issue_labels, &collaborators, diff);
    if why.is_empty() {
        return Ok(Queue::Leaves(
            "no wait reason: it does not wait for the maintainer".into(),
        ));
    }
    let mut labels = pr.labels.clone();
    if best_priority(&labels, rules).is_none() {
        for n in &pr.linked {
            labels.extend(issue_labels.get(n).cloned().unwrap_or_default());
        }
    }
    let priority = best_priority(&labels, rules);
    let entry = evaluate(pr, why, &notes, rules, &collaborators, priority);
    if entry.word == Word::Merge {
        return Ok(Queue::Leaves(
            "the maintainer's merge decision for this head".into(),
        ));
    }
    Ok(Queue::Waits {
        entry: Box::new(entry),
        notes: digest_notes,
    })
}

fn read_opt(dir: &Path, name: &str) -> Result<Option<String>, String> {
    match std::fs::read_to_string(dir.join(name)) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{name}: {e}")),
    }
}

/// The queue state of a card directory. A card without the stored inputs,
/// or with inputs for another PR or head, is unread: it stays in the queue.
pub fn judge_card(dir: &Path, pr: u64, head: &str, rules: &DigestRules, repo: &str) -> Queue {
    let run = || -> Result<Queue, String> {
        let Some(pr_json) = read_opt(dir, PR_JSON)? else {
            return Err(format!("no {PR_JSON} beside the card"));
        };
        let Some(collaborators) = read_opt(dir, COLLABORATORS)? else {
            return Err(format!("no {COLLABORATORS} beside the card"));
        };
        let item: Value = serde_json::from_str(&pr_json).map_err(|e| format!("{PR_JSON}: {e}"))?;
        let (n, h) = (item["number"].as_u64(), item["headRefOid"].as_str());
        if n != Some(pr) || h.is_none_or(|h| !h.eq_ignore_ascii_case(head)) {
            return Err(format!("{PR_JSON} is not for PR #{pr} at head {head}"));
        }
        let diff = read_opt(dir, PR_DIFF)?;
        let issues = read_opt(dir, ISSUES)?;
        let inp = Inputs {
            pr_json: &pr_json,
            diff: diff.as_deref(),
            collaborators: &collaborators,
            issues: issues.as_deref(),
        };
        judge(&inp, rules, repo)
    };
    run().unwrap_or_else(Queue::Unread)
}
