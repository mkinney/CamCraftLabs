//! Review summary and CI state of a PR head, read from the JSON that
//! `gh pr view <N> --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup`
//! prints (CamCraftLabs#31). A review "counts" for the head here when its
//! first line is the marker `<!-- pr-reviewer: <full head sha> -->` of that
//! exact head (CamCraft's review law, docs/process/review.md). Whether its
//! author is a collaborator is not checked: the card says so.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ci {
    pub passed: usize,
    pub failed: usize,
    pub pending: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub title: String,
    pub author: String,
    pub created_at: String,
    pub labels: Vec<String>,
    pub ci: Ci,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewEntry {
    pub author: String,
    pub at: String,
    pub marker_head: Option<String>,
    /// The marker names the head of this card.
    pub at_head: bool,
    pub state: String,
    pub verdict: Option<String>,
    /// The first lines of the text after the marker.
    pub excerpt: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reviews {
    /// Entries with a marker of this head.
    pub counted: usize,
    /// The authors of the counted entries are not checked against the
    /// collaborator list.
    pub collaborators_checked: bool,
    pub entries: Vec<ReviewEntry>,
}

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn login(v: &Value) -> String {
    v.get("author")
        .and_then(|a| a.get("login"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// The sha of a `<!-- pr-reviewer: <sha> -->` first line, if the text has one.
pub fn marker_head(body: &str) -> Option<String> {
    let first = body.lines().next()?.trim();
    let inner = first
        .strip_prefix("<!--")?
        .strip_suffix("-->")?
        .trim()
        .strip_prefix("pr-reviewer:")?
        .trim();
    inner.split_whitespace().next().map(str::to_string)
}

fn entry(v: &Value, at_key: &str, state: String, head: &str) -> Option<ReviewEntry> {
    let body = s(v, "body");
    let marker = marker_head(&body);
    if marker.is_none() && state.is_empty() {
        return None;
    }
    let text: Vec<&str> = body
        .lines()
        .skip(usize::from(marker.is_some()))
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let verdict = text
        .iter()
        .find(|l| l.to_ascii_lowercase().contains("verdict"))
        .map(|l| l.chars().take(200).collect());
    Some(ReviewEntry {
        author: login(v),
        at: s(v, at_key),
        at_head: marker.as_deref() == Some(head),
        marker_head: marker,
        state,
        verdict,
        excerpt: text
            .iter()
            .take(3)
            .map(|l| l.chars().take(200).collect())
            .collect(),
    })
}

/// Reads the `gh pr view --json` output for the card of `head`.
pub fn from_gh(json: &str, head: &str) -> Result<(Meta, Reviews), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("pr json: {e}"))?;
    // The PR must still be at the head the outputs were built from; otherwise
    // the CI and reviews belong to another head. A missing field is accepted.
    if let Some(pr_head) = v.get("headRefOid").and_then(Value::as_str)
        && !pr_head.is_empty()
        && pr_head != head
    {
        return Err(format!(
            "pr json is for head {pr_head}, but the card is for {head}: fetch it again"
        ));
    }
    let mut entries = Vec::new();
    for r in v
        .get("reviews")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        entries.extend(entry(r, "submittedAt", s(r, "state"), head));
    }
    for c in v
        .get("comments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        // A plain comment is a review only when it has the marker.
        entries
            .extend(entry(c, "createdAt", String::new(), head).filter(|e| e.marker_head.is_some()));
    }
    let mut ci = Ci::default();
    for c in v
        .get("statusCheckRollup")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let done = s(c, "conclusion");
        let state = s(c, "state");
        match (done.as_str(), state.as_str()) {
            ("SUCCESS" | "NEUTRAL" | "SKIPPED", _) | (_, "SUCCESS") => ci.passed += 1,
            ("", "") | ("", "PENDING" | "EXPECTED") => ci.pending += 1,
            _ => ci.failed += 1,
        }
    }
    let meta = Meta {
        title: s(&v, "title"),
        author: login(&v),
        created_at: s(&v, "createdAt"),
        labels: v
            .get("labels")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|l| s(l, "name"))
            .collect(),
        ci,
    };
    let counted = entries.iter().filter(|e| e.at_head).count();
    Ok((
        meta,
        Reviews {
            counted,
            collaborators_checked: false,
            entries,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn marker_is_read_from_the_first_line_only() {
        assert_eq!(
            marker_head(&format!("<!-- pr-reviewer: {HEAD} -->\nbody")).as_deref(),
            Some(HEAD)
        );
        assert_eq!(marker_head("text\n<!-- pr-reviewer: abc -->"), None);
        assert_eq!(marker_head("<!-- heavy-wave: abc -->"), None);
    }

    #[test]
    fn counts_reviews_of_this_head_and_reads_ci() {
        let json = format!(
            r#"{{"title":"fix post","author":{{"login":"dev"}},"createdAt":"2026-12-05T10:00:00Z",
            "labels":[{{"name":"safety"}}],
            "reviews":[{{"author":{{"login":"rev1"}},"state":"COMMENTED","submittedAt":"2026-12-06T08:00:00Z",
              "body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean\nNo findings."}},
              {{"author":{{"login":"rev2"}},"state":"COMMENTED","submittedAt":"2026-12-05T08:00:00Z",
              "body":"<!-- pr-reviewer: bbbb -->\nVerdict: clean"}}],
            "comments":[{{"author":{{"login":"rev3"}},"createdAt":"2026-12-06T09:00:00Z","body":"just a note"}}],
            "statusCheckRollup":[{{"conclusion":"SUCCESS"}},{{"conclusion":"FAILURE"}},{{"status":"IN_PROGRESS"}}]}}"#
        );
        let (meta, rev) = from_gh(&json, HEAD).unwrap();
        assert_eq!(
            (meta.title.as_str(), meta.author.as_str()),
            ("fix post", "dev")
        );
        assert_eq!(meta.labels, vec!["safety"]);
        assert_eq!((meta.ci.passed, meta.ci.failed, meta.ci.pending), (1, 1, 1));
        assert_eq!(rev.entries.len(), 2);
        assert_eq!(rev.counted, 1);
        assert!(rev.entries[0].at_head && !rev.entries[1].at_head);
        assert_eq!(rev.entries[0].verdict.as_deref(), Some("Verdict: clean"));
    }

    #[test]
    fn bad_json_is_an_error() {
        assert!(from_gh("{", HEAD).is_err());
    }

    #[test]
    fn a_pr_json_for_another_head_is_refused() {
        let json = r#"{"title":"t","headRefOid":"cccc"}"#;
        let e = from_gh(json, HEAD).unwrap_err();
        assert!(e.contains("cccc"), "{e}");
        let ok = format!(r#"{{"title":"t","headRefOid":"{HEAD}"}}"#);
        assert!(from_gh(&ok, HEAD).is_ok());
    }
}
