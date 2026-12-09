//! The pull-request-level checks of CamCraftLabs#114: the body names an issue
//! (`pr/body-ref`) and a decision file exists when the diff changes code
//! (`pr/decision-file`, `pr/decision-file-issue`). Findings in the shared form
//! (CamCraftLabs#34). The rules are this repo's own: AGENTS.md and
//! docs/decisions/README.md. Original design.

use findings::{Confidence, Finding, Location, Report, Severity, Source, Suggestion, Why};

use crate::LintInput;
use crate::bodyref::body_refs;
use crate::file_checks::{AGENTS_DOC, TOOL, file_size, forbidden_api};

/// The doc the body and decision-file rules come from.
const DECISIONS_DOC: &str = "docs/decisions/README.md";

/// What a lint run checked, for the command's summary line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Rust files whose content a check needed but could not read.
    pub skipped_no_content: usize,
    /// True when a pull request body was available and checked.
    pub body_checked: bool,
    /// The issue numbers the body names, in order, without repeats.
    pub body_refs: Vec<u64>,
}

/// Runs every check and returns the report and the summary.
pub fn lint(input: &LintInput) -> (Report, Summary) {
    let refs = match &input.pull {
        Some(pull) => body_refs(&pull.body),
        None => Vec::new(),
    };
    let mut findings = Vec::new();
    findings.extend(body_ref(input, &refs));
    findings.extend(decision_file(input, &refs));
    findings.extend(file_size(&input.files));
    let (rust_findings, skipped) = forbidden_api(&input.files);
    findings.extend(rust_findings);
    let summary = Summary {
        skipped_no_content: skipped,
        body_checked: input.pull.is_some(),
        body_refs: refs,
    };
    (Report::new(findings), summary)
}

/// Rule `pr/body-ref`: the body names an issue, so the decision file and the
/// index can name it too.
fn body_ref(input: &LintInput, refs: &[u64]) -> Vec<Finding> {
    if input.pull.is_none() || !refs.is_empty() {
        return Vec::new();
    }
    vec![Finding {
        tool: TOOL.to_string(),
        rule_id: "pr/body-ref".to_string(),
        severity: Severity::WillFail,
        what: "The pull request body names no issue: no `Fixes #N` or `Refs #N` line".to_string(),
        location: Location {
            detail: Some("the pull request body".to_string()),
            ..Default::default()
        },
        why: Why {
            text:
                "Every Labs pull request ties to an issue, so its decision file and the decision \
                   index can name it; a body without a number leaves the change untraceable."
                    .to_string(),
            measured: Some("0 issue references".to_string()),
            limit: Some("at least one `Fixes #N` or `Refs #N`".to_string()),
            source: Source {
                document: Some(AGENTS_DOC.to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![Suggestion {
            fix: "Add a `Fixes #N` line (or `Refs #N` when the pull request only advances the \
                  issue) to the body."
                .to_string(),
            trade_off: "One more line; the issue closes or updates with the merge.".to_string(),
            confidence: Confidence::Sure,
        }],
        no_safe_suggestion: None,
    }]
}

/// Rules `pr/decision-file` (a decision file when the diff changes a critical
/// area) and `pr/decision-file-issue` (the file's number is one the body
/// names).
fn decision_file(input: &LintInput, refs: &[u64]) -> Vec<Finding> {
    let mut out = Vec::new();
    let critical: Vec<&str> = input
        .files
        .iter()
        .filter_map(|f| f.new_path.as_deref().or(f.old_path.as_deref()))
        .filter(|p| is_critical_path(p))
        .collect();
    let touched: Vec<&str> = input
        .files
        .iter()
        .filter_map(|f| f.new_path.as_deref())
        .filter(|p| is_decision_path(p) && *p != "docs/decisions/README.md")
        .collect();
    if !critical.is_empty() && touched.is_empty() {
        out.push(missing_decision_file(&critical));
    }
    if !refs.is_empty() && !touched.is_empty() && !touched.iter().any(|p| matches_issue(p, refs)) {
        out.push(wrong_issue_decision_file(&touched, refs));
    }
    out
}

fn missing_decision_file(critical: &[&str]) -> Finding {
    Finding {
        tool: TOOL.to_string(),
        rule_id: "pr/decision-file".to_string(),
        severity: Severity::Costly,
        what: "The pull request changes a critical area but adds no decision file".to_string(),
        location: Location {
            detail: Some("the pull request (no docs/decisions/ file in the diff)".to_string()),
            ..Default::default()
        },
        why: Why {
            text: "AGENTS.md: a pull request writes docs/decisions/<issue>-<slug>.md when it \
                   decides something critical - the safety of machine output, clean room or \
                   licence, private data or publishing, a data format or schema that others \
                   depend on, or an owner decision. The diff touches a critical path; if the \
                   change decides something critical, the file records it, and AGENTS.md says: \
                   if unsure whether it is critical, write the file."
                .to_string(),
            measured: Some(format!(
                "0 decision files in the diff; critical paths: {}",
                critical.join(", ")
            )),
            limit: Some("a decision file when the change decides something critical".to_string()),
            source: Source {
                document: Some(AGENTS_DOC.to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![Suggestion {
            fix: "If the change decides something critical, add \
                  docs/decisions/<issue>-<slug>.md with the Decided, Why, Dropped and Cost \
                  sections and the row to the index in docs/decisions/README.md; if it decides \
                  nothing critical, nothing is needed."
                .to_string(),
            trade_off: "One more file; the choice stays findable after the merge.".to_string(),
            confidence: Confidence::Unsure,
        }],
        no_safe_suggestion: None,
    }
}

fn wrong_issue_decision_file(touched: &[&str], refs: &[u64]) -> Finding {
    Finding {
        tool: TOOL.to_string(),
        rule_id: "pr/decision-file-issue".to_string(),
        severity: Severity::Costly,
        what: "The decision file the diff adds names another issue than the body".to_string(),
        location: Location {
            detail: Some(format!(
                "{}; the body names {}",
                touched.join(", "),
                ref_list(refs)
            )),
            ..Default::default()
        },
        why: Why {
            text: "docs/decisions/README.md names each file docs/decisions/<issue>-<slug>.md with \
                   the issue the pull request fixes or refs; a file whose number is not one of \
                   them records a decision under the wrong issue."
                .to_string(),
            measured: Some(touched.join(", ")),
            limit: Some(format!("a file named after one of {}", ref_list(refs))),
            source: Source {
                document: Some(DECISIONS_DOC.to_string()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: vec![Suggestion {
            fix: "Rename the file to the issue the body names (or fix the body), and keep the \
                  index row in step."
                .to_string(),
            trade_off: "A rename touches the index too; the decision stays with its issue."
                .to_string(),
            confidence: Confidence::Sure,
        }],
        no_safe_suggestion: None,
    }
}

fn ref_list(refs: &[u64]) -> String {
    refs.iter()
        .map(|n| format!("#{n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// True for a path AGENTS.md names in its list of critical decisions, as far
/// as a path can tell: a data format or schema others depend on (`schema/`,
/// `data/ncfacts/`, `data/support/`, the findings form in `crates/findings/`),
/// the rules of what G-code is accepted (`rules/`), and the dependency and
/// licence surface (`Cargo.toml`, `Cargo.lock`). The other critical areas (an
/// owner decision, a clean-room judgement) are not visible from a path; the
/// rule says so in the finding. Extending the list is one line here.
fn is_critical_path(path: &str) -> bool {
    path.starts_with("schema/")
        || path.starts_with("data/ncfacts/")
        || path.starts_with("data/support/")
        || path.starts_with("crates/findings/")
        || path.starts_with("rules/")
        || path == "Cargo.toml"
        || path == "Cargo.lock"
}

fn is_decision_path(path: &str) -> bool {
    path.starts_with("docs/decisions/")
}

/// True when the file's name starts with the number of an issue the body
/// names: `docs/decisions/114-pr-lint.md` for `Fixes #114`.
fn matches_issue(path: &str, refs: &[u64]) -> bool {
    let name = path.rsplit_once('/').map_or(path, |(_, n)| n);
    refs.iter().any(|n| name.starts_with(&format!("{n}-")))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
