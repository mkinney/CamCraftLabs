//! Maps a test file to its cargo test target and runs it in the scratch
//! checkout. Only `cargo test` is run, never a build of CamCraft itself beyond
//! what that needs; the source clone is never written to. Original design; no
//! outside source.

use std::path::Path;
use std::process::Command;

use crate::{git, rustsrc};

/// The cap on one cargo run when the caller gives none (`--timeout`; 0 lifts).
pub const RUN_TIMEOUT_SECS: u64 = 1800;

/// Which cargo test target a file belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// `cargo test -p <pkg> --test <name>`
    Test(String),
    /// `cargo test -p <pkg> --lib` (a unit-test module in src/)
    Lib,
    /// `cargo test -p <pkg> --tests`: every test target of the package (a
    /// shared test module, `tests/common/mod.rs`, is no target of its own)
    Tests,
}

impl Target {
    /// The words shown in a report.
    pub fn show(&self) -> String {
        match self {
            Target::Test(t) => format!("--test {t}"),
            Target::Lib => "--lib".to_string(),
            Target::Tests => "--tests".to_string(),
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

/// The target a changed test file runs on. A file under `tests/<dir>/` whose
/// `<dir>` has no `main.rs` at the head commit is a shared module (the
/// `tests/common/mod.rs` layout), not a target of its own: every test target
/// of the package runs instead (`--tests`), the helper-only case that runs
/// the whole target. A top-level `tests/<file>.rs` and a target's own `main.rs`
/// keep their target.
pub fn run_target(
    scratch: &Path,
    head: &str,
    pkg_dir: &str,
    file: &str,
    target: Target,
) -> Result<Target, String> {
    let Target::Test(name) = &target else {
        return Ok(target);
    };
    let segs: Vec<&str> = file.split('/').collect();
    let Some(i) = segs.iter().position(|s| *s == "tests") else {
        return Ok(target);
    };
    if segs.len() == i + 2 {
        return Ok(target); // tests/<file>.rs is a target of its own
    }
    let root = format!("{pkg_dir}/tests/{name}/main.rs");
    if git::has_path(scratch, head, &root) {
        return Ok(target);
    }
    Ok(Target::Tests)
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
    /// True when the failure is a compilation error of the test code, not a
    /// cargo misuse ("no test target named X") or a run killed at the
    /// timeout: only that is "does not compile" (PIN-03), the rest is a look.
    pub compile_error: bool,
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
    timeout: Option<u64>,
) -> GroupRun {
    let start = std::time::Instant::now();
    // The libtest filter: a target's own tests carry the layout's module
    // path; a lib (and shared-module) run filters on the bare function name,
    // which a `#[path]` module keeps a substring of. `outcomes` places lines.
    let filters: Vec<&str> = match target {
        Target::Test(_) => names.iter().map(String::as_str).collect(),
        _ => names
            .iter()
            .map(|n| n.rsplit("::").next().unwrap_or(n))
            .collect(),
    };
    let mut cmd = Command::new("cargo");
    cmd.current_dir(scratch)
        .arg("test")
        .arg("-p")
        .arg(pkg)
        .args(match target {
            Target::Test(t) => vec!["--test", t],
            Target::Lib => vec!["--lib"],
            Target::Tests => vec!["--tests"],
        })
        .arg("--")
        .args(filters);
    cmd.env("CARGO_TARGET_DIR", target_dir);
    if let Some(j) = jobs {
        cmd.env("CARGO_BUILD_JOBS", j.to_string());
    }
    let mut child = match cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return GroupRun {
                ran: false,
                lines: Vec::new(),
                build_error: Some(format!("cargo: {e}")),
                compile_error: false,
                seconds: start.elapsed().as_secs(),
            };
        }
    };
    // The pipes are drained on threads while the run is waited for (no pipe
    // deadlock); past the timeout the run is killed, output kept.
    let (tx, rx) = std::sync::mpsc::channel();
    if let Some(pipe) = child.stdout.take() {
        drain(pipe, tx.clone());
    }
    if let Some(pipe) = child.stderr.take() {
        drain(pipe, tx.clone());
    }
    drop(tx);
    let cap = timeout.unwrap_or(RUN_TIMEOUT_SECS);
    let timed_out = loop {
        match child.try_wait() {
            Ok(Some(_)) => break false,
            Ok(None) if cap > 0 && start.elapsed().as_secs() >= cap => {
                let _ = child.kill();
                break true;
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(e) => {
                let _ = child.kill();
                return GroupRun {
                    ran: false,
                    lines: Vec::new(),
                    build_error: Some(format!("cargo: {e}")),
                    compile_error: false,
                    seconds: start.elapsed().as_secs(),
                };
            }
        }
    };
    let _ = child.wait();
    // The drain threads finish when the pipes close; a killed run can leave a
    // pipe open, so the wait is bounded and the partial output is kept.
    let mut texts: Vec<String> = Vec::new();
    let grace = std::time::Instant::now();
    while texts.len() < 2 && grace.elapsed() < std::time::Duration::from_secs(5) {
        match rx.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(text) => texts.push(text),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let mut text = texts.join("\n");
    if timed_out {
        text.push_str(&format!(
            "\ncargo test was killed after {cap}s (the timeout cap): a test may hang on the base commit\n"
        ));
    }
    let lines = parse_test_lines(&text);
    let ran = text
        .lines()
        .any(|l| l.starts_with("running ") || l.starts_with("test result:"));
    let (build_error, compile_error) = if timed_out {
        (
            Some(format!(
                "cargo test was killed after {cap}s (the timeout cap): a test may hang on the base commit"
            )),
            false,
        )
    } else if lines.is_empty() && !ran {
        (Some(first_errors(&text)), looks_compiled(&text))
    } else {
        (None, false)
    };
    GroupRun {
        ran,
        lines,
        build_error,
        compile_error,
        seconds: start.elapsed().as_secs(),
    }
}

/// True when the text carries a compilation error of the test code (rustc's
/// `error[..]` lines or cargo's "could not compile"): a cargo misuse, a
/// manifest error or a killed run is not one.
fn looks_compiled(text: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim();
        t.starts_with("error[") || t.contains("could not compile")
    })
}

/// Reads a pipe to the end on its own thread, so a full pipe cannot deadlock.
fn drain<T>(mut pipe: T, tx: std::sync::mpsc::Sender<String>)
where
    T: std::io::Read + Send + 'static,
{
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::Read::read_to_string(&mut pipe, &mut text);
        let _ = tx.send(text);
    });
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

/// Matches each named test to its line in the run: its full name, exactly;
/// and when no line carries that name, the unique line ending with the test
/// function's own name (a `#[path]` module can make the layout's path wrong).
/// The first of several candidates is never taken — that was the B1 false
/// not-pin. A name with no or several candidates is NotFound: a human look.
pub fn outcomes(names: &[String], run: &GroupRun) -> Vec<(String, TestOutcome)> {
    names
        .iter()
        .map(|name| {
            let outcome = match_line(name, &run.lines)
                .map(|line| match line.result.as_str() {
                    "ok" => TestOutcome::Passed,
                    "FAILED" => TestOutcome::Failed,
                    _ => TestOutcome::Ignored,
                })
                .unwrap_or(TestOutcome::NotFound);
            (name.clone(), outcome)
        })
        .collect()
}

/// The run line of a named test: the line whose name is it (one only), else —
/// when none carries it — the unique line ending with the function's own name.
fn match_line<'a>(name: &str, lines: &'a [TestLine]) -> Option<&'a TestLine> {
    let exact: Vec<&TestLine> = lines.iter().filter(|l| l.name == name).collect();
    if exact.len() > 1 {
        return None;
    }
    if let [one] = exact.as_slice() {
        return Some(one);
    }
    // No exact line: the function name is the last segment of the named
    // test's full name. A bare name has no such segment to try.
    let (_, func) = name.rsplit_once("::")?;
    let suffix = format!("::{func}");
    let mut found: Option<&TestLine> = None;
    for line in lines {
        if line.name.ends_with(&suffix) {
            if found.is_some() {
                return None; // two candidates: ambiguous, a human look
            }
            found = Some(line);
        }
    }
    found
}

/// The full name a named test carries: its module path prefix (the test
/// binary's own name for it) plus the function name. A file that is its
/// target's root carries the bare name.
pub fn full_name(file: &str, name: &str) -> String {
    match rustsrc::module_path(file) {
        Some(m) => format!("{m}::{name}"),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod cargo_tests;
