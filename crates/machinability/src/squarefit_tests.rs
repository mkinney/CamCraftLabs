//! Tests of when the corner relief goes first (CamCraftLabs#1285): the square ends of a body, a
//! part that would stand on the round, and the order of the advice.

use super::*;
use crate::{Analysis, analyze, reader};

fn part(name: &str) -> Brep {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    reader::load(&p).expect("load")
}

fn rated(name: &str, s: &Settings) -> Analysis {
    analyze(name, &part(name), s).expect("analyze")
}

/// The reason and the fixes of the first sharp corner.
fn advice(a: &Analysis) -> (String, Vec<String>) {
    let f = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == crate::fix::SHARP_CORNER)
        .expect("a sharp corner");
    let fixes = f.suggestions.iter().map(|g| g.fix.clone()).collect();
    (f.why.text.clone(), fixes)
}

#[test]
fn a_square_part_stands_on_the_round_unless_it_is_loose_enough() {
    let on = |gap: f64| {
        let end = [20.0 - 2.0 * gap, 20.0 - 2.0 * gap];
        stands_on_round(end, [Some(20.0), Some(20.0)], 3.9)
    };
    assert!(on(0.0) && on(0.05));
    // The corner of the part clears the round from r (1 - 1 / sqrt 2) = 1.142 mm on.
    assert!(on(1.14) && !on(1.15));
    // It does not go in at all.
    assert!(!on(-0.1));
    // One end open: a bar as wide as the slot stands on it, turned either way.
    assert!(stands_on_round([50.0, 19.9], [None, Some(20.0)], 3.9));
    assert!(stands_on_round([19.9, 50.0], [None, Some(20.0)], 3.9));
    assert!(!stands_on_round([50.0, 40.0], [None, Some(20.0)], 3.9));
    assert!(!stands_on_round([19.9, 19.9], [None, None], 3.9));
}

/// The outer faces of a block are square ends; the face with the pocket in it is not, nor the
/// floor of the pocket, whose corners look inwards.
#[test]
fn the_square_ends_are_the_outside_faces_with_four_sharp_corners() {
    let mut got: Vec<[i64; 2]> = square_ends(&part("sharp_corner"))
        .iter()
        .map(|[a, b]| {
            let (a, b) = (a.round() as i64, b.round() as i64);
            [a.min(b), a.max(b)]
        })
        .collect();
    got.sort_unstable();
    assert_eq!(got, [[20, 40], [20, 40], [20, 60], [20, 60], [40, 60]]);
}

/// The round stays the first offer for a plain pocket.
#[test]
fn a_plain_pocket_gets_the_round_first_and_then_the_relief() {
    let a = rated("sharp_corner", &Settings::default());
    let (why, fixes) = advice(&a);
    assert!(!why.contains("corner relief"), "{why}");
    let relief = fixes.iter().position(|f| f.contains("corner relief"));
    assert!(relief.is_some_and(|i| i > 0), "{fixes:?}");
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| !goes_first(f, relief_advice().as_deref()))
    );
}

#[test]
fn the_intent_and_a_deep_closed_pocket_put_the_relief_first() {
    let square = Settings {
        square_fit: Some(true),
        ..Settings::default()
    };
    // The pocket is 8 mm deep, more than 4 x a 1.8 mm tool.
    let short = Settings {
        tool_min_radius: 0.9,
        ..Settings::default()
    };
    for (s, says) in [
        (&square, "Something square goes in here"),
        (
            &short,
            "The pocket is 8.0 mm deep, more than 4 x the smallest tool (1.80 mm)",
        ),
    ] {
        let a = rated("sharp_corner", s);
        let (why, fixes) = advice(&a);
        assert!(why.contains(says), "{why}");
        assert!(fixes[0].contains("corner relief"), "{fixes:?}");
        let sharp = |f: &&findings::Finding| f.rule_id == crate::fix::SHARP_CORNER;
        assert!(
            a.report
                .findings
                .iter()
                .filter(sharp)
                .all(|f| goes_first(f, relief_advice().as_deref()))
        );
    }
    // Both are offered with one sentence each on when to take which.
    let (why, _) = advice(&rated("sharp_corner", &short));
    assert!(
        why.contains("Take the round when nothing square has to fit"),
        "{why}"
    );
    assert!(
        why.contains("Take the corner relief when a square part goes in"),
        "{why}"
    );
}
