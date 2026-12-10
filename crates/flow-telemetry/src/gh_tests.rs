//! Tests of the GitHub readers: the queries ask for no person, the answers
//! map to records, and nothing but roles reaches a snapshot. No network.

use super::*;

const PAGE: &str = r#"{"data":{"repository":{"pullRequests":{
  "pageInfo":{"hasNextPage":true,"endCursor":"c2"},
  "nodes":[
    {"number":7,"createdAt":"2026-12-02T00:00:00Z","updatedAt":"2026-12-05T00:00:00Z",
     "closedAt":"2026-12-04T00:00:00Z","mergedAt":"2026-12-04T00:00:00Z","isDraft":false,
     "state":"MERGED","authorAssociation":"CONTRIBUTOR",
     "author":{"login":"somebody-secret"},
     "timelineItems":{"pageInfo":{"hasNextPage":true,"endCursor":"t1"},"nodes":[
       {"__typename":"ReadyForReviewEvent","createdAt":"2026-12-02T01:00:00Z"},
       {"__typename":"LabeledEvent","createdAt":"2026-12-03T00:00:00Z","label":{"name":"merge-ready"},
        "actor":{"login":"somebody-secret"}},
       {"__typename":"PullRequestReview","submittedAt":"2026-12-02T02:00:00Z","state":"APPROVED",
        "authorAssociation":"OWNER","body":"looks fine, somebody-secret"},
       {"__typename":"PullRequestReview","submittedAt":null,"state":"PENDING","authorAssociation":"OWNER"},
       {}
     ]}},
    {"number":8,"createdAt":"2026-12-03T00:00:00Z","updatedAt":"2026-12-03T00:00:00Z",
     "closedAt":"2026-12-03T05:00:00Z","mergedAt":null,"isDraft":true,"state":"OPEN",
     "authorAssociation":"MEMBER",
     "timelineItems":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}
  ]}}}}"#;

#[test]
fn queries_ask_for_no_login_name_or_text() {
    for q in [pulls_query(false), pulls_query(true), timeline_query()] {
        for word in ["login", "author{", "actor", "body", "title", "email"] {
            assert!(!q.contains(word), "{word} in {q}");
        }
        // The only `name` asked for is a label's (the others are the
        // repository variable and the GraphQL type name).
        let rest = q
            .replace("label{name}", "")
            .replace("$name", "")
            .replace("name:", "")
            .replace("__typename", "");
        assert!(!rest.contains("name"), "{rest}");
    }
    assert!(pulls_query(true).contains("states:OPEN,"));
    assert!(!pulls_query(false).contains("states:"));
}

#[test]
fn a_page_maps_to_records_and_drops_pending_reviews() {
    let page = parse_pull_page(PAGE, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(page.page.end_cursor.as_deref(), Some("c2"));
    assert!(!page.stop);
    assert_eq!(page.more_timeline, vec![(7, "t1".to_string())]);
    assert_eq!(page.pulls.len(), 2);
    let p = &page.pulls[0];
    assert_eq!(p.author_role, "CONTRIBUTOR");
    assert_eq!(
        p.merged_at,
        Some(parse_timestamp("2026-12-04T00:00:00Z").unwrap_or(0))
    );
    assert_eq!(p.events.len(), 3);
    assert_eq!(p.events[0].kind, EventKind::Ready);
    assert_eq!(
        p.events[2].kind,
        EventKind::Review {
            state: "APPROVED".into(),
            role: "OWNER".into()
        }
    );
    // An open PR has no close time, even when GitHub reports an old one.
    assert_eq!(page.pulls[1].closed_at, None);
    assert!(page.pulls[1].is_draft);
}

#[test]
fn no_login_reaches_the_snapshot() {
    let page = parse_pull_page(PAGE, None).unwrap_or_else(|e| panic!("{e}"));
    let snap = Snapshot {
        schema: SNAPSHOT_SCHEMA,
        repo: "o/r".into(),
        fetched_at: 0,
        since: 0,
        pulls: page.pulls,
        runs: vec![],
    };
    let text = serde_json::to_string(&snap).unwrap_or_default();
    assert!(text.contains("CONTRIBUTOR"));
    assert!(!text.contains("somebody-secret"), "{text}");
    let back: Snapshot = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back, snap);
}

#[test]
fn a_pr_updated_before_since_ends_the_list() {
    let since = parse_timestamp("2026-12-04T00:00:00Z").ok();
    let page = parse_pull_page(PAGE, since).unwrap_or_else(|e| panic!("{e}"));
    assert!(page.stop);
    assert_eq!(page.pulls.len(), 1);
    assert_eq!(page.pulls[0].number, 7);
}

#[test]
fn graphql_errors_and_bad_times_are_errors() {
    let e = parse_pull_page(
        r#"{"data":null,"errors":[{"message":"rate limited"}]}"#,
        None,
    );
    assert!(e.is_err_and(|e| e.contains("rate limited")));
    let bad = PAGE.replace("2026-12-02T00:00:00Z", "yesterday");
    assert!(parse_pull_page(&bad, None).is_err_and(|e| e.contains("PR 7")));
}

#[test]
fn a_timeline_page_maps_to_events() {
    let text = r#"{"data":{"repository":{"pullRequest":{"timelineItems":{
      "pageInfo":{"hasNextPage":false,"endCursor":"t9"},
      "nodes":[{"__typename":"UnlabeledEvent","createdAt":"2026-12-03T00:00:00Z","label":{"name":"merge-ready"}},
               {"__typename":"ConvertToDraftEvent","createdAt":"2026-12-03T01:00:00Z"}]}}}}}"#;
    let (events, page) = parse_timeline_page(text).unwrap_or_else(|e| panic!("{e}"));
    assert!(!page.has_next_page);
    assert_eq!(
        events[0].kind,
        EventKind::Unlabeled {
            label: "merge-ready".into()
        }
    );
    assert_eq!(events[1].kind, EventKind::Draft);
}

#[test]
fn runs_keep_completed_runs_of_the_repository_itself() {
    let text = r#"{"total_count":4,"workflow_runs":[
      {"workflow_id":1,"path":".github/workflows/gate.yml","status":"completed","conclusion":"failure","created_at":"2026-12-03T00:00:00Z","updated_at":"2026-12-03T00:10:00Z",
       "head_repository":{"full_name":"O/R"},"actor":{"login":"somebody-secret"}},
      {"workflow_id":1,"status":"in_progress","conclusion":null,"created_at":"2026-12-03T00:00:00Z","updated_at":"2026-12-03T00:20:00Z",
       "head_repository":{"full_name":"o/r"}},
      {"workflow_id":1,"status":"completed","conclusion":"success","created_at":"2026-12-03T00:00:00Z","updated_at":"2026-12-03T00:30:00Z",
       "head_repository":{"full_name":"fork/r"}},
      {"workflow_id":2,"status":"completed","conclusion":"success","created_at":"2026-12-03T00:00:00Z","updated_at":"2026-12-03T00:40:00Z",
       "head_repository":null}
    ]}"#;
    let (runs, total, seen) = parse_runs_page(text, "o/r").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((total, seen), (4, 4));
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].conclusion, "failure");
    assert_eq!(runs[0].workflow_id, 1);
    assert_eq!(runs[0].workflow, ".github/workflows/gate.yml");
    assert_eq!(
        runs[0].created_at,
        parse_timestamp("2026-12-03T00:00:00Z").unwrap_or(0)
    );
}

#[test]
fn repo_names_are_owner_slash_name() {
    assert_eq!(split_repo("o/r"), Ok(("o", "r")));
    assert!(split_repo("o").is_err());
    assert!(split_repo("o/r/x").is_err());
    assert!(split_repo("/r").is_err());
}
