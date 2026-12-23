//! The places a MOLD-WALL-UNIFORM row claims are the places its step is measured over the
//! tolerance at, not the turns of the pattern (CamCraftLabs#1061); and the text gives the range of
//! the change as a like step when the steps differ, instead of claiming one same step.
//! Provenance: our own test cases on the stored undercut and the fluted cup of CamCraftLabs#966.

mod common;

use mold::Settings;

const RULE: &str = "MOLD-WALL-UNIFORM";

/// The MOLD-WALL-UNIFORM findings of a check, as their text.
fn uniform(c: &mold::Check) -> Vec<String> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .map(|f| f.what.clone())
        .collect()
}

/// The undercut of CamCraftLabs#1061 has its step in every direction from the axis: the cavity
/// under the pocket covers all points nearer than 8 mm (a wall of 5 mm) and none farther than
/// 15.1 mm, and the block reaches 20 mm (a wall of 20 mm). A sample pair near the long side of the
/// cavity misses it at the turns to the short side, so a row that counted one arbitrary pair said 8.
#[test]
fn the_undercut_row_counts_every_turn_that_has_the_step() {
    let path = format!(
        "{}/../../data/machinability/solidcraft/undercut.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let c = mold::check_file(&path, &Settings::default()).expect("the undercut checks");
    let rows = uniform(&c);
    let places: Vec<&String> = rows.iter().filter(|w| w.contains("places")).collect();
    assert_eq!(places.len(), 1, "{rows:#?}");
    let what = places[0];
    assert!(
        what.contains("The same step is found at 36 places, every 10.0 degrees"),
        "{what}"
    );
}

/// The fluted cup of CamCraftLabs#966: the 16 flutes measure a step whose change differs from
/// flute to flute, so the row gives the range as a like step rather than one same step.
#[test]
fn the_flutes_of_the_cup_give_a_like_step_with_the_range() {
    let path = common::data("solidcraft/fluted_cup.brep.json");
    let s = Settings {
        parting: Some(1.3),
        ..Settings::default()
    };
    let c = mold::check_file(&path, &s).expect("the cup checks");
    let flute = c
        .report
        .findings
        .iter()
        .zip(&c.marks)
        .filter(|(f, _)| f.rule_id == RULE)
        .find(|(_, m)| m.faces.len() == 16)
        .expect("one row for the 16 flutes");
    let what = &flute.0.what;
    assert!(what.contains("A like step of"), "{what}");
    assert!(what.contains("16 places"), "{what}");
    assert!(!what.contains("The same step"), "{what}");
}

/// A row whose step is at only some turns of its pattern claims no spacing (review of
/// CamCraftLabs#1061): no step of the row on the relief of the medallion is at all 36 turns.
#[test]
fn a_partial_pattern_claims_no_spacing() {
    let path = common::data("examples/medallion.brep.json");
    let c = mold::check_file(&path, &Settings::default()).expect("the medallion checks");
    let rows = uniform(&c);
    let some = rows.iter().filter(|w| w.contains("places around the pull"));
    let some: Vec<&String> = some.collect();
    assert_eq!(some.len(), 1, "{rows:#?}");
    assert!(!some[0].contains("36 places"), "{}", some[0]);
    assert!(!some[0].contains("degrees"), "{}", some[0]);
}
