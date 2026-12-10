//! The parts of the digest port one by one (CamCraftLabs#180): the findings
//! of the 34 real review texts of NeoTech/agent-swarm
//! schema/digest-review-cases.json (a copy in data/, with the state coor
//! reads from each), the linked issues, the CI state, the collaborators and
//! issues files, and the file names of a diff.

use review_tui::digest::eval::Ci;
use review_tui::digest::stored::{
    ci_state, diff_files, linked_issues, parse_collaborators, parse_issues,
};
use review_tui::digest::text::findings;
use serde_json::{Value, json};

#[test]
fn the_real_review_texts_read_as_coor_reads_them() {
    let cases: Value =
        serde_json::from_str(include_str!("../data/digest-review-cases.json")).expect("cases");
    let list = cases["cases"].as_array().expect("list");
    assert_eq!(list.len(), 34);
    for c in list {
        let text = c["text"].as_str().expect("text");
        let f = findings(text);
        let state = match () {
            _ if f.not_built => "not_built",
            _ if f.unreadable => "unreadable",
            _ if f.any() => "open",
            _ => "clean",
        };
        assert_eq!(state, c["state"], "{}", c["source"]);
        if state != "unreadable" {
            assert_eq!(u64::from(f.blockers), c["blockers"], "{}", c["source"]);
            assert_eq!(u64::from(f.should_fix), c["should_fix"], "{}", c["source"]);
        }
    }
}

#[test]
fn linked_issues_are_the_keyword_references_of_this_repository() {
    let body =
        "Fixes #12, refs: #13\nCloses NeoTech/Camcraft#14 and fix other/repo#15\nsee #16\nRefs #12";
    // `refs:` with the colon on the key word is read; a bare `#16`, another
    // repository and a repeat are not.
    assert_eq!(linked_issues(body, "NeoTech/Camcraft"), vec![12, 13, 14]);
    assert_eq!(linked_issues("Resolves #7.", "o/r"), vec![7]);
}

#[test]
fn ci_is_unknown_without_a_check_and_fails_on_any_failure() {
    assert_eq!(ci_state(&json!([])), Ci::Unknown);
    assert_eq!(ci_state(&Value::Null), Ci::Unknown);
    assert_eq!(
        ci_state(&json!([{"status": "COMPLETED", "conclusion": "SUCCESS"}])),
        Ci::Pass
    );
    assert_eq!(ci_state(&json!([{"status": "QUEUED"}])), Ci::Pending);
    assert_eq!(ci_state(&json!([{"state": "EXPECTED"}])), Ci::Pending);
    assert_eq!(
        ci_state(&json!([{"state": "PENDING"}, {"conclusion": "timed_out"}])),
        Ci::Fail
    );
}

#[test]
fn collaborators_are_the_accounts_with_push_access() {
    let pages = r#"[{"login":"a","permissions":{"push":true}},{"login":"b","permissions":{"push":false}},{"login":"c"}]
["d"]"#;
    assert_eq!(parse_collaborators(pages).unwrap(), vec!["a", "d"]);
    assert_eq!(parse_collaborators("").unwrap(), Vec::<String>::new());
    assert!(
        parse_collaborators("{}")
            .unwrap_err()
            .contains("not a JSON list")
    );
    assert!(
        parse_collaborators("[1]")
            .unwrap_err()
            .contains("not a login")
    );
    assert!(parse_collaborators("[").is_err());
}

#[test]
fn issues_are_read_from_a_stream_of_lists() {
    let text = "[{\"number\":5,\"labels\":[{\"name\":\"P2\"}]}]\n[{\"number\":6,\"labels\":[]}]";
    let m = parse_issues(text).unwrap();
    assert_eq!(m[&5], vec!["P2"]);
    assert!(m[&6].is_empty());
    assert!(parse_issues("{}").is_err());
}

#[test]
fn the_file_names_of_a_diff_are_its_b_paths() {
    let d = "diff --git a/x.rs b/x.rs\n+a\ndiff --git a/old.rs b/new/name.rs\n-b\ndiff --git a/x.rs b/x.rs\n";
    assert_eq!(diff_files(d), vec!["x.rs", "new/name.rs"]);
    assert!(diff_files("+only a line\n").is_empty());
}
