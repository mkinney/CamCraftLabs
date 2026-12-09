//! End-to-end test of the pin-check command against a small fixture
//! repository: a merge commit of a "fix" PR, checked with --no-run so no
//! cargo build is needed. Original design; no outside source.

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap_or(dir)).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository with one merged "fix" PR (#7): the fix branch adds a test
/// function; main carries a merge commit with CamCraft's subject shape.
fn fixture(root: &Path) {
    git(root, &["init", "-q", "-b", "main", root.to_str().unwrap()]);
    git(root, &["config", "user.email", "t@example.com"]);
    git(root, &["config", "user.name", "t"]);
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/demo\"]\n",
    );
    write(
        root,
        "crates/demo/Cargo.toml",
        "[package]\nname = \"demo-pkg\"\nversion = \"0.1.0\"\n",
    );
    write(root, "crates/demo/tests/thing/main.rs", "mod a;\n");
    write(
        root,
        "crates/demo/tests/thing/a.rs",
        "#[test]\nfn existing_test() {\n    assert!(true);\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/tests/thing/a.rs",
        "#[test]\nfn existing_test() {\n    assert!(true);\n}\n\n#[test]\nfn pins_the_fix() {\n    assert!(true);\n}\n",
    );
    // The target root changes too, but carries no test of its own: it must
    // still be applied, or the new test would not compile into the target.
    write(
        root,
        "crates/demo/tests/thing/main.rs",
        "mod a;\n// the root carries the mod declaration only\n",
    );
    git(root, &["commit", "-qam", "fix: add the pinning test"]);
    let fix_head = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    write(root, "crates/demo/src_note.txt", "unrelated change\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "chore: unrelated"]);
    git(
        root,
        &[
            "merge",
            "-q",
            "--no-ff",
            "fix",
            "-m",
            "Merge pull request #7 from x/fix",
        ],
    );
    let _ = fix_head;
}

fn run_bin(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_pin-check"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("pin-check {args:?}: {e}"));
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("pin-check-e2e-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn run_no_run_resolves_the_pr_and_names_the_test() {
    let base_dir = temp("run");
    let source = base_dir.join("source");
    std::fs::create_dir_all(&source).unwrap();
    fixture(&source);
    let out = base_dir.join("out");
    let scratch = base_dir.join("scratch");
    let target_dir = base_dir.join("target");
    let (ok, stdout, stderr) = run_bin(&[
        "run",
        "--camcraft",
        source.to_str().unwrap(),
        "--pr",
        "7",
        "--no-run",
        "--out",
        out.to_str().unwrap(),
        "--scratch",
        scratch.to_str().unwrap(),
        "--target-dir",
        target_dir.to_str().unwrap(),
    ]);
    assert!(ok, "stdout: {stdout}\nstderr: {stderr}");
    let result_path = out.join("7").join("result.json");
    assert!(result_path.exists(), "result.json missing: {stderr}");
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&result_path).unwrap()).unwrap();
    assert_eq!(json["pr"], 7);
    assert_eq!(json["outcome"], "not-run");
    assert_eq!(json["head"], git(&source, &["rev-parse", "fix"]));
    // The base is the fork point of the PR (the fix commit's parent, since
    // main moved on after the branch), and the head is the fix branch.
    let base = json["base"].as_str().unwrap();
    assert_eq!(git(&source, &["rev-parse", "fix^"]), base);
    assert_ne!(base, git(&source, &["rev-parse", "main"]));
    let files = json["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f == "crates/demo/tests/thing/a.rs"));
    assert!(files.iter().any(|f| f == "crates/demo/tests/thing/main.rs"));
    let tests = json["groups"][0]["tests"].as_array().unwrap();
    assert!(
        tests
            .iter()
            .any(|t| t[0] == "a::pins_the_fix" && t[1] == "not-run")
    );
    // A --no-run plan has no finding.
    assert!(!out.join("7").join("findings.json").exists());
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn unknown_pr_fails_with_a_clear_message() {
    let base_dir = temp("unknown");
    let source = base_dir.join("source");
    std::fs::create_dir_all(&source).unwrap();
    fixture(&source);
    let out = base_dir.join("out");
    let (ok, _stdout, stderr) = run_bin(&[
        "run",
        "--camcraft",
        source.to_str().unwrap(),
        "--pr",
        "99",
        "--no-run",
        "--out",
        out.to_str().unwrap(),
        "--scratch",
        base_dir.join("scratch").to_str().unwrap(),
        "--target-dir",
        base_dir.join("target").to_str().unwrap(),
    ]);
    assert!(!ok);
    assert!(
        stderr.contains("Merge pull request #99"),
        "stderr: {stderr}"
    );
    let _ = std::fs::remove_dir_all(&base_dir);
}

#[test]
fn replay_writes_the_table() {
    let base_dir = temp("replay");
    let source = base_dir.join("source");
    std::fs::create_dir_all(&source).unwrap();
    fixture(&source);
    let list = base_dir.join("list.txt");
    std::fs::write(&list, "# the set\n7\n").unwrap();
    let out = base_dir.join("out");
    let (ok, _stdout, stderr) = run_bin(&[
        "replay",
        "--camcraft",
        source.to_str().unwrap(),
        "--list",
        list.to_str().unwrap(),
        "--no-run",
        "--out",
        out.to_str().unwrap(),
        "--scratch",
        base_dir.join("scratch").to_str().unwrap(),
        "--target-dir",
        base_dir.join("target").to_str().unwrap(),
    ]);
    assert!(ok, "stderr: {stderr}");
    let table = std::fs::read_to_string(out.join("replay.md")).unwrap();
    assert!(table.contains("| #7 |"));
    assert!(table.contains("not run"));
    let _ = std::fs::remove_dir_all(&base_dir);
}
