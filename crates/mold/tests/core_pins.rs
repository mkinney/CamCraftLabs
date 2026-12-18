//! MOLD-CORE-PIN (CamCraftLabs#610) on the test parts of data/mold/test-parts
//! (tools/mold-parts/make_parts_core_pins.py): a block with one round hole along the pull,
//! blind or through, at the examples of the issue.

mod common;

use common::data;
use findings::{Finding, Severity};

fn check(name: &str) -> mold::Check {
    let path = data(&format!("test-parts/{name}.brep.json"));
    mold::check_file(&path, &mold::Settings::default()).expect("check")
}

fn pins(c: &mold::Check) -> Vec<&Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-CORE-PIN")
        .collect()
}

fn listing(c: &mold::Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| format!("{} {:?}: {}", f.rule_id, f.severity, f.what))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_blind_hole_d4_x_12_is_over_the_small_hole_limit() {
    let c = check("pin_blind_deep");
    let p = pins(&c);
    assert_eq!(p.len(), 1, "{}", listing(&c));
    assert_eq!(p[0].severity, Severity::Costly);
    assert!(
        p[0].what.contains("blind hole D4.00 x 12.0"),
        "{}",
        p[0].what
    );
    assert!(p[0].what.contains("3.0 x its diameter"), "{}", p[0].what);
    let limit = p[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("at most 2 x"), "{limit}");
    let doc = p[0].why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("Ticona") && doc.contains("62"), "{doc}");
}

#[test]
fn the_finding_marks_the_faces_of_the_hole() {
    let c = check("pin_blind_deep");
    let i = c
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == "MOLD-CORE-PIN")
        .expect("a core-pin finding");
    let m = &c.marks[i];
    assert_eq!(m.rule_id, "MOLD-CORE-PIN");
    assert_eq!(m.faces.len(), 2, "the two half cylinders: {:?}", m.faces);
}

#[test]
fn a_blind_hole_d4_x_8_and_a_blind_hole_d16_x_40_pass() {
    for name in ["pin_blind_short", "pin_blind_large"] {
        let c = check(name);
        assert!(pins(&c).is_empty(), "{name}:\n{}", listing(&c));
    }
}

#[test]
fn a_through_hole_d3_x_24_is_over_six_times_its_diameter() {
    let c = check("pin_through_thin");
    let p = pins(&c);
    assert_eq!(p.len(), 1, "{}", listing(&c));
    assert_eq!(p[0].severity, Severity::Costly);
    assert!(p[0].what.contains("through hole D3.00"), "{}", p[0].what);
    assert!(p[0].what.contains("8.0 x its diameter"), "{}", p[0].what);
}

#[test]
fn a_counterbored_blind_hole_is_blind_for_its_deep_bore() {
    // D14 x 50 above a step, D6 x 10 below it. The step is an annulus, not a floor of the
    // D14 disc; the hole is still closed at the bottom, so the D14 bore is blind (3 x limit).
    let c = check("pin_blind_counterbore");
    let p = pins(&c);
    assert_eq!(p.len(), 1, "{}", listing(&c));
    assert_eq!(p[0].severity, Severity::Costly);
    assert!(
        p[0].what.contains("blind hole D14.00 x 50.0"),
        "{}",
        p[0].what
    );
}

#[test]
fn a_through_hole_d8_x_24_passes() {
    let c = check("pin_through_ok");
    assert!(pins(&c).is_empty(), "{}", listing(&c));
}
