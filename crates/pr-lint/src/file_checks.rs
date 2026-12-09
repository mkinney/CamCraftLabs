//! The file-level checks of CamCraftLabs#114: the 400-line rule of AGENTS.md
//! and the forbidden Rust APIs (the unwrap, expect and panic calls, and the
//! lint-suppression attribute the shift-left council idea 1 counts). Findings
//! in the shared form (CamCraftLabs#34). Original design.

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};

use crate::forbidden::{test_spans, tokens_in};
use crate::{FileChange, Status};

/// The tool name every finding carries.
pub(crate) const TOOL: &str = "pr-lint";
/// AGENTS.md: "Files stay under 400 lines."
const SIZE_LIMIT: usize = 400;
/// The doc the size, forbidden-call and body rules come from.
pub(crate) const AGENTS_DOC: &str = "CamCraftLabs AGENTS.md";
/// The council report behind the lint-suppression rule.
const COUNCIL_DOC: &str = "docs/council/2026-12-06/council-report.md";

/// Rule `pr/file-size`: no source file over 400 lines (AGENTS.md).
pub fn file_size(files: &[FileChange]) -> Vec<Finding> {
    let mut out = Vec::new();
    for f in files {
        if f.status == Status::Deleted {
            continue;
        }
        let Some(path) = f.new_path.as_deref() else {
            continue;
        };
        if !size_checked(path) {
            continue;
        }
        match &f.content {
            Some(text) => {
                let lines = text.lines().count();
                if lines > SIZE_LIMIT {
                    out.push(size_finding(path, lines, false));
                }
            }
            None if f.max_new_line > SIZE_LIMIT => {
                out.push(size_finding(path, f.max_new_line, true));
            }
            None => {}
        }
    }
    out
}

fn size_finding(path: &str, lines: usize, lower_bound: bool) -> Finding {
    let measured = if lower_bound {
        format!(
            "at least {lines} lines (the file was not readable; the count is the diff's lower bound)"
        )
    } else {
        format!("{lines} lines")
    };
    Finding {
        tool: TOOL.to_string(),
        rule_id: "pr/file-size".to_string(),
        severity: Severity::Costly,
        what: format!("The file `{path}` is over {SIZE_LIMIT} lines"),
        location: Location {
            file: Some(path.to_string()),
            detail: Some("whole file".to_string()),
            ..Default::default()
        },
        why: Why {
            text: "AGENTS.md: files stay under 400 lines, so a long file is hard to review and \
                   moves into CamCraft with a rewrite."
                .to_string(),
            measured: Some(measured),
            limit: Some(format!("{SIZE_LIMIT} lines")),
            source: Source {
                document: Some(AGENTS_DOC.to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![Suggestion {
            fix: "Split the file by responsibility, or move its data (cases, tables, claims) into \
                  a data file the code reads."
                .to_string(),
            trade_off: "More files and a little plumbing; the review stays small.".to_string(),
            confidence: Confidence::Sure,
        }],
        no_safe_suggestion: None,
    }
}

/// True for a path the size rule checks: hand-written source and config, not
/// docs, data, posted programs, recorded results or fixtures. The exclusions
/// are the machine text and recorded output the 400-line rule was never meant
/// for (AGENTS.md keeps the rule under "Code").
fn size_checked(path: &str) -> bool {
    if path.starts_with("docs/") || path.starts_with("data/") || path.starts_with(".github/") {
        return false;
    }
    if path.contains("/results/") || path.contains("/fixtures/") || path.contains("/testdata/") {
        return false;
    }
    if path == "Cargo.lock" {
        return false;
    }
    !matches!(
        path.rsplit_once('.').map(|(_, ext)| ext),
        Some("md" | "jsonl" | "nc" | "canon" | "csv" | "tsv" | "golden")
    )
}

/// Rule `pr/forbidden-rust`: no new unwrap, expect, panic call or
/// lint-suppression attribute outside tests (AGENTS.md; council idea 1).
/// Returns the findings and the number of Rust files the check had to skip
/// because their content was not readable.
pub fn forbidden_api(files: &[FileChange]) -> (Vec<Finding>, usize) {
    let mut out = Vec::new();
    let mut skipped = 0;
    for f in files {
        if f.status == Status::Deleted {
            continue;
        }
        let Some(path) = f.new_path.as_deref() else {
            continue;
        };
        if !path.ends_with(".rs") || test_path(path) {
            continue;
        }
        let Some(content) = &f.content else {
            if !f.added.is_empty() {
                skipped += 1;
            }
            continue;
        };
        if content.contains('\0') {
            continue;
        }
        let spans = test_spans(content);
        for added in &f.added {
            if spans
                .iter()
                .any(|(s, e)| *s <= added.line && added.line <= *e)
            {
                continue;
            }
            for name in tokens_in(&added.text) {
                out.push(forbidden_finding(path, added.line, name));
            }
        }
    }
    (out, skipped)
}

/// True when a check needs the new version of the file: the size rule counts
/// its lines, or the forbidden-API rule scans it as Rust outside tests.
pub fn needs_content(path: &str) -> bool {
    (path.ends_with(".rs") && !test_path(path)) || size_checked(path)
}

/// True for a path whose whole file is test code: a `tests/` directory or a
/// `*_tests.rs` / `tests.rs` name (the repo's convention for unit-test files).
fn test_path(path: &str) -> bool {
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.ends_with("_tests.rs")
        || path.ends_with("tests.rs")
}

fn forbidden_finding(path: &str, line: usize, name: &str) -> Finding {
    let suppression = name.starts_with("allow");
    let (why, document) = if suppression {
        (
            "The shift-left council (idea 1) counts a new lint suppression as a finding: it hides \
             the lint for the rest of the item, and a review round goes into finding out why.",
            COUNCIL_DOC,
        )
    } else {
        (
            "AGENTS.md: no unwrap, expect or panic outside tests. In shipping code it can stop \
             the program at run time; the error must be returned with a clear message.",
            AGENTS_DOC,
        )
    };
    let suggestion = if suppression {
        Suggestion {
            fix: "Remove the attribute, or keep it with the reason in the decision file and the \
                  pull request body."
                .to_string(),
            trade_off: "A suppressed lint stays suppressed for the item; the reason must be \
                        findable."
                .to_string(),
            confidence: Confidence::Unsure,
        }
    } else {
        Suggestion {
            fix: "Return the error instead: `?`, `ok_or` with a clear message, or a `match`."
                .to_string(),
            trade_off: "A few more lines; the error path becomes explicit.".to_string(),
            confidence: Confidence::Sure,
        }
    };
    Finding {
        tool: TOOL.to_string(),
        rule_id: "pr/forbidden-rust".to_string(),
        severity: Severity::WillFail,
        what: format!("New `{name}` outside tests in `{path}`"),
        location: Location {
            file: Some(path.to_string()),
            line: Some(line),
            ..Default::default()
        },
        why: Why {
            text: why.to_string(),
            measured: None,
            limit: None,
            source: Source {
                document: Some(document.to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![suggestion],
        no_safe_suggestion: None,
    }
}
