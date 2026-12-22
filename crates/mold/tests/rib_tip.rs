//! MOLD-RIB-TIP (CamCraftLabs#643) on the test parts of data/mold/test-parts
//! (tools/mold-parts/make_parts_rib_tip.py): a 2 mm plate with one drafted rib, 1.2 mm thick at
//! its base, at the examples of the issue; a stepped top; and a rib drafted two ways.

mod common;

use common::data;
use findings::{Finding, Severity};
use mold::Settings;

fn check(name: &str, s: &Settings) -> mold::Check {
    let path = data(&format!("test-parts/{name}.brep.json"));
    mold::check_file(&path, s).expect("check")
}

fn tips(c: &mold::Check) -> Vec<&Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-RIB-TIP")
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
fn a_rib_10_high_at_1_degree_fills_but_is_tall_for_its_base() {
    let c = check("rib_tip_note", &Settings::default());
    let t = tips(&c);
    assert_eq!(t.len(), 1, "{}", listing(&c));
    assert_eq!(t[0].severity, Severity::Note);
    assert!(t[0].what.contains("8.3 x its base"), "{}", t[0].what);
    let why = &t[0].why.text;
    assert!(why.contains("1.20 mm thick at its base"), "{why}");
    assert!(why.contains("0.85 mm at its thin edge"), "{why}");
    assert!(why.contains("1.0 deg of draft"), "{why}");
    assert!(why.contains("consider two shorter ribs"), "{why}");
    let doc = t[0].why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("LANXESS") && doc.contains("Malloy"), "{doc}");
    // nobody has opened the two pages yet, and the finding says so
    assert!(doc.contains("page not yet checked"), "{doc}");
}

#[test]
fn a_rib_15_high_at_1_5_degrees_ends_in_a_sliver() {
    let c = check("rib_tip_thin", &Settings::default());
    let t = tips(&c);
    assert_eq!(t.len(), 1, "one finding for the rib: {}", listing(&c));
    assert_eq!(t[0].severity, Severity::Costly);
    assert!(t[0].what.contains("0.41 mm"), "{}", t[0].what);
    let limit = t[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("0.635 mm"), "{limit}");
    let why = &t[0].why.text;
    assert!(why.contains("our own choice"), "{why}");
    let i = c.marks.iter().position(|m| m.rule_id == "MOLD-RIB-TIP");
    assert_eq!(i.map(|i| c.marks[i].faces.len()), Some(2), "both sides");
}

#[test]
fn a_low_rib_gives_nothing() {
    let c = check("rib_tip_low", &Settings::default());
    assert!(tips(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn a_stepped_top_is_measured_below_its_highest_point() {
    let c = check("rib_tip_stepped", &Settings::default());
    let t = tips(&c);
    assert_eq!(t.len(), 1, "{}", listing(&c));
    assert_eq!(t[0].severity, Severity::Costly);
    assert!(t[0].what.contains("0.40 mm"), "{}", t[0].what);
    let why = &t[0].why.text;
    assert!(why.contains("3.5 mm high"), "{why}");
}

/// The step stands between or beside the middle and the edges of the rib: it is found wherever it
/// is, and the rib and its step give one finding.
#[test]
fn a_step_that_is_not_in_the_middle_of_the_rib_is_measured() {
    for (part, height) in [
        ("rib_tip_step_aside", "5.5 mm high"),
        ("rib_tip_step_far", "11.0 mm high"),
    ] {
        let c = check(part, &Settings::default());
        let t = tips(&c);
        assert_eq!(t.len(), 1, "{part}: {}", listing(&c));
        assert_eq!(t[0].severity, Severity::Costly, "{part}");
        assert!(t[0].what.contains("0.40 mm"), "{part}: {}", t[0].what);
        let why = &t[0].why.text;
        assert!(why.contains(height), "{part}: {why}");
    }
}

#[test]
fn each_half_of_a_rib_on_the_parting_line_is_measured() {
    let s = Settings {
        parting: Some(20.0),
        ..Settings::default()
    };
    let c = check("rib_tip_two_way", &s);
    let t = tips(&c);
    assert_eq!(t.len(), 2, "one for each half: {}", listing(&c));
    for f in t {
        assert_eq!(f.severity, Severity::Costly);
        assert!(f.what.contains("0.41 mm"), "{}", f.what);
    }
}

#[test]
fn a_rib_from_wall_to_wall_stands_on_the_floor_between_them() {
    let c = check("rib_tip_between", &Settings::default());
    let t = tips(&c);
    assert_eq!(t.len(), 1, "{}", listing(&c));
    assert_eq!(t[0].severity, Severity::Note);
    assert!(t[0].what.contains("5.0 x its base"), "{}", t[0].what);
    let why = &t[0].why.text;
    assert!(why.contains("0.99 mm at its thin edge"), "{why}");
    assert!(why.contains("6.0 mm high"), "{why}");
}

#[test]
fn a_material_with_no_wall_range_gets_the_height_note_and_says_so() {
    let s = Settings {
        material: "pom".into(),
        ..Settings::default()
    };
    let c = check("rib_tip_thin", &s);
    let t = tips(&c);
    assert_eq!(t.len(), 1, "{}", listing(&c));
    assert_eq!(t[0].severity, Severity::Note);
    let why = &t[0].why.text;
    assert!(why.contains("thin edge is not checked"), "{why}");
}

#[test]
fn the_height_disagreement_is_an_open_question_for_the_owner() {
    let r = mold::rules::rules().expect("rules");
    assert_eq!(r.open_questions["OPEN-RIB-HEIGHT"].needs, "owner");
    let open = &r.rules["MOLD-RIB-TIP"].open;
    assert!(open.iter().any(|q| q == "OPEN-RIB-HEIGHT"), "{open:?}");
    // MOLD-RIB keeps its limit until the owner picks one.
    assert_eq!(r.limit("MOLD-RIB", "height_ratio"), Ok(5.0));
}
