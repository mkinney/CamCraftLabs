//! CAST-THIN-FEED follows the way through the metal (CamCraftLabs#1537): silent when a thin section
//! gets thicker towards its feeder or lies near the thick metal under it, and not silent for a
//! plate of one thickness or for one that gets thinner again on the way.
//! Provenance: our own test parts.

#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use machinability::brep::Brep;
use mold::Settings;

fn notes(part: &Brep, pull: P) -> Vec<String> {
    let s = Settings {
        process: "gravity-sand".into(),
        material: "aluminium-a356".into(),
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "CAST-THIN-FEED")
        .map(|f| f.what)
        .collect()
}

/// A plate 40 wide along X, in steps of (length, thickness), pulled up.
fn steps(steps: &[(f64, f64)]) -> Vec<String> {
    let high = steps.iter().map(|s| s.1).fold(0.0, f64::max);
    let mut x = 0.0;
    let mut cuts = Vec::new();
    for (long, thick) in steps {
        if *thick < high {
            cuts.push(([x, 0.0, *thick], [x + long, 40.0, high]));
        }
        x += long;
    }
    notes(&cut_box([x, 40.0, high], &cuts), [0.0, 0.0, 1.0])
}

#[test]
fn a_plate_in_steps_towards_the_feeder_gets_no_note() {
    for long in [30.0, 45.0] {
        let f = steps(&[(long, 5.0), (long, 8.0), (long, 14.0)]);
        assert!(f.is_empty(), "{long}: {f:?}");
    }
}

/// The same plate standing on its side, with the pull along X.
#[test]
fn the_pull_may_be_any_axis() {
    let part = |thin: f64| {
        cut_box(
            [14.0, 120.0, 40.0],
            &[
                ([5.0, 0.0, 0.0], [14.0, 40.0, 40.0]),
                ([thin, 40.0, 0.0], [14.0, 80.0, 40.0]),
            ],
        )
    };
    let pull = [1.0, 0.0, 0.0];
    assert!(notes(&part(8.0), pull).is_empty());
    assert_eq!(notes(&part(5.0), pull).len(), 1);
}

#[test]
fn a_long_plate_of_one_thickness_still_gets_the_note() {
    let f = steps(&[(80.0, 5.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("about 5.0 mm"), "{f:?}");
}

/// The thin place in the middle freezes before the thicker end behind it.
#[test]
fn a_plate_that_gets_thinner_again_on_the_way_still_gets_the_note() {
    let f = steps(&[(30.0, 5.0), (30.0, 8.0), (40.0, 5.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
}

/// A step that is shorter than the reach of the thin section is no thicker section.
#[test]
fn a_short_step_at_the_foot_of_the_block_changes_nothing() {
    let f = steps(&[(80.0, 5.0), (4.0, 8.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
}

/// A bar 20 x 20 with a flange 4 mm thick along it. The far corners of the flange are more than
/// twice the bar's section from the one place of the feeder, but the bar is right beside them.
#[test]
fn a_flange_along_a_thick_bar_is_near_the_thick_metal() {
    let part = |wide: f64| {
        cut_box(
            [120.0, 20.0 + wide, 20.0],
            &[([0.0, 20.0, 4.0], [120.0, 20.0 + wide, 20.0])],
        )
    };
    let up = [0.0, 0.0, 1.0];
    let f = notes(&part(25.0), up);
    assert!(f.is_empty(), "{f:?}");
    assert_eq!(notes(&part(70.0), up).len(), 1, "a wide flange has no feed");
}
