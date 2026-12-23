//! A MOLD-WALL-UNIFORM row counts the places of its step, not those of one arbitrary sample of it
//! (review of CamCraftLabs#1061): arms whose ramps do not start at exactly the same distance.
//! Provenance: our own test parts.

use machinability::brep::Brep;
use mold::Settings;

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;
use ribbed_plate::{add_moved, prism, turned};

/// Arms of a 2 mm wall, evenly spaced about the Z axis, each with a step of its `height` whose
/// 0.4 mm long ramp starts `out` mm further along the arm than 2 mm: one arm for each (height,
/// out). Returns the text of the MOLD-WALL-UNIFORM rows.
fn rows(arms: &[(f64, f64)]) -> Vec<String> {
    let empty = || Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut part = empty();
    for (k, &(height, out)) in arms.iter().enumerate() {
        let t = 2.0 + height;
        let outline = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4 + out, t],
            [2.0 + out, 2.0],
            [0.0, 2.0],
        ];
        let mut arm = empty();
        let plate = prism(&outline.map(|p| (p, 0.0)), 10.0);
        add_moved(&mut arm, &plate, [20.0, 0.0, 0.0]);
        let turn = 360.0 / arms.len() as f64 * k as f64;
        add_moved(&mut part, &turned(&arm, turn, 0.0), [0.0, 0.0, 0.0]);
    }
    let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
    let found = c.report.findings.iter();
    let steps = found.filter(|f| f.rule_id == "MOLD-WALL-UNIFORM");
    steps.map(|f| f.what.clone()).collect()
}

/// Every arm has the full step, so the row claims all four, whatever arm has the later ramp. The
/// row counted the places of the last of its equal steps, which gave none, two or three. (A later
/// ramp can leave a second row for its own arm, as before; it claims no places.)
#[test]
fn arms_with_ramps_a_little_apart_all_count() {
    let mut parts: Vec<Vec<(f64, f64)>> = Vec::new();
    for out in [0.1, 0.2, 0.3] {
        for late in 0..4 {
            let arm = |k: usize| (0.6, if k == late { out } else { 0.0 });
            parts.push((0..4).map(arm).collect());
        }
    }
    for height in [0.6, 1.0] {
        parts.push((0..4).map(|k| (height, 0.0125 * k as f64)).collect());
    }
    for arms in parts {
        let rows = rows(&arms);
        let all: Vec<_> = rows.iter().filter(|r| r.contains("places")).collect();
        assert_eq!(all.len(), 1, "{arms:?}: {rows:#?}");
        assert!(
            all[0].contains("4 places, every 90.0 degrees"),
            "{arms:?}: {}",
            all[0]
        );
    }
}

/// The arm with the later ramp is also 0.03 mm higher: the largest change alone is not at every
/// arm, a like step is, and the range ends at the change that the row shows.
#[test]
fn a_slightly_higher_arm_with_a_later_ramp_gives_a_like_step_at_all() {
    let rows = rows(&[(0.6, 0.0), (0.6, 0.0), (0.63, 0.2), (0.6, 0.0)]);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert!(
        rows[0].contains("A like step of 0.60 to 0.63 mm is found at 4 places"),
        "{}",
        rows[0]
    );
}

/// Three arms over the tolerance and one under it (0.25 mm on a 2 mm wall): no row claims four.
#[test]
fn an_arm_under_the_tolerance_is_not_a_place() {
    for low in 0..4 {
        let arm = |k: usize| (if k == low { 0.25 } else { 0.4 }, 0.0);
        let rows = rows(&(0..4).map(arm).collect::<Vec<_>>());
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|r| !r.contains("4 places")), "{rows:#?}");
    }
}
