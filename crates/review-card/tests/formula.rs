//! The formula checks of a card (CamCraftLabs#31): the findings report the
//! camcraft-oracle harness writes (`FORMULA_FINDINGS_JSON`) and the base
//! baseline the findings are marked against. The nc-lint side of the checks is
//! pinned by the tests in src/checks.rs.

use review_card::checks::{CheckStatus, formula_findings};

/// A report with one differing comparison: the rule of `label`, the CamCraft
/// function `camcraft_fn`, the measured difference `max_rel` — the form the
/// harness writes when that one comparison differs from the formula.
fn report_of(label: &str, camcraft_fn: &str, max_rel: f64) -> String {
    use formulas::check::{AGREE, Comparison};
    let c = Comparison {
        label: label.to_string(),
        camcraft_fn: camcraft_fn.to_string(),
        cases: 1600,
        max_rel,
        worst: "Vc=100.0, D=10.00".to_string(),
    };
    let list = formulas::check::findings(&[c], AGREE).unwrap();
    findings::Report::new(list).to_json().unwrap()
}

/// The findings report the camcraft-oracle harness writes (FORMULA_FINDINGS_JSON).
fn report_json(with_finding: bool) -> String {
    report_of(
        "spindle-speed-feed (n)",
        "tools::cutting::rpm_for",
        if with_finding {
            0.5
        } else {
            formulas::check::AGREE / 2.0
        },
    )
}

#[test]
fn a_differing_formula_makes_the_check_fail_with_its_finding() {
    let r = formula_findings(&report_json(true), None).unwrap();
    assert_eq!(r.name, "formula-checks");
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.detail.contains("1 CamCraft function(s) differ"),
        "{}",
        r.detail
    );
    assert_eq!(r.findings.len(), 1);
    assert!(
        r.findings[0].contains("FORMULA-SPINDLE-SPEED"),
        "{}",
        r.findings[0]
    );
    assert!(r.findings[0].contains("will fail"), "{}", r.findings[0]);
    assert!(
        r.findings[0].contains("Vc=100.0, D=10.00"),
        "{}",
        r.findings[0]
    );
}

#[test]
fn an_empty_report_passes_and_a_bad_one_is_an_error() {
    let r = formula_findings(&report_json(false), None).unwrap();
    assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
    assert!(r.findings.is_empty());
    assert!(
        r.detail.contains("every formula check agrees"),
        "{}",
        r.detail
    );
    assert!(formula_findings("{", None).is_err());
    assert!(formula_findings(r#"{"schema_version":999,"findings":[]}"#, None).is_err());
}

/// A report with two differing rules: the spindle-speed one of
/// `report_json(true)` plus a chord-sagitta one, the form a head that
/// differs from its base on a second formula would carry.
fn report_json_two_rules() -> String {
    use formulas::check::{AGREE, Comparison};
    let chord = Comparison {
        label: "chord-sagitta".to_string(),
        camcraft_fn: "geometry::profile_mesh::profile_chord_error".to_string(),
        cases: 2400,
        max_rel: 2.0,
        worst: "r=1.00".to_string(),
    };
    let spindle = Comparison {
        label: "spindle-speed-feed (n)".to_string(),
        camcraft_fn: "tools::cutting::rpm_for".to_string(),
        cases: 1600,
        max_rel: 0.5,
        worst: "Vc=100.0, D=10.00".to_string(),
    };
    let list = formulas::check::findings(&[chord, spindle], AGREE).unwrap();
    findings::Report::new(list).to_json().unwrap()
}

#[test]
fn a_finding_the_base_carries_too_is_marked_and_does_not_fail() {
    // The head differs from the published formulas; so does the base, with
    // the same rule, the same function and the same measured difference: the
    // head added nothing, so the check passes with the mark.
    let r = formula_findings(&report_json(true), Some(&report_json(true))).unwrap();
    assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
    assert!(
        r.detail.contains("also differ at the card's base"),
        "{}",
        r.detail
    );
    assert_eq!(r.findings.len(), 1);
    assert!(
        r.findings[0].ends_with("[also at the base]"),
        "{:?}",
        r.findings
    );
    assert!(
        r.findings[0].contains("FORMULA-SPINDLE-SPEED"),
        "{:?}",
        r.findings
    );
}

#[test]
fn a_finding_new_at_the_head_fails_even_when_the_base_carries_another() {
    // The base carries the spindle-speed rule; this head differs on that one
    // too and adds the chord-sagitta one: the check fails on the new
    // finding only, and every line says which side it is on.
    let r = formula_findings(&report_json_two_rules(), Some(&report_json(true))).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.detail.contains("2 CamCraft function(s) differ at this head: 1 new at this head, 0 worse at this head, 1 also at the base"),
        "{}",
        r.detail
    );
    assert_eq!(r.findings.len(), 2);
    assert!(
        r.findings[0].ends_with("[new at this head]"),
        "{:?}",
        r.findings
    );
    assert!(
        r.findings[0].contains("FORMULA-CHORD-SAGITTA"),
        "{:?}",
        r.findings
    );
    assert!(
        r.findings[1].ends_with("[also at the base]"),
        "{:?}",
        r.findings
    );
    // the same head report against a base without any finding: both new
    let r = formula_findings(&report_json_two_rules(), Some(&report_json(false))).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.findings.iter().all(|l| l.ends_with("[new at this head]")),
        "{:?}",
        r.findings
    );
    // a broken base report is an error, never a silent pass
    assert!(formula_findings(&report_json(false), Some("{")).is_err());
}

#[test]
fn a_rule_shared_by_two_functions_does_not_hide_a_new_broken_one() {
    // The seeded case of review B1: `FORMULA-SPINDLE-SPEED` is the rule of
    // both `tools::cutting::rpm_for` and `tools::turning_data::rpm_at`. The
    // base breaks rpm_for; this head breaks rpm_at instead. A key of rule id
    // alone would pass this head as one that adds none; the function is part
    // of the key, so the finding is new at this head and the check fails.
    let base = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 1e-2);
    let head = report_of(
        "spindle-speed-feed (n)",
        "tools::turning_data::rpm_at",
        1e-2,
    );
    let r = formula_findings(&head, Some(&base)).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(r.detail.contains("1 new at this head"), "{}", r.detail);
    assert!(!r.detail.contains("adds none"), "{}", r.detail);
    assert_eq!(r.findings.len(), 1);
    assert!(
        r.findings[0].ends_with("[new at this head]"),
        "{:?}",
        r.findings
    );
    assert!(
        r.findings[0].contains("tools::turning_data::rpm_at"),
        "{:?}",
        r.findings
    );
}

#[test]
fn a_worse_measurement_at_the_same_function_fails() {
    // The other seeded case of review B1: the same rule and function as the
    // base, but 5000 times the measured difference. `also at the base` holds
    // only for a difference no larger than the base's, so this head fails
    // with `worse at this head` — and so does the smallest difference the
    // report's three decimal digits can show.
    let base = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 1e-2);
    let head = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 5.0e1);
    let r = formula_findings(&head, Some(&base)).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(r.detail.contains("1 worse at this head"), "{}", r.detail);
    assert!(
        r.findings[0].ends_with("[worse at this head]"),
        "{:?}",
        r.findings
    );
    let step = report_of(
        "spindle-speed-feed (n)",
        "tools::cutting::rpm_for",
        1.001e-2,
    );
    let r = formula_findings(&step, Some(&base)).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.findings[0].ends_with("[worse at this head]"),
        "{:?}",
        r.findings
    );
}

#[test]
fn a_measurement_smaller_than_the_bases_is_also_at_the_base() {
    // `also at the base` is for a measured difference no larger than the
    // base's: a head whose difference is smaller than the base's (the base
    // carries a worse finding than the head) passes with the mark, and the
    // check says the head adds none.
    let base = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 1e-2);
    let head = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 9.9e-3);
    let r = formula_findings(&head, Some(&base)).unwrap();
    assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
    assert!(
        r.findings[0].ends_with("[also at the base]"),
        "{:?}",
        r.findings
    );
    assert!(r.detail.contains("this head adds none"), "{}", r.detail);
}

#[test]
fn a_baseline_repeating_a_key_keeps_the_larger_difference() {
    // Review N2: the baseline is a map of (rule, function) to the largest
    // measured difference, so a repeated key keeps the larger, more lenient
    // entry and a regression in the smaller row hides under it. The case is
    // hypothetical - the harness emits each (rule, function) once
    // (harness/camcraft-oracle/tests/oracle.rs) - and the leniency is a
    // choice, pinned here (review N1 of the delta review).
    use formulas::check::{AGREE, Comparison};
    let row = |max_rel: f64| Comparison {
        label: "spindle-speed-feed (n)".to_string(),
        camcraft_fn: "tools::cutting::rpm_for".to_string(),
        cases: 1600,
        max_rel,
        worst: "Vc=100.0, D=10.00".to_string(),
    };
    let base =
        findings::Report::new(formulas::check::findings(&[row(1e-2), row(5.0)], AGREE).unwrap())
            .to_json()
            .unwrap();
    let head = report_of("spindle-speed-feed (n)", "tools::cutting::rpm_for", 2.0);
    let r = formula_findings(&head, Some(&base)).unwrap();
    assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
    assert!(
        r.findings[0].ends_with("[also at the base]"),
        "{:?}",
        r.findings
    );
}
