//! Tests of the cargo mapping and the run parsing (CamCraftLabs#115).
//! Original design; no outside source.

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
fn a_shared_module_without_a_target_runs_every_test_target() {
    // A tiny committed repository: `tests/val` is a target (it has a
    // `main.rs`), `tests/common/mod.rs` is a shared module (no `main.rs`).
    let dir = std::env::temp_dir().join(format!("pin-check-run-target-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = dir.display().to_string();
    crate::git::git(&dir, &["init", "-q", "-b", "main", &d]).unwrap();
    crate::git::git(&dir, &["config", "user.email", "t@example.com"]).unwrap();
    crate::git::git(&dir, &["config", "user.name", "t"]).unwrap();
    for (rel, text) in [
        ("crates/x/tests/val/main.rs", "mod uses;\n"),
        ("crates/x/tests/val/uses.rs", "#[test]\nfn one() {}\n"),
        (
            "crates/x/tests/common/mod.rs",
            "pub fn helper() -> i32 { 1 }\n",
        ),
        ("crates/x/tests/top.rs", "#[test]\nfn two() {}\n"),
    ] {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    crate::git::git(&dir, &["add", "."]).unwrap();
    crate::git::git(&dir, &["commit", "-qm", "layout"]).unwrap();
    // The shared module has no target of its own: every test target runs.
    assert_eq!(
        run_target(
            &dir,
            "HEAD",
            "crates/x",
            "crates/x/tests/common/mod.rs",
            Target::Test("common".to_string())
        )
        .unwrap(),
        Target::Tests
    );
    // A real target and a top-level file keep theirs.
    assert_eq!(
        run_target(
            &dir,
            "HEAD",
            "crates/x",
            "crates/x/tests/val/uses.rs",
            Target::Test("val".to_string())
        )
        .unwrap(),
        Target::Test("val".to_string())
    );
    assert_eq!(
        run_target(
            &dir,
            "HEAD",
            "crates/x",
            "crates/x/tests/top.rs",
            Target::Test("top".to_string())
        )
        .unwrap(),
        Target::Test("top".to_string())
    );
    let _ = std::fs::remove_dir_all(&dir);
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
fn outcomes_match_by_full_name_and_refuse_ambiguity() {
    let run = GroupRun {
        ran: true,
        lines: vec![
            TestLine {
                name: "a_tests::same".to_string(),
                result: "ok".to_string(),
            },
            TestLine {
                name: "b_tests::same".to_string(),
                result: "FAILED".to_string(),
            },
            TestLine {
                name: "c".to_string(),
                result: "ok".to_string(),
            },
            TestLine {
                name: "d".to_string(),
                result: "ignored".to_string(),
            },
            TestLine {
                name: "e::dup".to_string(),
                result: "ok".to_string(),
            },
            TestLine {
                name: "e::dup".to_string(),
                result: "FAILED".to_string(),
            },
        ],
        build_error: None,
        compile_error: false,
        seconds: 0,
    };
    let names: Vec<(String, bool)> = ["a_tests::same", "b_tests::same", "c", "d", "same", "e::dup"]
        .map(|n| (n.to_string(), true))
        .to_vec();
    let got = outcomes(&names, &run);
    assert_eq!(got[0].1, TestOutcome::Passed);
    assert_eq!(got[1].1, TestOutcome::Failed);
    assert_eq!(got[2].1, TestOutcome::Passed);
    assert_eq!(got[3].1, TestOutcome::Ignored);
    // The B1 bug: a bare name took the first line ending with it (here
    // `a_tests::same`, ok) and called the test passing. Now it matches
    // nothing and goes to a human look.
    assert_eq!(got[4].1, TestOutcome::NotFound);
    // Two lines with the same name cannot be told apart: also a look.
    assert_eq!(got[5].1, TestOutcome::NotFound);
}

#[test]
fn a_path_module_test_matches_by_unique_suffix() {
    // The #4846 re-check: a `#[path]` module makes the module path the file
    // layout suggests wrong (the real module is
    // `machining2d::contour_run_side::tests`); the unique line ending with
    // the function name is the test.
    let run = GroupRun {
        ran: true,
        lines: vec![TestLine {
            name: "machining2d::contour_run_side::tests::a_run".to_string(),
            result: "FAILED".to_string(),
        }],
        build_error: None,
        compile_error: false,
        seconds: 0,
    };
    let names = [(
        "machining2d::contour_run_side_tests::a_run".to_string(),
        true,
    )];
    let got = outcomes(&names, &run);
    assert_eq!(got[0].1, TestOutcome::Failed);
    // Two lines with the same function name: ambiguous, a human look — the
    // B1 guard holds even when the exact name is missing.
    let two = GroupRun {
        ran: true,
        lines: vec![
            TestLine {
                name: "a::same".to_string(),
                result: "ok".to_string(),
            },
            TestLine {
                name: "b::same".to_string(),
                result: "ok".to_string(),
            },
        ],
        build_error: None,
        compile_error: false,
        seconds: 0,
    };
    let got = outcomes(&[("x::same".to_string(), true)], &two);
    assert_eq!(got[0].1, TestOutcome::NotFound);
}

#[test]
fn a_test_file_the_pr_adds_gets_no_suffix_match() {
    // Final review B1: a new `src/b_tests.rs` is not compiled on the base (its
    // `mod` line is in a non-test file), so the only line ending in `::same`
    // is another module's test. It must not stand in for the named test.
    let run = GroupRun {
        ran: true,
        lines: vec![TestLine {
            name: "a_tests::same".to_string(),
            result: "ok".to_string(),
        }],
        build_error: None,
        compile_error: false,
        seconds: 0,
    };
    let got = outcomes(&[("b_tests::same".to_string(), false)], &run);
    assert_eq!(got[0].1, TestOutcome::NotFound);
    // The same line for a file the base has: the #[path] fallback still holds.
    let got = outcomes(&[("b_tests::same".to_string(), true)], &run);
    assert_eq!(got[0].1, TestOutcome::Passed);
    // An exact line is found for a new file too.
    let got = outcomes(&[("a_tests::same".to_string(), false)], &run);
    assert_eq!(got[0].1, TestOutcome::Passed);
}

#[test]
fn full_name_qualifies_src_test_modules() {
    assert_eq!(
        full_name("crates/demo/src/b_tests.rs", "same"),
        "b_tests::same"
    );
    assert_eq!(
        full_name("crates/sim/src/verify/reach_tests.rs", "r"),
        "verify::reach_tests::r"
    );
    assert_eq!(full_name("crates/demo/tests/thing/a.rs", "pins"), "a::pins");
    assert_eq!(full_name("crates/demo/tests/x.rs", "y"), "y");
}

#[test]
fn cargo_misuse_is_not_a_compile_error() {
    assert!(looks_compiled(
        "error[E0599]: no method named `expect` found\nerror: could not compile `camcraft-geometry` (test \"nesting_raster\") due to 1 previous error\n"
    ));
    assert!(!looks_compiled(
        "error: no test target named `common` in `demo-pkg` package\n"
    ));
    assert!(!looks_compiled(
        "cargo test was killed after 1s (the timeout cap): a test may hang on the base commit\n"
    ));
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
