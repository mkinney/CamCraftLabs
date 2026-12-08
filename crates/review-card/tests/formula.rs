//! The formula checks of a card (CamCraftLabs#31): the findings report the
//! camcraft-oracle harness writes (`FORMULA_FINDINGS_JSON`) and the main
//! baseline the findings are marked against. The nc-lint side of the checks is
//! pinned by the tests in src/checks.rs.

use review_card::checks::{CheckStatus, formula_findings};

/// The findings report the camcraft-oracle harness writes (FORMULA_FINDINGS_JSON).
fn report_json(with_finding: bool) -> String {
    use formulas::check::{AGREE, Comparison};
    let c = Comparison {
        label: "spindle-speed-feed (n)".to_string(),
        camcraft_fn: "tools::cutting::rpm_for".to_string(),
        cases: 1600,
        max_rel: if with_finding { 0.5 } else { AGREE / 2.0 },
        worst: "Vc=100.0, D=10.00".to_string(),
    };
    let list = formulas::check::findings(&[c], AGREE).unwrap();
    findings::Report::new(list).to_json().unwrap()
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
/// differs from main on a second formula would carry.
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
fn a_finding_that_main_carries_too_is_marked_and_does_not_fail() {
    // The head differs from the published formulas; so does main, with the
    // same rule: the head added nothing, so the check passes with the mark.
    let r = formula_findings(&report_json(true), Some(&report_json(true))).unwrap();
    assert_eq!(r.status, CheckStatus::Pass, "{r:?}");
    assert!(
        r.detail.contains("also differ on CamCraft main"),
        "{}",
        r.detail
    );
    assert_eq!(r.findings.len(), 1);
    assert!(
        r.findings[0].ends_with("[also on main]"),
        "{}",
        r.findings[0]
    );
    assert!(
        r.findings[0].contains("FORMULA-SPINDLE-SPEED"),
        "{}",
        r.findings[0]
    );
}

#[test]
fn a_finding_new_at_the_head_fails_even_when_main_carries_another() {
    // Main carries the spindle-speed rule; this head differs on that one
    // too and adds the chord-sagitta one: the check fails on the new
    // finding only, and every line says which side it is on.
    let r = formula_findings(&report_json_two_rules(), Some(&report_json(true))).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.detail.contains("2 CamCraft function(s) differ at this head: 1 new at this head, 1 also on CamCraft main"),
        "{}",
        r.detail
    );
    assert_eq!(r.findings.len(), 2);
    assert!(
        r.findings[0].ends_with("[new at this head]"),
        "{}",
        r.findings[0]
    );
    assert!(
        r.findings[0].contains("FORMULA-CHORD-SAGITTA"),
        "{}",
        r.findings[0]
    );
    assert!(
        r.findings[1].ends_with("[also on main]"),
        "{}",
        r.findings[1]
    );
    // the same head report against a main without any finding: both new
    let r = formula_findings(&report_json_two_rules(), Some(&report_json(false))).unwrap();
    assert_eq!(r.status, CheckStatus::Fail, "{r:?}");
    assert!(
        r.findings.iter().all(|l| l.ends_with("[new at this head]")),
        "{:?}",
        r.findings
    );
    // a broken main report is an error, never a silent pass
    assert!(formula_findings(&report_json(false), Some("{")).is_err());
}
