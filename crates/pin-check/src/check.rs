//! The check itself: resolve the PR, apply its test changes to the base
//! commit in the throwaway clone, run the named tests, and fold the group
//! results into one outcome. Original design; no outside source.

use std::path::PathBuf;

use crate::cargo::{self, GroupRun, Target, TestOutcome};
use crate::{git, pull, report, rustsrc};

/// What the check concluded about one PR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    /// At least one named test fails on the base commit: the tests pin the fix.
    FailsOnParent,
    /// Every named test passes on the base commit: they do not pin the fix.
    PassesOnParent,
    /// The test files do not compile on the base commit: a person must look.
    DoesNotCompile,
    /// A named test did not run (not found or ignored): a person must look.
    NeedsLook,
    /// `--no-run`: the plan was made, the tests were not run.
    NotRun,
}

impl Outcome {
    /// The words the report shows.
    pub fn show(self) -> &'static str {
        match self {
            Outcome::FailsOnParent => "fails on the parent (good)",
            Outcome::PassesOnParent => "passes on the parent (does not pin)",
            Outcome::DoesNotCompile => "does not compile on the parent (needs a human look)",
            Outcome::NeedsLook => "needs a human look",
            Outcome::NotRun => "not run",
        }
    }
}

/// The verdict of one cargo run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GroupVerdict {
    Fails,
    Passes,
    DoesNotCompile,
    NeedsLook,
}

/// One named test as the report shows it: the file it came from and its full
/// test name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NamedTest {
    pub file: String,
    pub name: String,
}

/// One cargo run's report.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GroupReport {
    pub pkg_dir: String,
    pub target: String,
    pub verdict: GroupVerdict,
    /// Full test name and what it did: ok, FAILED, ignored or not-found.
    pub tests: Vec<(String, String)>,
    pub seconds: u64,
    pub note: String,
}

/// The whole check of one PR.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PrReport {
    pub pr: u32,
    pub merge: String,
    pub base: String,
    pub head: String,
    /// The ref the merge commit was looked up on, when it was looked up.
    pub found_on: Option<String>,
    pub outcome: Outcome,
    /// The test files whose head version was applied to the base commit.
    pub files: Vec<String>,
    /// Test files that were skipped, with the reason.
    pub skipped: Vec<String>,
    pub groups: Vec<GroupReport>,
    pub seconds: u64,
}

/// Everything one run needs.
#[derive(Clone)]
pub struct Options {
    pub camcraft: PathBuf,
    pub out: PathBuf,
    pub scratch: PathBuf,
    pub target_dir: PathBuf,
    pub jobs: Option<u32>,
    pub no_run: bool,
    pub pr: u32,
    pub merge: Option<String>,
    pub base: Option<String>,
    pub reref: Option<String>,
}

/// Runs the check of one PR and writes its reports under `out/<pr>/`.
pub fn run(opts: &Options) -> Result<PrReport, String> {
    let started = std::time::Instant::now();
    let (pr_info, _subject) = pull::resolve(
        &opts.camcraft,
        &opts.scratch,
        opts.pr,
        opts.merge.as_deref(),
        opts.base.as_deref(),
        opts.reref.as_deref(),
    )?;
    let changes = git::diff_name_status(&opts.scratch, &pr_info.base, &pr_info.head)?;
    let mut skipped = Vec::new();
    let mut named: Vec<(String, Vec<String>)> = Vec::new(); // file -> test names
    for ch in &changes {
        if !rustsrc::is_test_file(&ch.new) {
            continue;
        }
        if ch.status == "D" {
            skipped.push(format!("{}: deleted test files are not replayed", ch.new));
            continue;
        }
        let head_src = git::show(&opts.scratch, &pr_info.head, &ch.new)?;
        let base_ref = ch.old.as_deref().unwrap_or(&ch.new);
        let base_src = if git::has_path(&opts.scratch, &pr_info.base, base_ref) {
            git::show(&opts.scratch, &pr_info.base, base_ref).ok()
        } else {
            None
        };
        let names = rustsrc::named_tests(base_src.as_deref(), &head_src);
        if !names.is_empty() {
            named.push((ch.new.clone(), names));
        }
    }
    if named.is_empty() {
        return Err(format!(
            "PR #{}: no test functions added or changed in its test files, so there is nothing to pin",
            opts.pr
        ));
    }
    // Group the named tests by cargo target.
    let mut groups: Vec<(String, Target, Vec<NamedTest>)> = Vec::new();
    for (file, names) in &named {
        let (pkg_dir, target) = cargo::target_of(file)
            .ok_or_else(|| format!("PR #{}: cannot map {file} to a cargo target", opts.pr))?;
        match groups
            .iter_mut()
            .find(|(d, t, _)| d == &pkg_dir && *t == target)
        {
            Some((_, _, tests)) => tests.extend(names.iter().map(|n| NamedTest {
                file: file.clone(),
                name: cargo::full_name(file, n),
            })),
            None => groups.push((
                pkg_dir,
                target,
                names
                    .iter()
                    .map(|n| NamedTest {
                        file: file.clone(),
                        name: cargo::full_name(file, n),
                    })
                    .collect(),
            )),
        }
    }
    git::checkout_base(&opts.scratch, &pr_info.base)?;
    let files: Vec<String> = named.iter().map(|(f, _)| f.clone()).collect();
    for (file, _) in &named {
        let head_src = git::show(&opts.scratch, &pr_info.head, file)?;
        let path = opts.scratch.join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, head_src).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let mut reports = Vec::new();
    for (pkg_dir, target, tests) in &groups {
        let names: Vec<String> = tests.iter().map(|t| t.name.clone()).collect();
        let run = if opts.no_run {
            GroupRun {
                ran: false,
                lines: Vec::new(),
                build_error: None,
                seconds: 0,
            }
        } else {
            let pkg = cargo::package_name(&opts.scratch, pkg_dir)?;
            cargo::run_tests(
                &opts.scratch,
                &pkg,
                target,
                &names,
                &opts.target_dir,
                opts.jobs,
            )
        };
        reports.push(group_report(pkg_dir, target, tests, &run, opts.no_run));
    }
    git::cleanup(&opts.scratch)?;
    let outcome = if opts.no_run {
        Outcome::NotRun
    } else {
        fold(&reports.iter().map(|g| g.verdict).collect::<Vec<_>>())
    };
    let pr_report = PrReport {
        pr: opts.pr,
        merge: pr_info.merge,
        base: pr_info.base,
        head: pr_info.head,
        found_on: pr_info.found_on,
        outcome,
        files,
        skipped,
        groups: reports,
        seconds: started.elapsed().as_secs(),
    };
    report::write(&opts.out, opts.pr, &pr_report)?;
    Ok(pr_report)
}

/// One group's verdict and note from its run.
fn group_report(
    pkg_dir: &str,
    target: &Target,
    tests: &[NamedTest],
    run: &GroupRun,
    no_run: bool,
) -> GroupReport {
    if no_run {
        return GroupReport {
            pkg_dir: pkg_dir.to_string(),
            target: target.show(),
            verdict: GroupVerdict::Passes,
            tests: tests
                .iter()
                .map(|t| (t.name.clone(), "not-run".to_string()))
                .collect(),
            seconds: 0,
            note: "not run (--no-run)".to_string(),
        };
    }
    if let Some(err) = &run.build_error {
        return GroupReport {
            pkg_dir: pkg_dir.to_string(),
            target: target.show(),
            verdict: GroupVerdict::DoesNotCompile,
            tests: tests
                .iter()
                .map(|t| (t.name.clone(), "not-run".to_string()))
                .collect(),
            seconds: run.seconds,
            note: err.clone(),
        };
    }
    let names: Vec<String> = tests.iter().map(|t| t.name.clone()).collect();
    let outs = cargo::outcomes(&names, run);
    let any_failed = outs.iter().any(|(_, o)| *o == TestOutcome::Failed);
    let any_unrun = outs
        .iter()
        .any(|(_, o)| matches!(o, TestOutcome::Ignored | TestOutcome::NotFound));
    let verdict = if any_failed {
        GroupVerdict::Fails
    } else if any_unrun {
        GroupVerdict::NeedsLook
    } else {
        GroupVerdict::Passes
    };
    GroupReport {
        pkg_dir: pkg_dir.to_string(),
        target: target.show(),
        verdict,
        tests: outs
            .into_iter()
            .map(|(name, o)| {
                let word = match o {
                    TestOutcome::Passed => "ok",
                    TestOutcome::Failed => "FAILED",
                    TestOutcome::Ignored => "ignored",
                    TestOutcome::NotFound => "not-found",
                };
                (name, word.to_string())
            })
            .collect(),
        seconds: run.seconds,
        note: String::new(),
    }
}

/// The PR outcome from the group verdicts: a compile failure is reported
/// first (a person must look), then a test that fails (the fix is pinned),
/// then anything that did not run.
pub fn fold(verdicts: &[GroupVerdict]) -> Outcome {
    if verdicts.contains(&GroupVerdict::DoesNotCompile) {
        return Outcome::DoesNotCompile;
    }
    if verdicts.contains(&GroupVerdict::Fails) {
        return Outcome::FailsOnParent;
    }
    if verdicts.contains(&GroupVerdict::NeedsLook) {
        return Outcome::NeedsLook;
    }
    Outcome::PassesOnParent
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_orders_the_verdicts() {
        use GroupVerdict::*;
        assert_eq!(fold(&[Fails, Passes]), Outcome::FailsOnParent);
        assert_eq!(fold(&[Passes, Passes]), Outcome::PassesOnParent);
        assert_eq!(fold(&[Passes, DoesNotCompile]), Outcome::DoesNotCompile);
        assert_eq!(fold(&[Fails, DoesNotCompile]), Outcome::DoesNotCompile);
        assert_eq!(fold(&[NeedsLook, Passes]), Outcome::NeedsLook);
        assert_eq!(fold(&[]), Outcome::PassesOnParent);
    }

    #[test]
    fn outcome_words() {
        assert_eq!(Outcome::FailsOnParent.show(), "fails on the parent (good)");
        assert_eq!(
            Outcome::PassesOnParent.show(),
            "passes on the parent (does not pin)"
        );
        assert!(Outcome::DoesNotCompile.show().contains("human look"));
    }
}
