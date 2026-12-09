//! Tests of the gh reader: URL parsing, the files-list mapping and the
//! not-found classification. No network: only the pure parts are tested.

use super::*;

#[test]
fn parse_repo_reads_the_github_forms() {
    assert_eq!(
        parse_repo("https://github.com/mkinney/CamCraftLabs.git").as_deref(),
        Some("mkinney/CamCraftLabs")
    );
    assert_eq!(
        parse_repo("https://github.com/mkinney/CamCraftLabs").as_deref(),
        Some("mkinney/CamCraftLabs")
    );
    assert_eq!(
        parse_repo("git@github.com:mkinney/CamCraftLabs.git").as_deref(),
        Some("mkinney/CamCraftLabs")
    );
    assert_eq!(
        parse_repo("ssh://git@github.com/mkinney/CamCraftLabs.git").as_deref(),
        Some("mkinney/CamCraftLabs")
    );
    assert_eq!(parse_repo("https://gitlab.com/x/y"), None);
    assert_eq!(parse_repo("https://github.com/onlyone"), None);
    assert_eq!(parse_repo("https://github.com/a/b/c"), None);
    assert_eq!(parse_repo(""), None);
}

#[test]
fn not_found_is_told_apart_from_other_errors() {
    assert!(is_not_found(
        "gh api repos/x/y/contents/z: gh: Not Found (HTTP 404)"
    ));
    assert!(!is_not_found(
        "gh api repos/x/y: gh: Bad credentials (HTTP 401)"
    ));
}

#[test]
fn encode_path_percent_encodes_outside_the_unreserved_set() {
    assert_eq!(encode_path("src/lib.rs"), "src/lib.rs");
    assert_eq!(encode_path("a b/c#d.rs"), "a%20b/c%23d.rs");
    assert_eq!(encode_path("x[y].rs"), "x%5By%5D.rs");
}

#[test]
fn files_list_statuses_map_to_the_check_statuses() {
    let added = gh_file(FileJson {
        filename: "x.rs".to_string(),
        status: "added".to_string(),
        previous_filename: None,
    });
    assert_eq!(added.map(|g| g.status), Some(Status::Added));
    let removed = gh_file(FileJson {
        filename: "x.rs".to_string(),
        status: "removed".to_string(),
        previous_filename: None,
    });
    assert_eq!(removed.map(|g| g.status), Some(Status::Deleted));
    let renamed = gh_file(FileJson {
        filename: "y.rs".to_string(),
        status: "renamed".to_string(),
        previous_filename: Some("x.rs".to_string()),
    });
    assert_eq!(renamed.map(|g| g.old_path), Some(Some("x.rs".to_string())));
    let weird = gh_file(FileJson {
        filename: "x.rs".to_string(),
        status: "something-new".to_string(),
        previous_filename: None,
    });
    assert_eq!(weird, None);
}
