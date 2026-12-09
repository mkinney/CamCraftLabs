//! The fixture repositories of the real-run tests (CamCraftLabs#115): a tiny
//! workspace package, a merged "fix" PR (#7) with CamCraft's merge subject
//! shape, and the git helpers that build them. A shared module, not a cargo
//! test target: `tests/common/` has no `main.rs` (the layout S1 handles).
//! Original design; no outside source.

use std::path::{Path, PathBuf};
use std::process::Command;

pub fn git(dir: &Path, args: &[&str]) -> String {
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

pub fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap_or(dir)).unwrap();
    std::fs::write(path, text).unwrap();
}

pub fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pin-check-real-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn run_bin(args: &[&str], fake_cargo: Option<&Path>) -> (bool, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pin-check"));
    cmd.args(args);
    if let Some(dir) = fake_cargo {
        let path = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{}:{path}", dir.display()));
    }
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("pin-check {args:?}: {e}"));
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The workspace and package manifests every fixture shares.
pub fn init_repo(root: &Path) {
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
}

/// Moves main on an unrelated commit and merges `fix` into it with CamCraft's
/// merge subject shape, so the lookup finds PR #7.
pub fn merge_pr7(root: &Path) {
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
}

fn test_body(prefix: &str, value: u32) -> String {
    format!("#[test]\nfn pins_the_fix() {{\n    assert_eq!({prefix}::value(), {value});\n}}\n")
}

/// A merged "fix" PR (#7): the fix flips the product value and the test that
/// asserts it. On the base the head test fails: fails on the parent (PIN-01).
/// `lib_src` is the crate root (its `VALUE` stands for the flipped value),
/// `test_rel` the test file the fix alters, `prefix` how the test names the
/// crate (`demo_pkg` for an integration file, `crate` for a `src/` module).
pub fn fixture_flip(root: &Path, lib_src: &str, test_rel: &str, prefix: &str) {
    init_repo(root);
    write(
        root,
        "crates/demo/src/lib.rs",
        &lib_src.replace("VALUE", "1"),
    );
    write(root, test_rel, &test_body(prefix, 1));
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/src/lib.rs",
        &lib_src.replace("VALUE", "2"),
    );
    write(root, test_rel, &test_body(prefix, 2));
    git(
        root,
        &["commit", "-qam", "fix: flip the value and the test"],
    );
    merge_pr7(root);
}

/// A merged "fix" PR (#7): the fix adds a test the base also passes: passes
/// on the parent (PIN-02, costly).
pub fn fixture_pin02(root: &Path) {
    init_repo(root);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 1 }\n",
    );
    write(
        root,
        "crates/demo/tests/pin.rs",
        "#[test]\nfn existing_test() {\n    assert_eq!(demo_pkg::value(), 1);\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/tests/pin.rs",
        "#[test]\nfn existing_test() {\n    assert_eq!(demo_pkg::value(), 1);\n}\n\n#[test]\nfn new_test() {\n    assert!(true);\n}\n",
    );
    git(root, &["commit", "-qam", "fix: add a test the base passes"]);
    merge_pr7(root);
}

/// A merged "fix" PR (#7) whose two `src/` test modules both hold a test
/// named `same` (B1): the fix alters only `b_tests::same`, which fails on the
/// base, while the untouched `a_tests::same` passes. The old suffix match
/// took the first line ending in `::same` and could report the pinning test
/// as not pinning.
pub fn fixture_dup_names(root: &Path) {
    init_repo(root);
    let lib =
        "pub fn value() -> i32 { VALUE }\n#[cfg(test)]\nmod a_tests;\n#[cfg(test)]\nmod b_tests;\n";
    write(root, "crates/demo/src/lib.rs", &lib.replace("VALUE", "1"));
    write(
        root,
        "crates/demo/src/a_tests.rs",
        "#[test]\nfn same() {\n    assert_eq!(crate::value(), 1);\n}\n",
    );
    write(
        root,
        "crates/demo/src/b_tests.rs",
        "#[test]\nfn same() {\n    assert_eq!(crate::value(), 1);\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(root, "crates/demo/src/lib.rs", &lib.replace("VALUE", "2"));
    write(
        root,
        "crates/demo/src/b_tests.rs",
        "#[test]\nfn same() {\n    assert_eq!(crate::value(), 2);\n}\n",
    );
    git(
        root,
        &[
            "commit",
            "-qam",
            "fix: flip the value and one module's test",
        ],
    );
    merge_pr7(root);
}

/// A merged "fix" PR (#7) that adds a new `src/` test module (final review
/// B1): the base has `a_tests::same` (passes everywhere); the fix flips the
/// value, adds `mod b_tests;` to `lib.rs` and a new `b_tests.rs` whose `same`
/// asserts the new value. `lib.rs` is not a test file, so on the base
/// `b_tests` is not compiled: the only `::same` line is `a_tests::same`.
/// `test_fn` names the new test (`same` collides, any other does not).
pub fn fixture_new_module(root: &Path, test_fn: &str) {
    init_repo(root);
    let lib = "pub fn value() -> i32 { VALUE }\n#[cfg(test)]\nmod a_tests;\n";
    write(root, "crates/demo/src/lib.rs", &lib.replace("VALUE", "1"));
    write(
        root,
        "crates/demo/src/a_tests.rs",
        "#[test]\nfn same() {\n    assert!(crate::value() > 0);\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    let lib_fix = format!("{}#[cfg(test)]\nmod b_tests;\n", lib.replace("VALUE", "2"));
    write(root, "crates/demo/src/lib.rs", &lib_fix);
    write(
        root,
        "crates/demo/src/b_tests.rs",
        &format!("#[test]\nfn {test_fn}() {{\n    assert_eq!(crate::value(), 2);\n}}\n"),
    );
    git(root, &["add", "."]);
    git(
        root,
        &["commit", "-qm", "fix: flip the value, add a test module"],
    );
    merge_pr7(root);
}

/// A merged "fix" PR (#7) that renames a `src/` test module (delta review
/// B1): `a_tests.rs` (four unchanged tests, so `git diff -M` sees a rename,
/// and `same`) moves to `b_tests.rs`, `lib.rs` follows, and `same` asserts the
/// flipped value. `lib.rs` is not applied, so the base compiles only the old
/// `a_tests`: its `same` must not stand in for `b_tests::same`.
pub fn fixture_renamed_module(root: &Path) {
    init_repo(root);
    let lib = "pub fn value() -> i32 { VALUE }\n#[cfg(test)]\nmod MODNAME;\n";
    let keep: String = (1..=4)
        .map(|i| format!("#[test]\nfn keep_{i}() {{\n    assert!(crate::value() > 0);\n}}\n\n"))
        .collect();
    let lib_at = |v: &str, m: &str| lib.replace("VALUE", v).replace("MODNAME", m);
    let (a, b) = ("crates/demo/src/a_tests.rs", "crates/demo/src/b_tests.rs");
    write(root, "crates/demo/src/lib.rs", &lib_at("1", "a_tests"));
    let same_old = "#[test]\nfn same() {\n    assert!(crate::value() > 0);\n}\n";
    write(root, a, &format!("{keep}{same_old}"));
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    git(root, &["mv", a, b]);
    write(root, "crates/demo/src/lib.rs", &lib_at("2", "b_tests"));
    let same_new = "#[test]\nfn same() {\n    assert_eq!(crate::value(), 2);\n}\n";
    write(root, b, &format!("{keep}{same_new}"));
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "fix: rename the module"]);
    merge_pr7(root);
}

/// A merged "fix" PR (#7) that changes only a shared helper under
/// `tests/common/` (S1): there is no `common` target, so every test target of
/// the package runs and the test using the helper fails on the base. Before
/// the fix this was reported as "does not compile" (PIN-03) because no test
/// target named `common` exists. The fix is coherent (review N2): it flips
/// the product value and the helper that mirrors it, and the test asserts the
/// two are equal — so the head passes and only the base fails.
pub fn fixture_shared_helper(root: &Path) {
    init_repo(root);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 1 }\n",
    );
    write(
        root,
        "crates/demo/tests/common/mod.rs",
        "pub fn helper() -> i32 { 1 }\n",
    );
    write(
        root,
        "crates/demo/tests/val/main.rs",
        "#[path = \"../common/mod.rs\"]\nmod common;\nmod uses;\n",
    );
    write(
        root,
        "crates/demo/tests/val/uses.rs",
        "#[test]\nfn uses_helper() {\n    assert_eq!(crate::common::helper(), demo_pkg::value());\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 2 }\n",
    );
    write(
        root,
        "crates/demo/tests/common/mod.rs",
        "pub fn helper() -> i32 { 2 }\n",
    );
    git(
        root,
        &["commit", "-qam", "fix: the helper follows the new value"],
    );
    merge_pr7(root);
}

/// A merged "fix" PR (#7) whose new test calls an API the fix adds: on the
/// base the test file does not compile, so the check reports it for a human
/// look (PIN-03) — not a fail, and not a cargo misuse either (SF1: no earlier
/// fixture failed to compile on the base, so the real compile-failure path
/// was never run end to end).
pub fn fixture_new_api(root: &Path) {
    init_repo(root);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 1 }\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 1 }\npub fn new_api() -> i32 { 2 }\n",
    );
    write(
        root,
        "crates/demo/tests/pin.rs",
        "#[test]\nfn uses_new_api() {\n    assert_eq!(demo_pkg::new_api(), 2);\n}\n",
    );
    git(root, &["add", "."]);
    git(
        root,
        &["commit", "-qm", "fix: add the new api and its test"],
    );
    merge_pr7(root);
}

/// A merged "fix" PR (#7) that changes a shared module under `tests/common/`
/// and a file of a real target (`tests/val/uses.rs`, a comment only — no test
/// function added or altered, so `ran_all` holds): the `--tests` run covers
/// the target's tests, so a `--test val` group would run and count them twice
/// (review N4). Only the `--tests` group stays.
pub fn fixture_shared_and_target(root: &Path) {
    init_repo(root);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 1 }\n",
    );
    write(
        root,
        "crates/demo/tests/common/mod.rs",
        "pub fn helper() -> i32 { 1 }\n",
    );
    write(
        root,
        "crates/demo/tests/val/main.rs",
        "#[path = \"../common/mod.rs\"]\nmod common;\nmod uses;\n",
    );
    write(
        root,
        "crates/demo/tests/val/uses.rs",
        "// the val target\n#[test]\nfn uses_helper() {\n    assert_eq!(crate::common::helper(), demo_pkg::value());\n}\n",
    );
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "base layout"]);
    git(root, &["checkout", "-q", "-b", "fix"]);
    write(
        root,
        "crates/demo/src/lib.rs",
        "pub fn value() -> i32 { 2 }\n",
    );
    write(
        root,
        "crates/demo/tests/common/mod.rs",
        "pub fn helper() -> i32 { 2 }\n",
    );
    write(
        root,
        "crates/demo/tests/val/uses.rs",
        "// the val target, touched\n#[test]\nfn uses_helper() {\n    assert_eq!(crate::common::helper(), demo_pkg::value());\n}\n",
    );
    git(root, &["add", "."]);
    git(
        root,
        &["commit", "-qm", "fix: the helper follows the new value"],
    );
    merge_pr7(root);
}
