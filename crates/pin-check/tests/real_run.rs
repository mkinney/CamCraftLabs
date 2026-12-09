//! End-to-end tests that really run cargo on a fixture repository
//! (CamCraftLabs#115): the PIN-01 to PIN-03 results, two `src/` test modules
//! sharing a test name (B1: the match must land on the altered module; a new
//! or renamed module is never matched to another one), a
//! `#[path]` module (the #4846 shape), a shared helper under `tests/common/`
//! (S1: it is no target, so every test target of the package runs), a shared
//! module and a target file in one PR (N4: the package runs once), and the
//! timeout stop — the hung run killed, its whole process group included
//! (SF2). The `--no-run` plumbing is tested in `cli.rs`; these tests pin the
//! core, which no test ran before. The fixture repositories live in
//! `common/`. Original design; no outside source.

#[path = "common/mod.rs"]
mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{
    fixture_dup_names, fixture_flip, fixture_new_api, fixture_pin02, fixture_shared_and_target,
    fixture_shared_helper, run_bin, temp,
};

/// The plain crate root and the one whose test module is declared with a
/// `#[path]` attribute (the #4846 shape): `VALUE` stands for the flipped one.
const PLAIN_LIB: &str = "pub fn value() -> i32 { VALUE }\n";
const PATH_LIB: &str =
    "pub fn value() -> i32 { VALUE }\n#[cfg(test)]\n#[path = \"side_tests.rs\"]\nmod side;\n";

/// The `pin-check run` arguments of the fixture: PR #7, with its own out,
/// scratch and target dir under `base_dir`, plus any extra flags.
fn run_args(base_dir: &Path, extra: &[&str]) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "run".to_string(),
        "--camcraft".to_string(),
        base_dir.join("source").display().to_string(),
        "--pr".to_string(),
        "7".to_string(),
    ];
    args.extend(extra.iter().map(|s| s.to_string()));
    args.extend([
        "--out".to_string(),
        base_dir.join("out").display().to_string(),
        "--scratch".to_string(),
        base_dir.join("scratch").display().to_string(),
        "--target-dir".to_string(),
        base_dir.join("target").display().to_string(),
    ]);
    args
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// Runs `pin-check run` on the fixture and returns the parsed `result.json`
/// of PR #7. The check must exit 0: it ran, whatever it concluded.
fn check(base_dir: &Path) -> serde_json::Value {
    let (ok, stdout, stderr) = run_bin(&strs(&run_args(base_dir, &[])), None);
    assert!(ok, "stdout: {stdout}\nstderr: {stderr}");
    read_json(&base_dir.join("out").join("7").join("result.json"), &stderr)
}

/// The finding of PR #7, parsed.
fn finding(base_dir: &Path) -> serde_json::Value {
    read_json(
        &base_dir.join("out").join("7").join("findings.json"),
        "findings.json",
    )
}

fn read_json(path: &Path, what: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{what} missing at {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{what} json: {e}"))
}

fn setup(name: &str, fixture: fn(&Path)) -> PathBuf {
    let base_dir = temp(name);
    let source = base_dir.join("source");
    std::fs::create_dir_all(&source).unwrap();
    fixture(&source);
    base_dir
}

#[test]
fn pin01_a_changed_test_fails_on_the_parent() {
    let base_dir = setup("pin01", |r| {
        fixture_flip(r, PLAIN_LIB, "crates/demo/tests/pin.rs", "demo_pkg")
    });
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "fails-on-parent");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups[0]["target"], "--test pin");
    let tests = groups[0]["tests"].as_array().unwrap();
    assert_eq!(tests[0][0], "pins_the_fix");
    assert_eq!(tests[0][1], "FAILED");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-01");
    assert_eq!(f["findings"][0]["severity"], "note");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn pin02_a_new_test_that_passes_on_the_parent_is_costly() {
    let base_dir = setup("pin02", fixture_pin02);
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "passes-on-parent");
    let groups = json["groups"].as_array().unwrap();
    let tests = groups[0]["tests"].as_array().unwrap();
    assert_eq!(tests[0][0], "new_test");
    assert_eq!(tests[0][1], "ok");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-02");
    assert_eq!(f["findings"][0]["severity"], "costly");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn pin03_a_test_that_calls_a_new_api_does_not_compile_on_the_parent() {
    let base_dir = setup("pin03", fixture_new_api);
    let json = check(&base_dir);
    // The fix adds `new_api` and the test calls it: on the base the test file
    // does not compile — a human look (PIN-03), not a fail and not a cargo
    // misuse. Before the SF1 fixture this path had no real-run test: seeding
    // the compile-detection fault left every test green.
    assert_eq!(json["outcome"], "does-not-compile");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["target"], "--test pin");
    assert_eq!(groups[0]["verdict"], "does-not-compile");
    let tests = groups[0]["tests"].as_array().unwrap();
    assert_eq!(tests[0][0], "uses_new_api");
    assert_eq!(tests[0][1], "not-run");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-03");
    assert_eq!(f["findings"][0]["severity"], "note");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn b1_a_lib_test_is_matched_to_its_own_module() {
    let base_dir = setup("dup-names", fixture_dup_names);
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "fails-on-parent");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups[0]["target"], "--lib");
    let tests = groups[0]["tests"].as_array().unwrap();
    // The named test carries the module path of the module the fix altered,
    // not the bare name that matched the wrong module's line before.
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0][0], "b_tests::same");
    assert_eq!(tests[0][1], "FAILED");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-01");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn b1_a_path_module_test_is_still_matched() {
    // The #4846 shape: the module is declared `#[path = "side_tests.rs"] mod
    // side;`, so the layout's path (`side_tests::…`) is no line; the real
    // module is `side`. The lib run filters on the function name and the
    // unique line ending with it is the test: found, not not-found.
    let base_dir = setup("path-module", |r| {
        fixture_flip(r, PATH_LIB, "crates/demo/src/side_tests.rs", "crate")
    });
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "fails-on-parent");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups[0]["target"], "--lib");
    let tests = groups[0]["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0][0], "side_tests::pins_the_fix");
    assert_eq!(tests[0][1], "FAILED");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-01");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn b1_a_new_module_test_is_not_matched_to_another_module() {
    // Final review B1: the PR adds `src/b_tests.rs`, which the base does not
    // compile. The only `::same` line is `a_tests::same` (ok); before the fix
    // the suffix fallback took it and reported a false PIN-02.
    let base_dir = setup("new-module-dup", |r| common::fixture_new_module(r, "same"));
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "needs-look");
    let tests = json["groups"][0]["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0][0], "b_tests::same");
    assert_eq!(tests[0][1], "not-found");
    let _ = std::fs::remove_dir_all(&base_dir);
    // Control: the same fixture with a unique name gives the same answer.
    let base_dir = setup("new-module-unique", |r| {
        common::fixture_new_module(r, "pins_new")
    });
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "needs-look");
    assert_eq!(json["groups"][0]["tests"][0][1], "not-found");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn b1_a_renamed_module_test_is_not_matched_to_the_old_module() {
    // Delta review B1: the PR renames `src/a_tests.rs` to `src/b_tests.rs`.
    // The base compiles only the old module, so the only `::same` line is
    // `a_tests::same` (ok, the old body); before the fix the rename counted as
    // "on the base", the suffix fallback took that line and gave a false
    // PIN-02.
    let base_dir = setup("renamed-module", common::fixture_renamed_module);
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "needs-look");
    let tests = json["groups"][0]["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0][0], "b_tests::same");
    assert_eq!(tests[0][1], "not-found");
    // The fixture is a coherent fix: the head passes.
    let head = Command::new("cargo")
        .current_dir(base_dir.join("source"))
        .args(["test", "-p", "demo-pkg"])
        .output()
        .unwrap_or_else(|e| panic!("cargo test on the head: {e}"));
    assert!(head.status.success(), "the head must pass");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn s1_a_shared_helper_runs_the_whole_package() {
    let base_dir = setup("shared-helper", fixture_shared_helper);
    let json = check(&base_dir);
    // The helper-only change names no test: every test target of the package
    // runs, and the test that uses the helper fails on the base.
    assert_eq!(json["outcome"], "fails-on-parent");
    assert_eq!(json["ran_all"], true);
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups[0]["target"], "--tests");
    let tests = groups[0]["tests"].as_array().unwrap();
    // The name is the one the test binary printed: module-qualified.
    assert_eq!(tests[0][0], "uses::uses_helper");
    assert_eq!(tests[0][1], "FAILED");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-01");
    // The fixture is a coherent fix (review N2): on the head — the fixture
    // repository's own checkout, at the merge commit — every test passes, so
    // the failure above is the base's, not a test that fails everywhere.
    let head = Command::new("cargo")
        .current_dir(base_dir.join("source"))
        .args(["test", "-p", "demo-pkg"])
        .output()
        .unwrap_or_else(|e| panic!("cargo test on the head: {e}"));
    assert!(
        head.status.success(),
        "the head must pass: {}",
        String::from_utf8_lossy(&head.stderr)
    );
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn n4_a_shared_module_and_a_target_file_run_the_package_once() {
    let base_dir = setup("shared-and-target", fixture_shared_and_target);
    let json = check(&base_dir);
    assert_eq!(json["outcome"], "fails-on-parent");
    assert_eq!(json["ran_all"], true);
    let groups = json["groups"].as_array().unwrap();
    // One group only: the `--tests` run covers the target file's test too.
    // Before the fix a `--test val` group ran the same test a second time
    // and the count named it twice (review N4).
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["target"], "--tests");
    let tests = groups[0]["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1);
    assert_eq!(tests[0][0], "uses::uses_helper");
    assert_eq!(tests[0][1], "FAILED");
    let f = finding(&base_dir);
    assert_eq!(f["findings"][0]["rule_id"], "PIN-01");
    let what = f["findings"][0]["what"].as_str().unwrap();
    assert!(
        what.contains("of 1 tests of the changed targets"),
        "what: {what}"
    );
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[cfg(unix)]
#[test]
fn a_hung_run_is_killed_at_the_timeout() {
    let base_dir = setup("timeout", |r| {
        fixture_flip(r, PLAIN_LIB, "crates/demo/tests/pin.rs", "demo_pkg")
    });
    // A fake `cargo` that hangs (`exec sleep` keeps it one process, so the
    // kill leaves no orphan): the run must be killed at the cap and reported
    // as a human look, not as a compile failure.
    let fake = base_dir.join("fakebin");
    std::fs::create_dir_all(&fake).unwrap();
    let cargo = fake.join("cargo");
    std::fs::write(&cargo, "#!/bin/sh\nexec sleep 3600\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (ok, stdout, stderr) = run_bin(
        &strs(&run_args(&base_dir, &["--timeout", "1"])),
        Some(&fake),
    );
    assert!(ok, "stdout: {stdout}\nstderr: {stderr}");
    let json = read_json(&base_dir.join("out").join("7").join("result.json"), &stderr);
    assert_eq!(json["outcome"], "needs-look");
    let note = json["groups"][0]["note"].as_str().unwrap();
    assert!(note.contains("killed after 1s"), "note: {note}");
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[cfg(unix)]
#[test]
fn a_hung_run_stops_its_whole_process_group() {
    let base_dir = setup("timeout-group", |r| {
        fixture_flip(r, PLAIN_LIB, "crates/demo/tests/pin.rs", "demo_pkg")
    });
    // A fake `cargo` that hangs and leaves a child behind (`sleep &`, the
    // shape of a hung test binary a real cargo leaves): the run must stop the
    // whole process group, the child included (review SF2 — before the fix
    // the child survived the kill, kept the pipes open, and ran on).
    let fake = base_dir.join("fakebin");
    std::fs::create_dir_all(&fake).unwrap();
    let cargo = fake.join("cargo");
    let child_pid_file = base_dir.join("child.pid");
    std::fs::write(
        &cargo,
        format!(
            "#!/bin/sh\nsleep 60 &\necho $! > \"{}\"\nwait\n",
            child_pid_file.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&cargo, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (ok, stdout, stderr) = run_bin(
        &strs(&run_args(&base_dir, &["--timeout", "1"])),
        Some(&fake),
    );
    assert!(ok, "stdout: {stdout}\nstderr: {stderr}");
    let json = read_json(&base_dir.join("out").join("7").join("result.json"), &stderr);
    assert_eq!(json["outcome"], "needs-look");
    // The child is gone when the run ends: the group stop took it with the
    // cargo process.
    let child_pid = std::fs::read_to_string(&child_pid_file)
        .unwrap_or_else(|e| panic!("child.pid missing: {e}"))
        .trim()
        .to_string();
    let mut gone = false;
    for _ in 0..40 {
        let dead = Command::new("sh")
            .arg("-c")
            .arg(format!("kill -0 {child_pid} 2>/dev/null"))
            .status()
            .map(|s| !s.success())
            .unwrap_or(true);
        if dead {
            gone = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        gone,
        "the hung child (pid {child_pid}) survived the timeout stop"
    );
    let _ = std::fs::remove_dir_all(&base_dir);
}
