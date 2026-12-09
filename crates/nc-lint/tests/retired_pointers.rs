//! Pins of the review of PR #152 (CamCraftLabs#125): the decision file keeps
//! #125 open for the owner's database-right question, and the pilot scripts
//! lint with the generated sets, not the retired empty pointers.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap()
}

/// BLOCKER 1: #125 must not be closed while its section-e owner question
/// has no other issue; the decision file says the PR does not close it.
#[test]
fn the_decision_file_keeps_125_open_for_the_owner_question() {
    let doc = read("docs/decisions/125-generated-sets-beyond-pilot.md");
    assert!(doc.contains("does not close it"), "{doc}");
    assert!(doc.contains("database-right question"), "{doc}");
    assert!(!doc.contains("Finish all remaining #125 items"), "{doc}");
}

/// A retired `rules/<control>.toml` pointer loads as a set with no rules, so
/// a pilot script that still named it would lint clean with no error.
#[test]
fn pilot_scripts_lint_with_the_generated_sets() {
    for rel in [
        "pilot/run-pilot.py",
        "pilot/seeded-faults.py",
        "pilot/controls/seeded-faults.py",
    ] {
        let text = read(rel);
        assert!(
            text.contains(r#"os.path.join(ROOT, "rules", "generated", "#),
            "{rel}: does not lint with rules/generated"
        );
        assert!(
            !text.contains(r#"os.path.join(ROOT, "rules", rules"#),
            "{rel}: still lints with a retired rules/<control>.toml pointer"
        );
    }
}
