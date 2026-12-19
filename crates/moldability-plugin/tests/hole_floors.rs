//! Provenance: own plugin panel regression for CamCraftLabs#627, using our STEP fixture.

#[test]
fn the_panel_shows_floor_and_limit_and_keeps_the_face_selection() {
    let step = include_str!("../../../data/mold/test-parts/floor_note.step");
    let s = mold::Settings::default();
    let result = moldability_plugin::check(step, &s, &["plate".into()], &[]).expect("plugin");
    let finding = result.reply["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|f| f["rule_id"] == "MOLD-HOLE-FLOOR")
        .expect("floor");
    let what = finding["what"].as_str().expect("what");
    assert!(
        what.contains("2.50 mm floor") && what.contains("nominal wall 5.00 mm"),
        "{what}"
    );
    assert!(finding["faces"].as_array().expect("faces").len() >= 3);
}
