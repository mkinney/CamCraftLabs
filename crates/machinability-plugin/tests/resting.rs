//! The status under the counts when no action has more to say (CamCraftLabs#1512).
//! Provenance: our own tests on our own parts.

use machinability::Settings;

/// The status under the counts names the tab the blue faces belong to, so that it is no claim of
/// the tabs without a step (CamCraftLabs#1512). A machinability step marks its faces by its rule,
/// so the test gives a row the faces a click can select.
#[test]
fn the_resting_line_names_the_tab_fix() {
    let path = format!(
        "{}/../../data/machinability/solidcraft/machinability_demo.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let part = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let bodies = ["Part".to_string()];
    let rated = machinability_plugin::rate(&part, &Settings::default(), &bodies, &[]).unwrap();
    let mut steps = rated.model.steps.unwrap();
    let at = steps
        .list
        .iter()
        .position(|s| s.to_fix)
        .expect("a step to fix");
    // A row that names faces a click can select: the blue line names its tab.
    steps.list[at].row.push_str("|0");
    steps.at = at;
    let line = steps.resting();
    assert!(line.starts_with("Tab Fix: "), "{line}");
    // The panel shows its labels in English in every language, so the line names the tab so.
    let german = machinability::text::with_language("de", || steps.resting());
    assert!(german.starts_with("Tab Fix: die blauen"), "{german}");
    // A step that marks no faces says only that the shape was checked.
    steps.list[at].row = steps.list[at].row.split('|').next().unwrap().to_string();
    assert_eq!(
        steps.resting(),
        machinability_plugin::text::t("step.rest.shape")
    );
}
