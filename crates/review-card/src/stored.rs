//! The PR data a card keeps for the review queue (CamCraftLabs#180): the
//! inputs that `coor digest` (NeoTech/agent-swarm#351) reads from GitHub,
//! stored beside `card.json` as the GitHub CLI printed them, so that
//! review-tui can judge the card by the digest rules without a network call.
//! Our own design; the file formats are the GitHub CLI's (`gh pr view --json`,
//! `gh pr diff`, `gh api --paginate`).

use serde_json::Value;

/// The file names, relative to the card directory. review-tui reads the same.
pub const PR_JSON: &str = "pr.json";
pub const PR_DIFF: &str = "pr.diff";
pub const COLLABORATORS: &str = "collaborators.json";
pub const ISSUES: &str = "issues.json";

/// The fields of `gh pr view --json` that the card and the digest read
/// (`crates/review-card/scripts/record-set.sh` asks for these).
pub const GH_FIELDS: &str = "number,title,author,createdAt,labels,headRefOid,isDraft,mergeable,body,files,statusCheckRollup,closingIssuesReferences,reviews,comments";

/// The digest inputs of one card, as text.
#[derive(Default)]
pub struct Stored<'a> {
    pub pr_json: Option<&'a str>,
    pub diff: Option<&'a str>,
    pub collaborators: Option<&'a str>,
    pub issues: Option<&'a str>,
}

/// The files to write beside the card. The collaborators and the issues
/// must be streams of JSON lists (`gh api --paginate` prints one list per
/// page; the recording appends one list per linked issue). Each other input
/// needs the PR JSON, since without it the others say nothing.
pub fn files(s: &Stored) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let Some(pr_json) = s.pr_json else {
        if s.diff.is_some() || s.collaborators.is_some() || s.issues.is_some() {
            return Err(
                "--pr-diff, --collaborators and --issues need --pr-json: they are read with it"
                    .to_string(),
            );
        }
        return Ok(out);
    };
    out.push((PR_JSON.to_string(), pr_json.to_string()));
    if let Some(d) = s.diff {
        out.push((PR_DIFF.to_string(), d.to_string()));
    }
    if let Some(c) = s.collaborators {
        lists(c, "--collaborators")?;
        out.push((COLLABORATORS.to_string(), c.to_string()));
    }
    if let Some(i) = s.issues {
        lists(i, "--issues")?;
        out.push((ISSUES.to_string(), i.to_string()));
    }
    Ok(out)
}

/// Checks that a text is a stream of JSON lists (an empty text is none).
fn lists(text: &str, what: &str) -> Result<(), String> {
    for page in serde_json::Deserializer::from_str(text).into_iter::<Value>() {
        let page = page.map_err(|e| format!("{what}: {e}"))?;
        if !page.is_array() {
            return Err(format!("{what}: not a JSON list"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recording_asks_gh_for_every_field() {
        let script = include_str!("../scripts/record-set.sh");
        assert!(script.contains(&format!("--json {GH_FIELDS} ")));
    }

    #[test]
    fn the_inputs_are_kept_as_given() {
        let f = files(&Stored {
            pr_json: Some("{\"number\":1}"),
            diff: Some("+x\n"),
            collaborators: Some("[\"a\"]\n[{\"login\":\"b\"}]"),
            issues: Some("[{\"number\":5,\"labels\":[]}]\n[]"),
        })
        .unwrap();
        let names: Vec<&str> = f.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, vec![PR_JSON, PR_DIFF, COLLABORATORS, ISSUES]);
        assert_eq!(f[1].1, "+x\n");
        assert!(files(&Stored::default()).unwrap().is_empty());
    }

    #[test]
    fn bad_or_lone_inputs_are_refused() {
        let lone = files(&Stored {
            diff: Some("+x"),
            ..Stored::default()
        });
        assert!(lone.unwrap_err().contains("need --pr-json"));
        for (c, i, want) in [
            (Some("{}"), None, "not a JSON list"),
            (Some("[1"), None, "--collaborators"),
            (None, Some("{}"), "not a JSON list"),
            (None, Some("nope"), "--issues"),
            (None, Some("[]\n{}"), "not a JSON list"),
        ] {
            let e = files(&Stored {
                pr_json: Some("{}"),
                diff: None,
                collaborators: c,
                issues: i,
            })
            .unwrap_err();
            assert!(e.contains(want), "{e}");
        }
    }
}
