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
    rows_of(heights, 10.0)
}

/// As [`rows`], for arms of this width (mm). Wide arms start further out, so that they stay apart.
fn rows_of(heights: &[f64], width: f64) -> Vec<(String, BTreeSet<usize>)> {
    let arms = |faces: BTreeSet<usize>| faces.iter().map(|f| f / ARM_FACES).collect();
    let rows = marks_of(heights, width, &vec![0.0; heights.len()]);
    rows.into_iter().map(|(t, f)| (t, arms(f))).collect()
}

/// The text and the faces of each row, for arms whose ramps start this much (mm) further out.
fn marks_of(heights: &[f64], width: f64, late: &[f64]) -> Vec<(String, BTreeSet<usize>)> {
    let outline = |(height, late): (&f64, &f64)| {
        let t = 2.0 + height;
        let ramp = [[2.4 + late, t], [2.0 + late, 2.0]];
        vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            ramp[0],
            ramp[1],
            [0.0, 2.0],
        ]
    };
    let outlines: Vec<_> = heights.iter().zip(late).map(outline).collect();
    let start = f64::max(20.0, width + 5.0);
    marks(&outlines, width, [start, 0.0, 0.0])
}

/// The text and the faces of each row, for arms of these outlines, evenly spaced about Z. The first
/// arm is moved by `at`.
fn marks(outlines: &[Vec<[f64; 2]>], width: f64, at: [f64; 3]) -> Vec<(String, BTreeSet<usize>)> {
    let mut part = empty();
    for (k, outline) in outlines.iter().enumerate() {
        let corners: Vec<_> = outline.iter().map(|p| (*p, 0.0)).collect();
        let mut arm = empty();
        add_moved(&mut arm, &prism(&corners, width), at);
        let turn = 360.0 / outlines.len() as f64 * k as f64;
        add_moved(&mut part, &turned(&arm, turn, 0.0), [0.0; 3]);
    }
    assert_eq!(part.faces.len(), (outlines[0].len() + 2) * outlines.len());
    let c = mold::check("arms", &part, &Settings::default()).expect("the part checks");
    let all = c.report.findings.iter().zip(&c.marks);
    all.filter(|(f, _)| f.rule_id == "MOLD-WALL-UNIFORM")
        .map(|(f, m)| (f.what.clone(), m.faces.iter().copied().collect()))
        .collect()
}

/// `n` arms of `height`, but `odd` at the arms `at`.
fn arms(n: usize, height: f64, at: &[usize], odd: f64) -> Vec<f64> {
    let of = |k: usize| if at.contains(&k) { odd } else { height };
    (0..n).map(of).collect()
}

/// The part gives one row, for `high` and no other arm.
fn one_row(heights: &[f64], high: &BTreeSet<usize>) {
    one_row_of(heights, 10.0, high);
}

/// As [`one_row`], for arms of this width (mm).
fn one_row_of(heights: &[f64], width: f64, high: &BTreeSet<usize>) {
    let rows = rows_of(heights, width);
    assert_eq!(rows.len(), 1, "{heights:?}, {width} mm: {rows:#?}");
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

/// A step runs along the whole width of an arm, and its samples lie all along it, with gaps wider
/// than the reach on some arms. On arms of 8, 12, 16 and 40 mm the step gave the row of its places
/// and more rows for the same places, or for single arms.
#[test]
fn the_width_of_the_arms_gives_no_more_rows() {
    for (n, height) in [(4, 0.4), (4, 0.35), (5, 0.4), (5, 0.35)] {
        for width in [8.0, 12.0, 16.0, 20.0, 25.0, 40.0] {
            // These arms have no round face, so the axis is the middle of their surface, and a low
            // arm moves it. On this one part the step then stands on no other arm: a row per arm.
            let off = |low: usize| (n, height, width, low) == (4, 0.4, 8.0, 0);
            for low in (0..n).filter(|&k| !off(k)) {
                let high = (0..n).filter(|&k| k != low).collect();
                one_row_of(&arms(n, height, &[low], 0.25), width, &high);
            }
        }
    }
}

/// Every second arm of six is a pattern of its own, on the same arms as the row of the five: it
/// joins that row, with its faces.
#[test]
fn a_smaller_pattern_of_the_same_step_joins_the_row() {
    for width in [6.0, 14.0, 20.0, 40.0] {
        for low in 0..6 {
            let high = (0..6).filter(|&k| k != low).collect();
            one_row_of(&arms(6, 0.4, &[low], 0.25), width, &high);
        }
    }
}

/// A row that joins brings its faces: the step is marked on the same faces of each arm, the flat
/// under it (0) and the two above it (2 and 4).
#[test]
fn a_row_that_joins_brings_its_faces() {
    let rows = marks_of(&arms(3, 0.35, &[1], 0.25), 10.0, &[0.0; 3]);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0].1, BTreeSet::from([0, 2, 4, 16, 18, 20]));
}

/// The low arm's ramp starts 0.1 mm further out, so the row is made with a sample of 0.34 mm. The
/// samples of 0.35 mm are the same step: they join, and the row shows one of them.
#[test]
fn a_little_larger_sample_joins_and_is_shown() {
    let rows = marks_of(&arms(3, 0.35, &[2], 0.25), 14.0, &[0.0, 0.0, 0.1]);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    let what = &rows[0].0;
    assert!(what.contains("from 2.35 to 2.00 mm"), "{what}");
    assert!(what.contains("of 0.34 to 0.35 mm is found at 2 places"));
}

/// The rows of arms with two steps each: `a` mm over the 2 mm wall, `flat` mm of level wall, and `b`
/// mm more. For the walls of a row, the arms that all such rows mark, and their texts.
fn two_steps(arms: &[(f64, f64)], width: f64, flat: f64) -> impl Fn(&str) -> (Vec<usize>, String) {
    let outline = |&(a, b): &(f64, f64)| {
        let (mid, top, x) = (2.0 + a, 2.0 + a + b, 2.4 + flat);
        let lower = [[2.4, mid], [2.0, 2.0], [0.0, 2.0]];
        let mut all = vec![
            [0.0, 0.0],
            [14.3, 0.0],
            [14.3, top],
            [x + 0.4, top],
            [x, mid],
        ];
        all.extend(lower);
        all
    };
    let outlines: Vec<_> = arms.iter().map(outline).collect();
    let rows = marks(&outlines, width, [width + 6.0, width / 2.0, 0.0]);
    move |walls| {
        let rows = rows.iter().filter(|r| r.0.contains(walls));
        let on: BTreeSet<usize> = rows
            .clone()
            .flat_map(|r| r.1.iter().map(|f| f / 10))
            .collect();
        let texts: Vec<&str> = rows.map(|r| r.0.as_str()).collect();
        (on.into_iter().collect(), texts.join("\n"))
    }
}

/// Two steps one above the other on the same arms are two rows, though the level wall between them
/// is no longer than the reach of a sample. The lower one was in the row of the upper one, which did
/// not name it.
#[test]
fn two_steps_on_the_same_arms_are_both_named() {
    let arms = [(0.38, 0.42), (0.26, 0.28), (0.38, 0.42), (0.38, 0.42)];
    for width in [10.0, 14.0, 16.0, 20.0] {
        let rows = two_steps(&arms, width, 5.0);
        for walls in ["from 2.38 to 2.00 mm", "from 2.80 to 2.38 mm"] {
            let (on, texts) = rows(walls);
            assert_eq!(on, [0, 2, 3], "{width} mm, {walls}: {texts}");
        }
    }
}

/// The two steps are not in one group from the start either: the lower one was not named on this part.
#[test]
fn two_steps_are_not_grouped_together() {
    let arms = [(0.35, 0.37), (0.29, 0.38), (0.3, 0.33), (0.33, 0.4)];
    let (on, texts) = two_steps(&arms, 13.0, 2.0)("from 2.35 to 2.00 mm");
    assert_eq!(on, [0, 3], "{texts}");
}

/// The lower step is on every arm and the upper one is low on the last arm: the row of the lower
/// step keeps all its places, and the upper one is named. They were one row, which marked every arm
/// and counted one too few.
#[test]
fn a_step_on_every_arm_does_not_join_a_row_of_fewer_arms() {
    for (n, width, flat) in [(4, 10.0, 2.0), (4, 6.0, 4.5), (5, 6.0, 4.5)] {
        let of = |k: usize| (0.4, if k + 1 == n { 0.25 } else { 0.4 });
        let arms: Vec<_> = (0..n).map(of).collect();
        let rows = two_steps(&arms, width, flat);
        let (_, lower) = rows("from 2.40 to 2.00 mm");
        let places = format!("found at {n} places, every");
        assert!(lower.contains(&places), "{n} arms, {width} mm: {lower}");
        let (on, upper) = rows("from 2.80 to 2.40 mm");
        assert_eq!(on.len(), n - 1, "{n} arms, {width} mm: {upper}");
    }
}

/// The lower step is on every second arm and the upper one on five of six: both are named, though
/// each arm of the lower one is an arm of the upper one.
#[test]
fn a_smaller_pattern_of_another_step_keeps_its_row() {
    let of = |k: usize| {
        (
            if k.is_multiple_of(2) { 0.4 } else { 0.27 },
            if k == 1 { 0.27 } else { 0.4 },
        )
    };
    let arms: Vec<_> = (0..6).map(of).collect();
    for (width, flat) in [(10.0, 2.0), (14.0, 5.0), (24.0, 4.0)] {
        let rows = two_steps(&arms, width, flat);
        let (on, lower) = rows("from 2.40 to 2.00 mm");
        assert_eq!(on, [0, 2, 4], "{width} mm: {lower}");
        let (on, upper) = rows("from 2.67 to 2.27 mm");
        assert_eq!(on, [0, 2, 3, 4, 5], "{width} mm: {upper}");
    }
}

/// One step on five arms, at the tolerance on one of them. The row of all five does not join the row
/// that leaves this arm out: samples on different arms each reached a place of that row, and none of
/// them asked for the fifth arm.
#[test]
fn a_pattern_joins_only_when_each_of_its_turns_is_a_place() {
    let arm = |h: &f64| {
        let t = 2.0 + h;
        vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4, t],
            [2.0, 2.0],
            [0.0, 2.0],
        ]
    };
    let parts = [
        (12.0, [0.45, 0.34, 0.3, 0.31, 0.39]),
        (15.0, [0.37, 0.3, 0.42, 0.37, 0.31]),
    ];
    for (width, heights) in parts {
        let outlines: Vec<_> = heights.iter().map(arm).collect();
        let rows = marks(&outlines, width, [width + 4.0, width / 2.0, 0.0]);
        let all = |r: &(String, BTreeSet<usize>)| r.0.contains("found at 5 places, every");
        assert!(rows.iter().any(all), "{heights:?}: {rows:#?}");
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
