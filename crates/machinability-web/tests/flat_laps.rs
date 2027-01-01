//! Whether the legs of a bent sheet lie on each other in the flat (CamCraftLabs#1629): the corner that
//! two legs share at a square bend is no overlap, and a real overlap is found on short and on long legs.
//! Provenance: our own tests; the right answers come from the way the parts are built.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::strips::{Fold, Strip};
use stepgen::walls::{Walls, wide_head};

/// Whether the part gets the sheet finding and the verdict that goes with it; its volume is checked
/// first, so that a part built wrong does not count.
fn is_sheet(name: &str, text: &str, volume: Option<f64>) -> bool {
    let b = step::read(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    if let Some(v) = volume {
        // The reader's volume is that of a mesh: a round bend of a small strip is a little off.
        assert!((b.volume - v).abs() < 1e-2 * v, "{name}: {} {v}", b.volume);
    }
    let a = analyze("part", &b, &Settings::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
    let found = a.report.findings.iter();
    let found = found.filter(|f| f.rule_id == "MACH-SHEET-PART").count() > 0;
    assert_eq!(found, a.verdict.contains("bent from sheet"), "{name}");
    found
}

/// A strip of 2 mm with a round bend of 90 degrees and, the other way, a square one.
fn with_square(angle: f64) -> Strip {
    let fold = |angle, radius, square| Fold {
        angle,
        radius,
        square,
    };
    Strip {
        t: 2.0,
        wide: 40.0,
        legs: vec![40.0, 50.0, 30.0],
        folds: vec![fold(90.0, 2.0, false), fold(-angle, 0.0, true)],
        holes: Vec::new(),
    }
}

#[test]
fn a_sharp_fold_with_a_square_outside_stays_sheet() {
    for angle in [60.0, 90.0, 105.0, 120.0, 135.0, 150.0] {
        let s = with_square(angle);
        assert!(s.is_clear());
        let name = format!("{angle} degrees");
        assert!(is_sheet(&name, &s.step(), Some(s.volume())), "{name}");
    }
}

/// A leg that is folded back on its neighbour lies beside it in the flat.
#[test]
fn a_hem_stays_sheet() {
    let mut s = with_square(120.0);
    s.legs.push(10.0);
    s.folds.push(Fold {
        angle: 178.0,
        radius: 0.6,
        square: false,
    });
    assert!(is_sheet("hem", &s.step(), Some(s.volume())));
}

#[test]
fn the_size_of_the_legs_does_not_hide_an_overlap() {
    for long in [60.0, 100.0, 200.0, 300.0, 500.0, 2000.0] {
        // A disc of 2 mm fits into a square of 4 mm: at a wall of 12.6 mm.
        for (high, sheet) in [
            (6.0, true),
            (12.0, true),
            (13.0, false),
            (16.0, false),
            (30.0, false),
        ] {
            let mut w = Walls::like_the_test(long, high);
            for second_square in [false, true] {
                w.walls[1].square = second_square;
                let name = format!("{long} mm, walls of {high} mm, square: {second_square}");
                assert_eq!(w.is_sheet(), Some(sheet), "{name}");
                assert_eq!(
                    is_sheet(&name, &w.step(), Some(w.volume())),
                    sheet,
                    "{name}"
                );
            }
        }
    }
}

/// Holes, also near the square bend, change nothing.
#[test]
fn a_sharp_fold_with_holes_stays_sheet() {
    let mut s = with_square(135.0);
    let row = |leg: usize, n: usize| (0..n).map(move |i| (leg, [i as f64 * 9.0 + 5.0, 14.0], 2.0));
    s.holes = row(1, 5).chain(row(2, 3)).collect();
    assert!(is_sheet("holes", &s.step(), Some(s.volume())));
}

/// Two legs with a square bend between them that lie on each other somewhere else.
#[test]
fn neighbours_that_lie_on_each_other_away_from_their_bend_are_no_sheet() {
    for (head, sheet) in [(38.0, true), (44.0, true), (52.0, false), (90.0, false)] {
        assert_eq!(is_sheet("head", &wide_head(head), None), sheet, "{head}");
    }
}

fn random_strips(n: usize, mut seed: u64) {
    for i in 0..n {
        let s = Strip::any(&mut seed);
        // A strip is always one flat piece. Some have too much bend for the rule to know them as
        // sheet at all; those with long legs it must know.
        let long = s.legs.iter().all(|l| *l > 12.0 * s.t);
        let found = is_sheet(&format!("strip {i}"), &s.step(), Some(s.volume()));
        assert!(found || !long, "strip {i}: {s:?}");
    }
}

fn random_walls(n: usize, mut seed: u64) {
    for i in 0..n {
        let w = Walls::any(&mut seed);
        let found = is_sheet(&format!("walls {i}"), &w.step(), Some(w.volume()));
        if w.is_sheet() == Some(false) {
            assert!(!found, "walls {i}: {:?} {w:?}", w.lap());
        }
    }
}

#[test]
fn random_parts_get_the_answer_of_their_construction() {
    random_strips(40, 1629);
    random_walls(40, 1647);
}

/// The same for many more: `cargo test --release -p machinability-web --test flat_laps -- --ignored`.
#[test]
#[ignore = "some minutes without --release"]
fn many_random_parts_get_the_answer_of_their_construction() {
    random_strips(400, 1);
    random_walls(400, 2);
}
