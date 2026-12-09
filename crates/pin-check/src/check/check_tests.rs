//! Tests of the check orchestration (CamCraftLabs#115). Original design; no outside source.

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
fn ran_all_groups_classify_on_the_whole_target() {
    use crate::cargo::Target;
    use crate::cargo::{GroupRun, TestLine};
    let target = Target::Test("nesting_raster".to_string());
    let failing = GroupRun {
        ran: true,
        lines: vec![
            TestLine {
                name: "one".to_string(),
                result: "ok".to_string(),
            },
            TestLine {
                name: "two".to_string(),
                result: "FAILED".to_string(),
            },
        ],
        build_error: None,
        compile_error: false,
        seconds: 1,
    };
    let rep = group_report("crates/geometry", &target, &[], &failing, false, true);
    assert_eq!(rep.verdict, GroupVerdict::Fails);
    assert_eq!(rep.tests.len(), 2);
    let all_ok = GroupRun {
        ran: true,
        lines: vec![TestLine {
            name: "one".to_string(),
            result: "ok".to_string(),
        }],
        build_error: None,
        compile_error: false,
        seconds: 1,
    };
    assert_eq!(
        group_report("crates/geometry", &target, &[], &all_ok, false, true).verdict,
        GroupVerdict::Passes
    );
    let empty = GroupRun {
        ran: true,
        lines: Vec::new(),
        build_error: None,
        compile_error: false,
        seconds: 0,
    };
    assert_eq!(
        group_report("crates/geometry", &target, &[], &empty, false, true).verdict,
        GroupVerdict::NeedsLook
    );
}

#[test]
fn a_cargo_error_that_is_not_a_compile_error_is_a_human_look() {
    let target = Target::Test("common".to_string());
    let misuse = GroupRun {
        ran: false,
        lines: Vec::new(),
        build_error: Some("error: no test target named `common` in `demo-pkg` package".to_string()),
        compile_error: false,
        seconds: 0,
    };
    let rep = group_report("crates/demo", &target, &[], &misuse, false, false);
    assert_eq!(rep.verdict, GroupVerdict::NeedsLook);
    assert!(rep.note.contains("no test target named `common`"));
    let compiled = GroupRun {
        ran: false,
        lines: Vec::new(),
        build_error: Some(
            "error[E0432]: unresolved import\nerror: could not compile `demo-pkg` (test \"val\")"
                .to_string(),
        ),
        compile_error: true,
        seconds: 0,
    };
    assert_eq!(
        group_report("crates/demo", &target, &[], &compiled, false, false).verdict,
        GroupVerdict::DoesNotCompile
    );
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
