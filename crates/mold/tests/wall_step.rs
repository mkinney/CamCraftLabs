//! A real, abrupt step in the wall keeps its MOLD-WALL-UNIFORM row when finer samples confirm the
//! steps (CamCraftLabs#967): near the thickness limit, and just over the measuring tolerance.
//! Provenance: our own test geometry.

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;

use mold::Settings;
use ribbed_plate::prism;

/// A square plate `size` wide and `base` thick, with its last `strip` mm in X `thick` thick: the
/// measured text of each row of MOLD-WALL-UNIFORM, and the number of rows of MOLD-THICK.
fn stepped(size: f64, base: f64, thick: f64, strip: f64) -> (Vec<String>, usize) {
    let x = size - strip;
    let outline = [
        ([0.0, 0.0], 0.0),
        ([size, 0.0], 0.0),
        ([size, thick], 0.0),
        ([x, thick], 0.0),
        ([x, base], 0.0),
        ([0.0, base], 0.0),
    ];
    let c = mold::check("plate", &prism(&outline, size), &Settings::default()).expect("check");
    let of = |rule: &'static str| c.report.findings.iter().filter(move |f| f.rule_id == rule);
    let steps = of("MOLD-WALL-UNIFORM").map(|f| f.why.measured.clone().unwrap_or_default());
    (steps.collect(), of("MOLD-THICK").count())
}

/// The nominal wall is 2 mm and the samples are 1.87 mm apart, so a section over 4.27 mm is thick
/// (2 / 0.6 + 1.87 / 2). The limit of samples 1 mm apart would be 3.83 mm.
fn keeps_its_row(thick: f64, strip: f64, change: &str) {
    let (steps, sections) = stepped(100.0, 2.0, thick, strip);
    assert_eq!((steps.len(), sections), (1, 0), "{steps:?}");
    let text = format!("change {change} mm within ");
    assert!(steps[0].starts_with(&text), "{steps:?}");
}

#[test]
fn a_step_just_over_the_limit_of_finer_samples_keeps_its_row() {
    keeps_its_row(3.85, 25.0, "1.85");
}

#[test]
fn a_step_between_the_two_limits_keeps_its_row() {
    keeps_its_row(4.05, 25.0, "2.05");
}

#[test]
fn a_step_just_under_the_thick_limit_keeps_its_row() {
    keeps_its_row(4.25, 10.0, "2.25");
}

#[test]
fn a_step_over_the_thick_limit_is_a_thick_section() {
    let (steps, sections) = stepped(100.0, 2.0, 4.3, 25.0);
    assert_eq!((steps.len(), sections), (0, 1), "{steps:?}");
}

#[test]
fn a_step_just_over_the_measuring_tolerance_keeps_its_row() {
    // The tolerance is 0.1 mm plus a tenth of the thinner wall. Two samples show such a step
    // only when they are very near to each other. The plate is 45 mm wide: on the 60 mm plate of
    // the first version of this test, the pair that carried the step read 0.338, 1.4 % over the
    // limit, inside the tolerance of the read (CamCraftLabs#1060), so it gives no finding; the
    // smaller plate reads 0.25 mm within 0.60 mm, 25 % over the limit, outside that tolerance.
    let (steps, _) = stepped(45.0, 1.0, 1.25, 22.5);
    assert!(!steps.is_empty());
}

/// The wall goes from 2 to 2.4 mm over 0.88 mm, and the rule asks for 1.2 mm. The rule's own samples
/// have no two points that near to each other here.
#[test]
fn a_short_taper_that_is_too_steep_keeps_its_row() {
    let outline = [
        [0.0, 0.0],
        [12.0, 0.0],
        [12.0, 2.4],
        [4.48, 2.4],
        [3.6, 2.0],
        [0.0, 2.0],
    ]
    .map(|p| (p, 0.0));
    let c = mold::check("plate", &prism(&outline, 12.0), &Settings::default()).expect("check");
    let mut found = c.report.findings.iter().map(|f| f.rule_id.as_str());
    assert!(found.any(|id| id == "MOLD-WALL-UNIFORM"));
}
