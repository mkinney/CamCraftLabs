//! Maps a test file to its cargo test target and runs it in the scratch
//! checkout. Only `cargo test` is run, never a build of CamCraft itself beyond
//! what that needs; the source clone is never written to. Original design; no
//! outside source.

use std::path::Path;
use std::process::Command;

use crate::rustsrc;

/// Which cargo test target a file belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// `cargo test -p <pkg> --test <name>`
    Test(String),
    /// `cargo test -p <pkg> --lib` (a unit-test module in src/)
    Lib,
}

impl Target {
    /// The words shown in a report.
    pub fn show(&self) -> String {
        match self {
            Target::Test(t) => format!("--test {t}"),
            Target::Lib => "--lib".to_string(),
        }
    }
}

/// The cargo target of a test file: integration files name their target after
/// the file or directory under `tests/`; `src/` test modules run in the lib.
/// Only files under a package root are mapped.
pub fn target_of(file: &str) -> Option<(String, Target)> {
    if !rustsrc::is_test_file(file) {
        return None;
    }
    let segs: Vec<&str> = file.split('/').collect();
    match segs.iter().position(|s| *s == "tests") {
        Some(i) => {
            let pkg_dir = segs[..i].join("/");
            let rel = &segs[i + 1..];
            if rel.len() == 1 {
                let stem = rel[0].trim_end_matches(".rs");
                Some((pkg_dir, Target::Test(stem.to_string())))
            } else {
                Some((pkg_dir, Target::Test(rel[0].to_string())))
            }
        }
        None => {
            let src_at = segs.iter().position(|s| *s == "src")?;
            Some((segs[..src_at].join("/"), Target::Lib))
        }
    }
}

/// The package name of `pkg_dir` (a directory with a Cargo.toml), read from
/// the checkout: the `name` of the `[package]` section.
pub fn package_name(scratch: &Path, pkg_dir: &str) -> Result<String, String> {
    let manifest = scratch.join(pkg_dir).join("Cargo.toml");
    let text =
        std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let mut in_package = false;
    let mut fallback: Option<String> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t.trim_matches(['[', ']']) == "package";
            continue;
        }
        if let Some(value) = t
            .strip_prefix("name")
            .and_then(|r| r.trim_start().strip_prefix('='))
        {
            let name = value.trim().trim_matches('"').to_string();
            if in_package {
                return Ok(name);
            }
            fallback.get_or_insert(name);
        }
    }
    fallback.ok_or_else(|| format!("{}: no package name", manifest.display()))
}

/// One test as the test binary reported it: its full name and ok / FAILED /
/// ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TestLine {
    pub name: String,
    pub result: String,
}

/// What one cargo run produced.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GroupRun {
    /// True when the test binary ran (its `running N tests` line was seen).
    pub ran: bool,
    pub lines: Vec<TestLine>,
    /// The first error lines when the build or the command failed.
    pub build_error: Option<String>,
    pub seconds: u64,
}

/// Runs `cargo test` for one group of named tests and parses the output.
pub fn run_tests(
    scratch: &Path,
    pkg: &str,
    target: &Target,
    names: &[String],
    target_dir: &Path,
    jobs: Option<u32>,
) -> GroupRun {
    let start = std::time::Instant::now();
    let mut cmd = Command::new("cargo");
    cmd.current_dir(scratch)
        .arg("test")
        .arg("-p")
        .arg(pkg)
        .args(match target {
            Target::Test(t) => vec!["--test", t],
            Target::Lib => vec!["--lib"],
        })
        .arg("--")
        .args(names);
    cmd.env("CARGO_TARGET_DIR", target_dir);
    if let Some(j) = jobs {
        cmd.env("CARGO_BUILD_JOBS", j.to_string());
    }
    let out = match cmd.output() {
        Ok(o) => o,
        Err(e) => {
            return GroupRun {
                ran: false,
                lines: Vec::new(),
                build_error: Some(format!("cargo: {e}")),
                seconds: start.elapsed().as_secs(),
            };
        }
    };
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let lines = parse_test_lines(&text);
    let ran = text
        .lines()
        .any(|l| l.starts_with("running ") || l.starts_with("test result:"));
    let build_error = if lines.is_empty() && !ran {
        Some(first_errors(&text))
    } else {
        None
    };
    GroupRun {
        ran,
        lines,
        build_error,
        seconds: start.elapsed().as_secs(),
    }
}

/// The `test <name> ... <result>` lines of a cargo test run.
pub fn parse_test_lines(text: &str) -> Vec<TestLine> {
    text.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("test ")?;
            let (name, result) = rest.split_once(" ... ")?;
            let result = result.trim();
            if name.is_empty() || !["ok", "FAILED", "ignored"].contains(&result) {
                return None;
            }
            Some(TestLine {
                name: name.trim().to_string(),
                result: result.to_string(),
            })
        })
        .collect()
}

/// The first lines that say why a build failed, for the report note.
fn first_errors(text: &str) -> String {
    let picked: Vec<&str> = text
        .lines()
        .filter(|l| {
            let t = l.trim();
            t.starts_with("error")
                || t.starts_with("could not compile")
                || t.starts_with("warning: unused")
        })
        .take(4)
        .collect();
    if picked.is_empty() {
        text.lines().rev().take(4).collect::<Vec<_>>().join(" | ")
    } else {
        picked.join(" | ")
    }
}

/// The result of one named test against the run that was asked for it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TestOutcome {
    Passed,
    Failed,
    /// Reported ignored: it did not run.
    Ignored,
    /// Not in the run's output at all: the name did not match a test.
    NotFound,
}

/// Matches each named test to its line in the run (a name matches when the
/// full test name is it or ends with `::<name>`).
pub fn outcomes(names: &[String], run: &GroupRun) -> Vec<(String, TestOutcome)> {
    names
        .iter()
        .map(|name| {
            let outcome = run
                .lines
                .iter()
                .find(|l| l.name == *name || l.name.ends_with(&format!("::{name}")))
                .map(|l| match l.result.as_str() {
                    "ok" => TestOutcome::Passed,
                    "FAILED" => TestOutcome::Failed,
                    _ => TestOutcome::Ignored,
                })
                .unwrap_or(TestOutcome::NotFound);
            (name.clone(), outcome)
        })
        .collect()
}

/// The module path prefix a named test carries when the file is a module of
/// its test target (used only for reporting).
pub fn full_name(file: &str, name: &str) -> String {
    match rustsrc::module_path(file) {
        Some(m) => format!("{m}::{name}"),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_from_file_paths() {
        assert_eq!(
            target_of("crates/post/tests/mach4_feed_decimals.rs"),
            Some((
                "crates/post".to_string(),
                Target::Test("mach4_feed_decimals".to_string())
            ))
        );
        assert_eq!(
            target_of("crates/post/tests/script_cycles/bore_cycle.rs"),
            Some((
                "crates/post".to_string(),
                Target::Test("script_cycles".to_string())
            ))
        );
        assert_eq!(
            target_of("xtask/tests/docs_images.rs").map(|t| t.1),
            Some(Target::Test("docs_images".to_string()))
        );
        assert_eq!(
            target_of("crates/sim/src/verify/reach_tests.rs"),
            Some(("crates/sim".to_string(), Target::Lib))
        );
        assert_eq!(target_of("docs/x/tests/y.rs"), None, "only package roots");
    }

    #[test]
    fn parses_test_result_lines() {
        let text = "\
running 2 tests
test bore_cycle::one ... ok
test bore_cycle::two ... FAILED
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 122 filtered out
error: test failed
";
        let lines = parse_test_lines(text);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].result, "ok");
        assert_eq!(lines[1].result, "FAILED");
    }

    #[test]
    fn outcomes_match_by_suffix() {
        let run = GroupRun {
            ran: true,
            lines: vec![
                TestLine {
                    name: "mod::a".to_string(),
                    result: "ok".to_string(),
                },
                TestLine {
                    name: "b".to_string(),
                    result: "FAILED".to_string(),
                },
                TestLine {
                    name: "c".to_string(),
                    result: "ignored".to_string(),
                },
            ],
            build_error: None,
            seconds: 0,
        };
        let names: Vec<String> = ["a", "b", "c", "d"].map(String::from).to_vec();
        let got = outcomes(&names, &run);
        assert_eq!(got[0].1, TestOutcome::Passed);
        assert_eq!(got[1].1, TestOutcome::Failed);
        assert_eq!(got[2].1, TestOutcome::Ignored);
        assert_eq!(got[3].1, TestOutcome::NotFound);
    }

    #[test]
    fn package_name_reads_the_package_section() {
        let dir = std::env::temp_dir().join(format!("pin-cargo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("crates/x")).unwrap();
        std::fs::write(
            dir.join("crates/x/Cargo.toml"),
            "[package]\nname = \"camcraft-x\"\nversion = \"0.1.0\"\n\n[dependencies]\nname-not = 1\n",
        )
        .unwrap();
        assert_eq!(package_name(&dir, "crates/x").unwrap(), "camcraft-x");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
