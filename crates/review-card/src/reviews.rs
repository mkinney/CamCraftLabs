//! Review summary and CI state of a PR head, read from the JSON that
//! `gh pr view <N> --json title,author,createdAt,labels,headRefOid,reviews,comments,statusCheckRollup`
//! prints (CamCraftLabs#31). A review "counts" for the head here when its
//! first line is the marker `<!-- pr-reviewer: <full head sha> -->` of that
//! exact head (CamCraft's review law, docs/process/review.md). Given a
//! collaborator list (CamCraftLabs#179), it counts only when its author is in
//! the list too; without one, the card says the authors were not checked.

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
    /// The author is in the collaborator list; none when no list was given
    /// (CamCraftLabs#179). Absent in cards written before the check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collaborator: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reviews {
    /// Entries with a marker of this head, by a collaborator when the
    /// collaborator list was given.
    pub counted: usize,
    /// The authors were checked against a collaborator list; false: every
    /// marker of this head counts, whoever wrote it.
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
        collaborator: None,
    })
}

/// Reads the `gh pr view --json` output for the card of `head`. With
/// `collaborators` (a list from [`crate::collaborators::parse`]), a review
/// counts only when its author is in it.
pub fn from_gh(
    json: &str,
    head: &str,
    collaborators: Option<&[String]>,
) -> Result<(Meta, Reviews), String> {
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
    if let Some(list) = collaborators {
        for e in &mut entries {
            e.collaborator = Some(crate::collaborators::contains(list, &e.author));
        }
    }
    let counted = entries
        .iter()
        .filter(|e| e.at_head && e.collaborator != Some(false))
        .count();
    Ok((
        meta,
        Reviews {
            counted,
            collaborators_checked: collaborators.is_some(),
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
        let (meta, rev) = from_gh(&json, HEAD, None).unwrap();
        assert_eq!(
            (meta.title.as_str(), meta.author.as_str()),
            ("fix post", "dev")
        );
        assert_eq!(meta.labels, vec!["safety"]);
        assert_eq!((meta.ci.passed, meta.ci.failed, meta.ci.pending), (1, 1, 1));
        assert_eq!(rev.entries.len(), 2);
        assert_eq!(rev.counted, 1);
        assert!(rev.entries[0].at_head && !rev.entries[1].at_head);
        assert!(!rev.collaborators_checked);
        assert!(rev.entries.iter().all(|e| e.collaborator.is_none()));
        assert_eq!(rev.entries[0].verdict.as_deref(), Some("Verdict: clean"));
    }

    /// Two reviews of this head, one by a collaborator and one by someone
    /// who is not (CamCraftLabs#179).
    fn two_reviews_at_head() -> String {
        format!(
            r#"{{"title":"t","author":{{"login":"dev"}},
            "reviews":[{{"author":{{"login":"Collab"}},"state":"COMMENTED","submittedAt":"2026-12-06T08:00:00Z",
              "body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean"}}],
            "comments":[{{"author":{{"login":"outsider"}},"createdAt":"2026-12-06T09:00:00Z",
              "body":"<!-- pr-reviewer: {HEAD} -->\nVerdict: clean"}}]}}"#
        )
    }

    #[test]
    fn a_non_collaborator_review_does_not_count_and_a_collaborator_review_does() {
        let json = two_reviews_at_head();
        let list = crate::collaborators::parse(r#"[{"login":"collab"},{"login":"dev"}]"#).unwrap();
        let (_, rev) = from_gh(&json, HEAD, Some(&list)).unwrap();
        assert!(rev.collaborators_checked);
        assert_eq!(rev.counted, 1);
        assert_eq!(rev.entries.len(), 2);
        let by = |a: &str| rev.entries.iter().find(|e| e.author == a).unwrap();
        assert!(by("Collab").at_head && by("outsider").at_head);
        assert_eq!(by("Collab").collaborator, Some(true));
        assert_eq!(by("outsider").collaborator, Some(false));
        // Without the list both count, and the card says it did not check.
        let (_, rev) = from_gh(&json, HEAD, None).unwrap();
        assert!(!rev.collaborators_checked);
        assert_eq!(rev.counted, 2);
        // A list with neither reviewer counts nothing.
        let list = crate::collaborators::parse(r#"["dev"]"#).unwrap();
        let (_, rev) = from_gh(&json, HEAD, Some(&list)).unwrap();
        assert!(rev.collaborators_checked);
        assert_eq!(rev.counted, 0);
    }

    #[test]
    fn a_collaborator_review_of_another_head_does_not_count() {
        let json = r#"{"title":"t","reviews":[{"author":{"login":"collab"},"state":"APPROVED",
            "submittedAt":"2026-12-06T08:00:00Z","body":"<!-- pr-reviewer: bbbb -->\nok"}]}"#;
        let list = crate::collaborators::parse(r#"["collab"]"#).unwrap();
        let (_, rev) = from_gh(json, HEAD, Some(&list)).unwrap();
        assert_eq!(rev.counted, 0);
        assert_eq!(rev.entries[0].collaborator, Some(true));
    }

    #[test]
    fn bad_json_is_an_error() {
        assert!(from_gh("{", HEAD, None).is_err());
    }

    #[test]
    fn a_pr_json_for_another_head_is_refused() {
        let json = r#"{"title":"t","headRefOid":"cccc"}"#;
        let e = from_gh(json, HEAD, None).unwrap_err();
        assert!(e.contains("cccc"), "{e}");
        let ok = format!(r#"{{"title":"t","headRefOid":"{HEAD}"}}"#);
        assert!(from_gh(&ok, HEAD, None).is_ok());
    }
}
