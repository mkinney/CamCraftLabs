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
    rows_with_ramp(arms, 0.4)
}

/// The rows of `rows`, with ramps `ramp` mm long.
fn rows_with_ramp(arms: &[(f64, f64)], ramp: f64) -> Vec<String> {
    let outline = |&(height, out): &(f64, f64)| {
        let t = 2.0 + height;
        vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.0 + ramp + out, t],
            [2.0 + out, 2.0],
            [0.0, 2.0],
        ]
    };
    rows_of(&arms.iter().map(outline).collect::<Vec<_>>())
}

/// The rows of a part with an arm for each outline (along the arm, up), evenly spaced about Z.
fn rows_of(arms: &[Vec<[f64; 2]>]) -> Vec<String> {
    let empty = || Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut part = empty();
    for (k, outline) in arms.iter().enumerate() {
        let mut arm = empty();
        let outline: Vec<_> = outline.iter().map(|&p| (p, 0.0)).collect();
        let plate = prism(&outline, 10.0);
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

/// `n` arms of `(height, 0.0)`, the arm `odd` with its own height and ramp start.
fn one_odd(n: usize, height: f64, odd: usize, arm: (f64, f64)) -> Vec<(f64, f64)> {
    let of = |k: usize| if k == odd { arm } else { (height, 0.0) };
    (0..n).map(of).collect()
}

/// The range of a like step runs from the lower arms to the higher one, whichever arm is the
/// higher one with the later ramp (CamCraftLabs#1098). The step turned onto the other arms stands
/// halfway up their ramps, which gave 0.36, 0.44 and 0.34 mm as the low ends.
#[test]
fn the_low_end_of_a_like_step_is_the_height_of_the_lower_arms() {
    for (n, height, late) in [(4, 0.52, (0.6, 0.2)), (3, 0.6, (0.65, 0.2))] {
        for odd in 0..n {
            let rows = rows(&one_odd(n, height, odd, late));
            let want = format!(
                "A like step of {height:.2} to {:.2} mm is found at {n} places",
                late.0
            );
            assert!(
                rows.iter().any(|r| r.contains(&want)),
                "{odd}: {want}: {rows:#?}"
            );
            let like = rows.iter().filter(|r| r.contains("like step")).count();
            assert_eq!(like, 1, "{odd}: {rows:#?}");
        }
    }
    for out in [0.0, 0.1, 0.2] {
        for odd in 0..6 {
            let rows = rows(&one_odd(6, 0.5, odd, (0.55, out)));
            let like: Vec<_> = rows.iter().filter(|r| r.contains("like step")).collect();
            assert!(!like.is_empty(), "{odd} {out}: {rows:#?}");
            let right = |r: &&String| r.contains("A like step of 0.50 to 0.55 mm");
            assert!(like.iter().all(right), "{odd} {out}: {rows:#?}");
        }
    }
}

/// The least and the greatest change that a row with places states: its range, or for "the same step"
/// the change between its two walls.
fn stated(row: &str) -> (f64, f64) {
    let number = |s: &str| s.trim().parse::<f64>().expect("a number");
    let between = |a: &str, b: &str| {
        let from = row.split_once(a).expect("the first word").1;
        let (lo, rest) = from.split_once(" to ").expect("two numbers");
        (number(lo), number(rest.split_once(b).expect("the end").0))
    };
    if row.contains("like step of") {
        return between("like step of", " mm is");
    }
    let (thick, thin) = between("the wall goes from", " mm within");
    (thick - thin, thick - thin)
}

/// Eleven arms with a long ramp and one under the tolerance (CamCraftLabs#1098): each row with places
/// states the height of the arms at both ends, wherever the low arm is. The low end was 0.63 to
/// 0.78 mm, and two samples on a 45 degree ramp gave a step of 0.86 mm on arms of 0.80 mm.
#[test]
fn a_long_ramp_keeps_the_height_of_the_arms() {
    for (height, ramp) in [(0.8, 0.8), (0.5, 0.8), (0.8, 1.2)] {
        for low in 0..12 {
            let rows = rows_with_ramp(&one_odd(12, height, low, (0.25, 0.0)), ramp);
            let places: Vec<_> = rows.iter().filter(|r| r.contains("places")).collect();
            assert!(!places.is_empty(), "{height} {ramp} {low}: {rows:#?}");
            for row in places {
                let (lo, hi) = stated(row);
                let right = |c: f64| (c - height).abs() <= 0.02 + 1e-9;
                assert!(right(lo) && right(hi), "{height} {ramp} {low}: {row}");
            }
        }
    }
}

/// Arms just over the tolerance (0.30 mm on a 2 mm wall) in turn with arms just under it are one
/// row for the arms over it (CamCraftLabs#1098); they gave 4 to 8 rows.
#[test]
fn arms_over_and_under_the_tolerance_in_turn_are_one_row() {
    for (n, over, under) in [
        (6, 0.35, 0.25),
        (12, 0.35, 0.25),
        (6, 0.4, 0.28),
        (12, 0.4, 0.28),
    ] {
        for first in 0..2 {
            let arm = |k: usize| (if k % 2 == first { over } else { under }, 0.0);
            let rows = rows(&(0..n).map(arm).collect::<Vec<_>>());
            assert_eq!(rows.len(), 1, "{n} {over} {under}: {rows:#?}");
            let places = format!("at {} places, every {:.1} degrees", n / 2, 720.0 / n as f64);
            assert!(rows[0].contains(&places), "{places}: {}", rows[0]);
        }
    }
}

/// Arms with a second step of `second` mm that starts `flat` mm after the ramp of the first one
/// (review of CamCraftLabs#1102). Returns the rows with places that go down to the 2 mm wall.
fn first_step_of_two(arms: &[(f64, f64)], second: f64, flat: f64) -> Vec<String> {
    let outline = |&(height, out): &(f64, f64)| {
        let (t, x) = (2.0 + height, 3.4 + flat);
        vec![
            [0.0, 0.0],
            [16.0, 0.0],
            [16.0, t + second],
            [x + 0.4, t + second],
            [x, t],
            [3.4 + out, t],
            [3.0 + out, 2.0],
            [0.0, 2.0],
        ]
    };
    let rows = rows_of(&arms.iter().map(outline).collect::<Vec<_>>());
    let first = |r: &String| r.contains("to 2.00 mm within") && r.contains("places");
    rows.into_iter().filter(first).collect()
}

/// The flat between two steps is a face of both, and one row can hold samples of both: the range is
/// still that of the step the row names, wherever the lower arm is. It said "the same step".
#[test]
fn a_second_step_does_not_hide_the_lower_arm() {
    // (With 2 mm between them the two steps of the other parts are found as one.)
    for (n, height, low, flats) in [
        (4, 0.6, 0.5, vec![2.0, 4.0]),
        (4, 0.8, 0.65, vec![4.0]),
        (6, 0.6, 0.5, vec![4.0]),
    ] {
        for flat in flats {
            for odd in 0..n {
                let rows = first_step_of_two(&one_odd(n, height, odd, (low, 0.0)), 0.6, flat);
                let want =
                    format!("A like step of {low:.2} to {height:.2} mm is found at {n} places");
                assert!(!rows.is_empty(), "{height} {flat} {odd}");
                let right = |r: &String| r.contains(&want);
                assert!(rows.iter().all(right), "{height} {flat} {odd}: {rows:#?}");
            }
        }
    }
}

/// The lower arm also has a later ramp, so the first step turned onto it misses its thick wall. The
/// samples of that arm show the step, so it is a place. It counted only by the second step.
#[test]
fn an_arm_whose_own_samples_show_the_step_is_a_place() {
    for n in [3, 4] {
        for odd in 0..n {
            let rows = first_step_of_two(&one_odd(n, 0.5, odd, (0.4, 0.15)), 0.5, 2.0);
            let places = format!("is found at {n} places");
            assert!(rows.iter().any(|r| r.contains(&places)), "{odd}: {rows:#?}");
        }
    }
}
