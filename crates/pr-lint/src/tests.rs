//! Tests of the checks (CamCraftLabs#114): a seeded case per rule, every
//! finding validated against the shared form (CamCraftLabs#34) and checked in
//! the renderers. Original design.

use findings::{Report, render_markdown, render_text};

use super::*;
use crate::diff::{self, AddedLine};
use crate::{FileChange, Pull, Status};

fn file(status: Status, path: &str, content: Option<&str>, added: &[(usize, &str)]) -> FileChange {
    FileChange {
        status,
        old_path: None,
        new_path: Some(path.to_string()),
        added: added
            .iter()
            .map(|(l, t)| AddedLine {
                line: *l,
                text: (*t).to_string(),
            })
            .collect(),
        max_new_line: added.last().map_or(0, |(l, _)| *l),
        content: content.map(str::to_string),
    }
}

fn pull(body: &str) -> Pull {
    Pull {
        number: Some(1),
        title: "a change".to_string(),
        body: body.to_string(),
        state: "open".to_string(),
        head: "0123456789abcdef0123456789abcdef01234567".to_string(),
    }
}

fn input_with(pull: Option<Pull>, files: Vec<FileChange>) -> LintInput {
    LintInput { pull, files }
}

fn by_rule<'a>(report: &'a Report, rule: &str) -> Vec<&'a Finding> {
    report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

#[test]
fn body_refs_reads_fixes_and_refs() {
    assert_eq!(body_refs("Fixes #114"), vec![114]);
    assert_eq!(body_refs("refs #19, refs #93"), vec![19, 93]);
    assert_eq!(body_refs("FIXES #5 and\nFixes  #6"), vec![5, 6]);
    assert_eq!(body_refs("Fixes#7"), vec![7]);
    assert_eq!(body_refs("Fixes #8, #9"), vec![8]);
    assert_eq!(body_refs("Refs #007"), vec![7]);
    assert_eq!(body_refs("no reference here"), Vec::<u64>::new());
    assert_eq!(body_refs("see issue #7"), Vec::<u64>::new());
    assert_eq!(body_refs("prefixes #1"), Vec::<u64>::new());
    assert_eq!(body_refs("Fixes #114\nRefs #114"), vec![114]);
}

#[test]
fn body_ref_rule_fires_only_without_a_reference() {
    let code = file(Status::Added, "src/a.rs", None, &[]);
    let bad = input_with(Some(pull("Just a change.")), vec![code.clone()]);
    let (report, summary) = super::lint(&bad);
    assert_eq!(by_rule(&report, "pr/body-ref").len(), 1);
    assert!(summary.body_checked);
    assert!(summary.body_refs.is_empty());

    for body in ["Fixes #114", "Refs #19, Refs #93", "fixes #5"] {
        let good = input_with(Some(pull(body)), vec![code.clone()]);
        let (report, summary) = super::lint(&good);
        assert!(by_rule(&report, "pr/body-ref").is_empty(), "body {body}");
        assert!(!summary.body_refs.is_empty());
    }
    // No body at all (diff mode without --body-file): the check is skipped.
    let none = input_with(None, vec![code]);
    let (report, summary) = super::lint(&none);
    assert!(by_rule(&report, "pr/body-ref").is_empty());
    assert!(!summary.body_checked);
}

#[test]
fn decision_file_rule_follows_the_critical_paths() {
    let refs = pull("Fixes #114");
    let code = file(Status::Added, "src/a.rs", None, &[]);
    let rules = file(Status::Added, "rules/fanuc-0if-mc.toml", None, &[]);
    let schema = file(Status::Modified, "schema/ncfacts-v1.schema.json", None, &[]);
    let manifest = file(Status::Modified, "Cargo.toml", None, &[]);
    let decision = file(
        Status::Added,
        "docs/decisions/114-pr-lint.md",
        Some("# d\n"),
        &[],
    );
    let index = file(Status::Modified, "docs/decisions/README.md", None, &[]);
    let doc = file(Status::Modified, "docs/pr-lint.md", None, &[]);
    let ci = file(Status::Modified, ".github/workflows/ci.yml", None, &[]);

    // A critical path without a decision file: fires.
    for critical in [rules, schema, manifest] {
        let (report, _) = super::lint(&input_with(Some(refs.clone()), vec![critical]));
        assert_eq!(by_rule(&report, "pr/decision-file").len(), 1);
    }

    // Ordinary code without a decision file: no finding (AGENTS.md: only the
    // critical decisions need a file).
    let (report, _) = super::lint(&input_with(Some(refs.clone()), vec![code.clone()]));
    assert!(by_rule(&report, "pr/decision-file").is_empty());

    // Docs-only and CI-only: no finding.
    let (report, _) = super::lint(&input_with(Some(refs.clone()), vec![doc, ci]));
    assert!(by_rule(&report, "pr/decision-file").is_empty());

    // A critical path with the decision file: clean.
    let (report, _) = super::lint(&input_with(
        Some(refs.clone()),
        vec![
            file(Status::Added, "rules/fanuc-0if-mc.toml", None, &[]),
            decision,
        ],
    ));
    assert!(by_rule(&report, "pr/decision-file").is_empty());
    assert!(by_rule(&report, "pr/decision-file-issue").is_empty());

    // A critical path with only the index touched still needs the file itself.
    let (report, _) = super::lint(&input_with(
        Some(pull("Fixes #114")),
        vec![file(Status::Added, "Cargo.lock", None, &[]), index],
    ));
    assert_eq!(by_rule(&report, "pr/decision-file").len(), 1);
}

#[test]
fn decision_file_issue_rule_checks_the_number() {
    let code = file(Status::Added, "src/a.rs", None, &[]);
    let wrong = file(Status::Added, "docs/decisions/999-other.md", None, &[]);
    let right = file(Status::Added, "docs/decisions/114-pr-lint.md", None, &[]);
    let second = file(Status::Added, "docs/decisions/93-audit.md", None, &[]);

    let (report, _) = super::lint(&input_with(
        Some(pull("Fixes #114")),
        vec![code.clone(), wrong],
    ));
    assert_eq!(by_rule(&report, "pr/decision-file-issue").len(), 1);

    let (report, _) = super::lint(&input_with(
        Some(pull("Refs #19, Refs #93")),
        vec![code.clone(), second],
    ));
    assert!(by_rule(&report, "pr/decision-file-issue").is_empty());

    let (report, _) = super::lint(&input_with(Some(pull("Fixes #114")), vec![code, right]));
    assert!(by_rule(&report, "pr/decision-file-issue").is_empty());
}

#[test]
fn file_size_rule_counts_lines_and_honours_exclusions() {
    let over = "l\n".repeat(401);
    let exact = "l\n".repeat(400);
    let big = file(Status::Added, "src/big.rs", Some(&over), &[]);
    assert_eq!(by_rule(&lint_report(&[big]), "pr/file-size").len(), 1);

    let ok = file(Status::Added, "src/ok.rs", Some(&exact), &[]);
    assert!(by_rule(&lint_report(&[ok]), "pr/file-size").is_empty());

    // Excluded paths are never counted, how large soever.
    for path in [
        "data/ncfacts/x.jsonl",
        "docs/big.md",
        ".github/workflows/big.yml",
        "pilot/x/results/out.json",
        "crates/y/tests/fixtures/card.json",
        "Cargo.lock",
        "program.nc",
    ] {
        let big_data = file(Status::Added, path, Some(&over), &[]);
        assert!(
            by_rule(&lint_report(&[big_data]), "pr/file-size").is_empty(),
            "{path}"
        );
    }

    // A deleted file is not counted; an unreadable one falls back to the
    // diff's lower bound.
    let del = file(Status::Deleted, "src/gone.rs", None, &[]);
    assert!(by_rule(&lint_report(&[del]), "pr/file-size").is_empty());
    let mut unreadable = file(Status::Added, "src/x.rs", None, &[]);
    unreadable.max_new_line = 450;
    let (report, _) = super::lint(&input_with(None, vec![unreadable]));
    let found = by_rule(&report, "pr/file-size");
    assert_eq!(found.len(), 1);
    assert!(
        found[0]
            .why
            .measured
            .as_deref()
            .is_some_and(|m| m.starts_with("at least 450"))
    );
}

fn lint_report(files: &[FileChange]) -> Report {
    super::lint(&input_with(None, files.to_vec())).0
}

#[test]
fn forbidden_rule_scans_added_lines_outside_tests() {
    let content = "\
pub fn code() -> i32 {
    1
}

#[cfg(test)]
mod tests {
    #[test]
    fn t() {
        let v = 1;
        assert_eq!(v, 1);
    }
}
";
    // Line 2 is code; line 9 sits inside the test module.
    let mut f = file(
        Status::Modified,
        "src/lib.rs",
        Some(content),
        &[
            (2, "    v.unwrap()"),
            (9, "        assert_eq!(v.unwrap(), 1);"),
        ],
    );
    f.max_new_line = 11;
    let (report, summary) = super::lint(&input_with(None, vec![f]));
    let found = by_rule(&report, "pr/forbidden-rust");
    assert_eq!(found.len(), 1, "only the code-region line is a finding");
    assert_eq!(found[0].location.line, Some(2));
    assert_eq!(summary.skipped_no_content, 0);

    // unwrap_or and friends are not the forbidden call.
    let ok = file(
        Status::Modified,
        "src/lib.rs",
        Some(content),
        &[(2, "    v.unwrap_or(0)")],
    );
    assert!(by_rule(&lint_report(&[ok]), "pr/forbidden-rust").is_empty());

    // A test file by path is never scanned.
    let test_file = file(
        Status::Modified,
        "crates/x/src/check_tests.rs",
        Some(content),
        &[(2, "    v.unwrap()")],
    );
    assert!(by_rule(&lint_report(&[test_file]), "pr/forbidden-rust").is_empty());

    // Without the file's content the check is skipped and counted.
    let unknown = file(
        Status::Modified,
        "src/lib.rs",
        None,
        &[(2, "    v.unwrap()")],
    );
    let (report, summary) = super::lint(&input_with(None, vec![unknown]));
    assert!(by_rule(&report, "pr/forbidden-rust").is_empty());
    assert_eq!(summary.skipped_no_content, 1);
}

#[test]
fn every_rule_finding_passes_the_shared_form() {
    let over = "l\n".repeat(401);
    let content = "pub fn code() -> i32 {\n    1\n}\n";
    let cases: Vec<(LintInput, &str)> = vec![
        (
            input_with(Some(pull("no reference")), vec![]),
            "pr/body-ref",
        ),
        (
            input_with(
                Some(pull("Fixes #114")),
                vec![file(Status::Added, "rules/fanuc-0if-mc.toml", None, &[])],
            ),
            "pr/decision-file",
        ),
        (
            input_with(
                Some(pull("Fixes #114")),
                vec![
                    file(Status::Added, "src/a.rs", None, &[]),
                    file(Status::Added, "docs/decisions/999-x.md", None, &[]),
                ],
            ),
            "pr/decision-file-issue",
        ),
        (
            input_with(
                None,
                vec![file(Status::Added, "src/big.rs", Some(&over), &[])],
            ),
            "pr/file-size",
        ),
        (
            input_with(
                None,
                vec![file(
                    Status::Modified,
                    "src/a.rs",
                    Some(content),
                    &[(2, "    v.expect(\"x\")")],
                )],
            ),
            "pr/forbidden-rust",
        ),
    ];
    for (input, rule) in cases {
        let (report, _) = super::lint(&input);
        let found = by_rule(&report, rule);
        assert_eq!(found.len(), 1, "seeded case for {rule}");
        let f = found[0];
        f.validate().unwrap_or_else(|e| panic!("{rule}: {e}"));
        let text = render_text(f);
        for part in [
            f.severity.label(),
            rule,
            "why:",
            "source:",
            "suggestion 1:",
            "trade-off:",
        ] {
            assert!(text.contains(part), "{rule} text lacks {part}: {text}");
        }
    }
    // The whole report survives the JSON round trip.
    let all = input_with(
        Some(pull("no reference")),
        vec![
            file(Status::Added, "src/a.rs", None, &[]),
            file(Status::Added, "src/big.rs", Some(&over), &[]),
        ],
    );
    let (report, _) = super::lint(&all);
    let json = report.to_json().unwrap();
    let back = Report::from_json(&json).unwrap();
    assert_eq!(back, report);
    let md = render_markdown(&report.findings);
    assert!(md.contains("pr/body-ref"));
}

#[test]
fn diff_module_wires_added_lines_into_the_checks() {
    // The parser's added lines, with their numbers, are what the rules see.
    let patch = "\
diff --git a/src/a.rs b/src/a.rs
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,1 +1,2 @@
 old
+new v.unwrap()
";
    let parsed = diff::parse(patch);
    assert_eq!(parsed.len(), 1);
    let f = file(
        parsed[0].status(),
        "src/a.rs",
        Some("old\nnew v.unwrap()\n"),
        &[(2, "new v.unwrap()")],
    );
    assert_eq!(f.added[0].line, 2);
    let (report, _) = super::lint(&input_with(None, vec![f]));
    assert_eq!(by_rule(&report, "pr/forbidden-rust").len(), 1);
}
