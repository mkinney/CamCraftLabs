//! Rubber catalog regressions for #711: preserve English diagnostics and render real findings.
//! Provenance: our existing rubber checker wording and public test fixtures.

mod common;
mod filled;

use mold::Settings;
use mold::catalog::CATALOGS;

#[test]
fn rubber_diagnostics_preserve_the_english_contract() {
    for hardness in [f64::NAN, f64::INFINITY, -1.0, 0.0, 100.1] {
        assert_eq!(
            mold::rubber::valid_hardness(hardness),
            Err("hardness: give Shore A as a number above 0 and at most 100".into())
        );
    }
    for hardness in [0.1, 30.0, 80.0, 100.0] {
        assert_eq!(mold::rubber::valid_hardness(hardness), Ok(hardness));
    }
    assert_eq!(
        mold::rubber::material("PP").expect_err("not rubber"),
        "material 'PP': process rubber takes rubber"
    );
    assert_eq!(
        mold::rubber::refuse_hardness(&Settings {
            process: "injection".into(),
            hardness: Some(50.0),
            ..Settings::default()
        }),
        Err("hardness: it applies to the rubber process only, not to injection".into())
    );
    assert_eq!(
        mold::rubber::make_refused(),
        "process rubber: mold make does not make a rubber mold. A rubber mold is a compression, transfer or injection mold for an elastomer, with its own cavity, flash and vent practice, so the injection, casting and silicone molds of mold make do not apply. Run mold check with --process rubber for the part rules."
    );
}

#[test]
fn rendered_rubber_findings_fill_every_placeholder() {
    let check = mold::check_file(
        &common::data("parts/undercut.brep.json"),
        &Settings {
            process: "rubber".into(),
            material: "rubber".into(),
            hardness: Some(20.0),
            ..Settings::default()
        },
    )
    .expect("rubber check");
    let hardness = check
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "RUBBER-HARDNESS")
        .expect("hardness note");
    assert!(hardness.what.starts_with(
        "Hardness hard to mold with an undercut: 20 Shore A with an undercut at faces "
    ));
    assert_eq!(
        hardness.why.measured.as_deref(),
        Some("hardness 20 Shore A")
    );
    assert_eq!(
        hardness.why.limit.as_deref(),
        Some("30-80 Shore A for a part with an undercut")
    );
    for finding in &check.report.findings {
        let mut texts = vec![finding.what.clone(), finding.why.text.clone()];
        texts.extend(finding.location.detail.clone());
        texts.extend(finding.why.measured.clone());
        texts.extend(finding.why.limit.clone());
        filled::assert_filled(&texts);
        if finding.rule_id == "RUBBER-UNDERCUT" {
            assert!(finding.what.starts_with("Undercut in rubber: faces "));
            assert!(finding.what.contains(" hold the part by "));
            assert_eq!(
                finding.why.limit.as_deref(),
                Some("no limit cited (OPEN-RUBBER-UNDERCUT)")
            );
        }
    }
    for (id, english) in CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("rubber."))
    {
        assert_eq!(CATALOGS.text("unknown", id), *english);
        assert_eq!(CATALOGS.text("", id), *english);
    }
}
