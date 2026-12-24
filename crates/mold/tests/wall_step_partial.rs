//! A wall step that is over the tolerance at only some arms of a part is one row, with the number of
//! those arms and only their faces (CamCraftLabs#1163, review of CamCraftLabs#1184).
//! Provenance: our own test parts.

use machinability::brep::Brep;
use mold::Settings;
use std::collections::BTreeSet;

#[path = "support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;
use ribbed_plate::{add_moved, prism, turned};

/// The faces of one arm: the six sides of its outline and its two ends.
const ARM_FACES: usize = 8;

fn empty() -> Brep {
    Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    }
}

/// Arms of a 2 mm wall, evenly spaced about Z, each with a step of its height over a 0.4 mm ramp.
/// Returns the text of each MOLD-WALL-UNIFORM row and the arms that its faces belong to.
fn rows(heights: &[f64]) -> Vec<(String, BTreeSet<usize>)> {
    let mut part = empty();
    for (k, height) in heights.iter().enumerate() {
        let t = 2.0 + height;
        let outline = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4, t],
            [2.0, 2.0],
            [0.0, 2.0],
        ];
        let mut arm = empty();
        add_moved(
            &mut arm,
            &prism(&outline.map(|p| (p, 0.0)), 10.0),
            [20.0, 0.0, 0.0],
        );
        let turn = 360.0 / heights.len() as f64 * k as f64;
        add_moved(&mut part, &turned(&arm, turn, 0.0), [0.0; 3]);
    }
    assert_eq!(part.faces.len(), ARM_FACES * heights.len());
    let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
    let all = c.report.findings.iter().zip(&c.marks);
    all.filter(|(f, _)| f.rule_id == "MOLD-WALL-UNIFORM")
        .map(|(f, m)| {
            let arms = m.faces.iter().map(|f| f / ARM_FACES);
            (f.what.clone(), arms.collect())
        })
        .collect()
}

/// `n` arms of `height`, but `odd` at the arms `at`.
fn arms(n: usize, height: f64, at: &[usize], odd: f64) -> Vec<f64> {
    let of = |k: usize| if at.contains(&k) { odd } else { height };
    (0..n).map(of).collect()
}

/// The part gives one row, for `high` and no other arm.
fn one_row(heights: &[f64], high: &BTreeSet<usize>) {
    let rows = rows(heights);
    assert_eq!(rows.len(), 1, "{heights:?}: {rows:#?}");
    let (what, marked) = &rows[0];
    assert_eq!(marked, high, "{heights:?}: {what}");
    if high.len() > 1 {
        let places = format!("found at {} places around the pull axis", high.len());
        assert!(what.contains(&places), "{heights:?}: {what}");
    } else {
        assert!(!what.contains("places"), "{heights:?}: {what}");
    }
}

/// One arm under the tolerance, at each position: one row for the others. The step gave a row for
/// all of them and one or two more for single arms. 0.40 and 0.25 mm differ by just the tolerance
/// of a wall, so rounding chose at which positions the arms were one step.
#[test]
fn one_low_arm_leaves_one_row_for_the_others() {
    for (n, height) in [(4, 0.4), (4, 0.35), (5, 0.4), (5, 0.35), (7, 0.4), (8, 0.4)] {
        for low in 0..n {
            let high = (0..n).filter(|&k| k != low).collect();
            one_row(&arms(n, height, &[low], 0.25), &high);
        }
    }
}

/// Two neighbours under the tolerance: the places of the others are not evenly spaced.
#[test]
fn two_low_arms_leave_one_row_for_the_others() {
    for (n, height) in [(4, 0.4), (5, 0.35), (8, 0.4)] {
        for low in 0..n {
            let lows = [low, (low + 1) % n];
            let high = (0..n).filter(|k| !lows.contains(k)).collect();
            one_row(&arms(n, height, &lows, 0.25), &high);
        }
    }
}

/// Only one arm over the tolerance: its row is on its own faces. It was marked on every arm, with a
/// text that named no places.
#[test]
fn a_step_on_one_arm_is_marked_on_that_arm_only() {
    for (n, height) in [
        (4, 0.35),
        (4, 0.4),
        (5, 0.35),
        (5, 0.4),
        (8, 0.35),
        (8, 0.4),
    ] {
        for high in 0..n {
            one_row(&arms(n, 0.25, &[high], height), &BTreeSet::from([high]));
        }
    }
}

/// Whatever number of arms is over the tolerance, no arm under it is marked and no arm over it is
/// left out.
#[test]
fn the_marked_arms_are_the_arms_over_the_tolerance() {
    for n in [5, 6, 7] {
        for bits in 1..(1u32 << (n - 1)) {
            let high: BTreeSet<usize> = (0..n).filter(|k| bits >> k & 1 == 1).collect();
            let heights: Vec<f64> = (0..n)
                .map(|k| if high.contains(&k) { 0.4 } else { 0.25 })
                .collect();
            let rows = rows(&heights);
            let marked: BTreeSet<usize> = rows.iter().flat_map(|r| r.1.clone()).collect();
            assert_eq!(marked, high, "{heights:?}: {rows:#?}");
            assert!(rows.len() <= high.len(), "{heights:?}: {rows:#?}");
        }
    }
}
