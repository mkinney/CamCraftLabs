//! Writes what the check reports: the result JSON of one PR, the finding in
//! the shared form of CamCraftLabs#34, and the replay table. Original design;
//! no outside source.

use findings::{Confidence, Finding, Location, Report, Severity, Source, Suggestion, Why};

use crate::check::{Outcome, PrReport};

/// The short commit id shown in reports.
fn short(sha: &str) -> &str {
    &sha[..sha.len().min(9)]
}

/// Writes `<out>/<pr>/result.json`, and `findings.json` when the check ran
/// (a `--no-run` plan has no finding).
pub fn write(out: &std::path::Path, pr: u32, report: &PrReport) -> Result<(), String> {
    let dir = out.join(pr.to_string());
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let json = serde_json::to_string_pretty(report).map_err(|e| format!("result json: {e}"))?;
    std::fs::write(dir.join("result.json"), format!("{json}\n"))
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    if report.outcome != Outcome::NotRun {
        let findings = Report::new(vec![finding_for(report)]);
        let text = findings
            .to_json()
            .map_err(|e| format!("findings json: {e}"))?;
        std::fs::write(dir.join("findings.json"), format!("{text}\n"))
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

/// Counts over the named tests of all groups: (passed, failed, unrun, total).
fn counts(report: &PrReport) -> (usize, usize, usize, usize) {
    let mut passed = 0;
    let mut failed = 0;
    let mut unrun = 0;
    let mut total = 0;
    for g in &report.groups {
        for (_, word) in &g.tests {
            total += 1;
            match word.as_str() {
                "ok" => passed += 1,
                "FAILED" => failed += 1,
                _ => unrun += 1,
            }
        }
    }
    (passed, failed, unrun, total)
}

/// The measured line shared by the findings.
fn measured_line(report: &PrReport) -> String {
    let (passed, failed, unrun, total) = counts(report);
    format!(
        "{passed} passed, {failed} failed, {unrun} did not run, of {}",
        counted(report, total)
    )
}

/// The words for what was counted: the named few, or, when the PR changed
/// test code without naming a test (`ran_all`), every test of the changed
/// targets. The count is not "named tests" in that case: it is the whole
/// target.
fn counted(report: &PrReport, total: usize) -> String {
    if report.ran_all {
        format!("{total} tests of the changed targets")
    } else {
        format!("{total} named tests")
    }
}

/// The finding of one PR in the shared form of CamCraftLabs#34. Every branch
/// passes `Finding::validate`.
pub fn finding_for(report: &PrReport) -> Finding {
    let (_, failed, unrun, total) = counts(report);
    let pr = report.pr;
    let base = short(&report.base);
    let merge = short(&report.merge);
    let groups = report
        .groups
        .iter()
        .map(|g| format!("{} {}", g.pkg_dir, g.target))
        .collect::<Vec<_>>()
        .join(", ");
    let (rule_id, severity, what, limit, suggestions, no_safe) = match report.outcome {
        Outcome::FailsOnParent => (
            "PIN-01",
            Severity::Note,
            format!(
                "CamCraft fix PR #{pr}: {failed} of {} fail on the base commit \
                 {base}: the tests pin the fix.",
                counted(report, total)
            ),
            "at least one named test fails on the base commit".to_string(),
            vec![Suggestion {
                fix: "Keep this test: it fails without the fix, so it pins it.".to_string(),
                trade_off:
                    "Assert the behaviour, not the exact wording, so a later refactor does not \
                     break it."
                        .to_string(),
                confidence: Confidence::Sure,
            }],
            None,
        ),
        Outcome::PassesOnParent => (
            "PIN-02",
            Severity::Costly,
            format!(
                "CamCraft fix PR #{pr}: all {} pass on the base commit {base}: \
                 they do not pin the fix.",
                counted(report, total)
            ),
            "at least one named test fails on the base commit".to_string(),
            vec![Suggestion {
                fix: "Make the test assert the behaviour the fix changes (the refusal, the \
                      corrected value), so it fails without the fix."
                    .to_string(),
                trade_off:
                    "The test then depends on the fix's exact output; assert the behaviour, not \
                     the wording."
                        .to_string(),
                confidence: Confidence::Sure,
            }],
            None,
        ),
        Outcome::DoesNotCompile => (
            "PIN-03",
            Severity::Note,
            format!(
                "The test files of CamCraft fix PR #{pr} do not compile on the base commit \
                 {base}: a person must look."
            ),
            "every named test compiles on the base commit".to_string(),
            vec![Suggestion {
                fix: "Read the compile error on the base commit: the test may call an API the \
                      fix adds (expected), or it may test the wrong layer."
                    .to_string(),
                trade_off: "A manual step; the tool cannot judge which.".to_string(),
                confidence: Confidence::Unsure,
            }],
            None,
        ),
        Outcome::NeedsLook => (
            "PIN-04",
            Severity::Note,
            format!(
                "CamCraft fix PR #{pr}: {unrun} of {} did not run on the base commit {base}: \
                 a person must look.",
                counted(report, total)
            ),
            "every named test runs on the base commit".to_string(),
            vec![Suggestion {
                fix: "Run the target by hand on the base commit and check why the test did not \
                      run (renamed module, cfg gate, typo)."
                    .to_string(),
                trade_off: "A manual step for the cases the matcher cannot settle.".to_string(),
                confidence: Confidence::Unsure,
            }],
            None,
        ),
        Outcome::NotRun => (
            "PIN-05",
            Severity::Note,
            format!("CamCraft fix PR #{pr}: the test plan was made but the tests were not run."),
            "the named tests were run on the base commit".to_string(),
            Vec::new(),
            Some("This was a --no-run plan; run the check to get a result.".to_string()),
        ),
    };
    Finding {
        tool: "pin-check".to_string(),
        rule_id: rule_id.to_string(),
        severity,
        what,
        location: Location {
            file: report.files.first().cloned(),
            line: None,
            block: None,
            detail: Some(format!(
                "CamCraft PR #{pr} (merge {merge}), targets: {groups}"
            )),
        },
        why: Why {
            text: format!(
                "pin-check copied the PR's test files onto the base commit (the merge base of \
                 the PR and main at merge commit {merge}) and ran the named tests there; CamCraft \
                 itself was not changed."
            ),
            measured: Some(measured_line(report)),
            limit: Some(limit),
            source: Source {
                document: Some(format!("NeoTech/Camcraft PR #{pr} (merge {merge})")),
                page: None,
                ncfact: None,
            },
        },
        suggestions,
        no_safe_suggestion: no_safe,
    }
}

/// The replay table: one row per group, then the summary of the three
/// results. This is the table CamCraftLabs#115 asks for.
pub fn replay_table(reports: &[PrReport]) -> String {
    let mut lines = vec![
        "| PR | Result | Crate | Target | Named tests | Note |".to_string(),
        "|---|---|---|---|---|---|".to_string(),
    ];
    for r in reports {
        let tests = r
            .groups
            .iter()
            .flat_map(|g| g.tests.iter())
            .map(|(name, word)| {
                let name = name.rsplit("::").next().unwrap_or(name);
                format!("{name} {word}")
            })
            .collect::<Vec<_>>()
            .join("; ");
        for g in &r.groups {
            let note = if g.note.is_empty() {
                String::new()
            } else {
                g.note.replace('|', "\\|")
            };
            lines.push(format!(
                "| #{} | {} | {} | {} | {} | {} |",
                r.pr,
                r.outcome.show(),
                g.pkg_dir,
                g.target,
                tests,
                note
            ));
        }
        if r.groups.is_empty() {
            lines.push(format!("| #{} | {} | | | | |", r.pr, r.outcome.show()));
        }
    }
    lines.push(String::new());
    lines.push("## Summary".to_string());
    lines.push(String::new());
    // All result kinds are listed, counts included: a replay with none of a
    // kind says so instead of hiding it.
    let order = [
        Outcome::FailsOnParent,
        Outcome::PassesOnParent,
        Outcome::DoesNotCompile,
        Outcome::NeedsLook,
    ];
    for o in &order {
        let n = reports.iter().filter(|r| &r.outcome == o).count();
        lines.push(format!("- {} — {} PR(s)", o.show(), n));
    }
    let not_run = reports
        .iter()
        .filter(|r| r.outcome == Outcome::NotRun)
        .count();
    if not_run > 0 {
        lines.push(format!("- {} — {} PR(s)", Outcome::NotRun.show(), not_run));
    }
    lines.join("\n") + "\n"
}

/// The one-line summary shown while the replay runs.
pub fn one_line(report: &PrReport) -> String {
    let (passed, failed, unrun, total) = counts(report);
    let of = if report.ran_all {
        "every test of the changed targets".to_string()
    } else {
        format!("of {total} named tests")
    };
    format!(
        "PR #{}: {} — {passed} passed, {failed} failed, {unrun} did not run, {of} on {} \
         ({}s)",
        report.pr,
        report.outcome.show(),
        short(&report.base),
        report.seconds
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{GroupReport, GroupVerdict};

    fn report(outcome: Outcome) -> PrReport {
        PrReport {
            pr: 7,
            merge: "abcdef123456789".to_string(),
            base: "9947a70bed563ecf".to_string(),
            head: "eab1c27680799fbe".to_string(),
            found_on: Some("refs/pin/main".to_string()),
            outcome,
            files: vec!["crates/post/tests/script_cycles/bore_cycle.rs".to_string()],
            skipped: Vec::new(),
            groups: vec![GroupReport {
                pkg_dir: "crates/post".to_string(),
                target: "--test script_cycles".to_string(),
                verdict: GroupVerdict::Passes,
                tests: vec![
                    (
                        "bore_cycle::mazak_refuses".to_string(),
                        "FAILED".to_string(),
                    ),
                    ("bore_cycle::mazak_posts".to_string(), "ok".to_string()),
                ],
                seconds: 3,
                note: String::new(),
            }],
            ran_all: false,
            seconds: 4,
        }
    }

    #[test]
    fn every_outcome_finds_a_valid_finding() {
        for outcome in [
            Outcome::FailsOnParent,
            Outcome::PassesOnParent,
            Outcome::DoesNotCompile,
            Outcome::NeedsLook,
            Outcome::NotRun,
        ] {
            let f = finding_for(&report(outcome));
            f.validate().unwrap_or_else(|e| panic!("{outcome:?}: {e}"));
            assert_eq!(f.tool, "pin-check");
        }
    }

    #[test]
    fn table_shows_the_results_and_summary() {
        let table = replay_table(&[
            report(Outcome::FailsOnParent),
            report(Outcome::PassesOnParent),
        ]);
        assert!(table.contains("fails on the parent (good)"));
        assert!(table.contains("passes on the parent (does not pin)"));
        assert!(table.contains("## Summary"));
        assert!(table.contains("mazak_refuses FAILED"));
        assert!(table.contains("mazak_posts ok"));
    }

    #[test]
    fn summary_lists_every_result_kind_even_at_zero() {
        let table = replay_table(&[report(Outcome::FailsOnParent)]);
        let summary = table.split_once("## Summary").unwrap().1;
        assert!(summary.contains("fails on the parent (good) — 1 PR(s)"));
        assert!(summary.contains("passes on the parent (does not pin) — 0 PR(s)"));
        assert!(summary.contains("does not compile on the parent (needs a human look) — 0 PR(s)"));
        assert!(summary.contains("needs a human look — 0 PR(s)"));
        assert!(!summary.contains("not run"));
    }

    #[test]
    fn counts_and_measured_line() {
        let r = report(Outcome::PassesOnParent);
        assert_eq!(counts(&r), (1, 1, 0, 2));
        assert!(measured_line(&r).contains("1 passed, 1 failed"));
    }

    #[test]
    fn ran_all_wording_does_not_say_named_tests() {
        // When no test was named, the count is every test of the changed
        // targets, not "named tests" (N3).
        let mut r = report(Outcome::FailsOnParent);
        r.ran_all = true;
        let measured = measured_line(&r);
        assert!(measured.contains("of 2 tests of the changed targets"));
        assert!(!measured.contains("named tests"));
        let f = finding_for(&r);
        assert!(f.what.contains("1 of 2 tests of the changed targets fail"));
        assert!(!f.what.contains("named tests"));
        f.validate().unwrap();
    }
}
