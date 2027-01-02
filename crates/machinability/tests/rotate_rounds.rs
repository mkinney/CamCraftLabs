//! Parts with a round face that a tool reaches only in part from the side, and a slot or a pocket in other
//! sides (CamCraftLabs#1642). One way up then leaves some places open, or a sharp corner, while a setup from
//! each of two or three sides makes the whole part: that set is what the hint names.
//! Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/rounds.rs"]
mod rounds;
#[path = "common/shapes.rs"]
mod shapes;

use cells::Box3;
use laid::{from, open, stops, untrue, upright};
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::{Rotation, advise, rate};
use machinability::settings::{parse_directions, six_axes};
use machinability::{Settings, analyze};
use rounds::{Round, Turned, block, boss, cone, dome, pocket, rounded};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};

const TOP: V = [0.0, 0.0, 1.0];
const RIGHT: V = [1.0, 0.0, 0.0];
const FRONT: V = [0.0, -1.0, 0.0];
const BOTTOM: V = [0.0, 0.0, -1.0];
const LEFT: V = [-1.0, 0.0, 0.0];

/// A plate with a feature in the middle of its top.
fn plate(size: V, cut: &[Box3], top: Vec<Turned>, others: Vec<Round>) -> Brep {
    let mut rounds = others;
    let (up, by) = (TOP, [0.0; 2]);
    rounds.push(Round { up, by, faces: top });
    block(size, cut, &rounds)
}

/// A slot `high` high and `deep` deep in the middle of the right end, through the plate along Y.
fn end_slot(size: V, high: f64, deep: f64) -> Box3 {
    let (low, middle) = (size[0] - deep, size[2] / 2.0);
    [
        [low, 0.0, middle - high / 2.0],
        [size[0], size[1], middle + high / 2.0],
    ]
}

/// The hint for the part, held against the judge.
fn judged(b: &Brep, name: &str) -> Option<Rotation> {
    let s = Settings::default();
    let mut a = rate("part", b, &s).expect("rate");
    let hint = a.rotate.take();
    let bad = untrue(b, &a, &json!(hint), &s);
    assert_eq!(bad, Vec::<String>::new(), "{name}");
    hint
}

/// The plate of the review: 80 x 60 x 20 mm, a boss 30 mm across and 10 mm high, a slot 8 mm high and 6 mm deep
/// through its right end.
fn reviewed() -> Brep {
    let size = [80.0, 60.0, 20.0];
    plate(size, &[end_slot(size, 8.0, 6.0)], boss(30.0, 10.0), vec![])
}

#[test]
fn a_boss_and_a_slot_take_a_setup_each() {
    let b = reviewed();
    let want = 80.0 * 60.0 * 20.0 - 8.0 * 6.0 * 60.0 + 225.0 * std::f64::consts::PI * 10.0;
    assert!((b.volume / want - 1.0).abs() < 0.001, "{}", b.volume);
    // From the right side alone all but the boss can be made; with the top, the whole part.
    let s = Settings::default();
    let right = from(&b, &[RIGHT], &s);
    assert!(!stops(&right) && !open(&right).is_empty());
    let hint = judged(&b, "the plate of the review").expect("hint");
    let needs = hint.needs.as_ref().expect("needs");
    assert_eq!((&needs.directions[..], needs.made), ("+z,+x", true));
    let want = format!(
        "No single way up helps. It can be made with a setup from each of these sides: top, right ({}).",
        needs.verdict
    );
    assert_eq!(hint.text, want);
    assert!(hint.complete && hint.sides.is_empty());
}

/// Five sizes of it: the plate, the boss and the slot. Each needs the top and the right.
#[test]
fn a_boss_and_a_slot_of_other_sizes_take_a_setup_each() {
    let sizes = [
        ([80.0, 60.0, 20.0], 30.0, 8.0),
        ([80.0, 60.0, 20.0], 20.0, 10.0),
        ([100.0, 70.0, 30.0], 40.0, 12.0),
        ([80.0, 60.0, 40.0], 30.0, 20.0),
        ([90.0, 60.0, 25.0], 25.0, 9.0),
    ];
    for (size, wide, high) in sizes {
        let name = format!("{size:?} {wide} {high}");
        let slot = end_slot(size, high, 6.0);
        let b = plate(size, &[slot], boss(wide, 10.0), vec![]);
        let hint = judged(&b, &name).expect("hint");
        let needs = hint.needs.expect("needs");
        assert_eq!((&needs.directions[..], needs.made), ("+z,+x", true));
    }
}

/// The plate of the review laid on each of its sides. With the slot up no place is wholly out of reach, so the
/// check does not call it impossible and there is no hint; on the other five the hint names two sides.
#[test]
fn the_plate_on_each_of_its_sides_names_a_set_that_makes_it() {
    for up in six_axes() {
        let b = upright(&reviewed(), up);
        let hint = judged(&b, &format!("{up:?}"));
        assert_eq!(hint.is_none(), up == RIGHT, "{up:?}");
        let Some(hint) = hint else {
            continue;
        };
        let needs = hint.needs.as_ref().expect("needs");
        assert!(
            needs.made && needs.sides.len() == 2,
            "{up:?}: {}",
            hint.text
        );
        assert!(hint.complete && hint.faces.is_empty(), "{up:?}");
    }
}

/// What the top, a second and a third side have: a name, the cuts and the round features.
type Family = (String, Vec<Box3>, Vec<Round>, Vec<Turned>, Vec<V>);

const SIZE: V = [90.0, 70.0, 40.0];

/// 32 parts: a boss, a dome, a cone or a boss with a round at its top; a slot or a round pocket in the right
/// side; and nothing, a slot in the bottom, or a round pocket in the front or in the left side.
fn families() -> Vec<Family> {
    let tops = || {
        [
            ("boss", boss(30.0, 10.0)),
            ("dome", dome(30.0)),
            ("cone", cone(30.0, 10.0)),
            ("rounded", rounded(30.0, 10.0, 3.0)),
        ]
    };
    let hole = |up: V| Round {
        up,
        by: [0.0; 2],
        faces: pocket(16.0, 6.0),
    };
    let mut all = Vec::new();
    for (name, top) in tops() {
        for second in ["slot", "pocket"] {
            for third in ["none", "slot", "pocket", "left pocket"] {
                let (mut cuts, mut rounds) = (Vec::new(), Vec::new());
                let mut ups = vec![TOP, RIGHT];
                match second {
                    "slot" => cuts.push(end_slot(SIZE, 12.0, 6.0)),
                    _ => rounds.push(hole(RIGHT)),
                }
                match third {
                    "slot" => {
                        cuts.push([[30.0, 0.0, 0.0], [46.0, SIZE[1], 6.0]]);
                        ups.push(BOTTOM);
                    }
                    "pocket" | "left pocket" => {
                        let up = if third == "pocket" { FRONT } else { LEFT };
                        rounds.push(hole(up));
                        ups.push(up);
                    }
                    _ => {}
                }
                let name = format!("{name}, {second}, {third}");
                all.push((name, cuts, rounds, top.clone(), ups));
            }
        }
    }
    all
}

/// Holds the hint of each of the families against the judge, on the sides that `lays` gives for its number: how
/// many parts the sides of their features make, how many hints there are, and how many of them name a set that
/// makes the whole part.
fn held(lays: impl Fn(usize) -> Vec<usize> + Sync) -> (usize, usize, usize) {
    let [next, made, hints, sets] = [0; 4].map(AtomicUsize::new);
    let all: Vec<(String, Brep, Vec<V>)> = families()
        .into_iter()
        .map(|(name, cuts, rounds, top, ups)| (name, plate(SIZE, &cuts, top, rounds), ups))
        .collect();
    let work = || {
        while let Some((name, b, ups)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            let n = all.iter().position(|x| x.0 == *name).expect("its number");
            // A setup from the side of each feature makes it. Not so where one looks along the slot: then the
            // check calls its corners sharp (CamCraftLabs#1663), and the judge alone says what is true.
            let there = from(b, ups, &Settings::default());
            let is_made = !stops(&there) && open(&there).is_empty();
            made.fetch_add(usize::from(is_made), Ordering::Relaxed);
            for side in lays(n) {
                let b = upright(b, six_axes()[side]);
                let Some(hint) = judged(&b, &format!("{name}, side {side}")) else {
                    continue;
                };
                hints.fetch_add(1, Ordering::Relaxed);
                let is_set = hint.needs.is_some_and(|n| n.made) && hint.faces.is_empty();
                assert!(
                    !is_made || hint.made || is_set,
                    "{name}, side {side}: {}",
                    hint.text
                );
                sets.fetch_add(usize::from(is_set), Ordering::Relaxed);
            }
        }
    };
    std::thread::scope(|threads| {
        let all: Vec<_> = (0..4).map(|_| threads.spawn(work)).collect();
        all.into_iter().for_each(|t| t.join().expect("a part"));
    });
    (made.into_inner(), hints.into_inner(), sets.into_inner())
}

#[test]
fn a_round_face_and_cuts_in_other_sides_name_a_set_that_makes_it() {
    let (made, hints, sets) = held(|n| vec![n % 6]);
    println!("{made} made, {hints} hints, {sets} with a set");
    assert!(
        made >= 28 && hints >= 24 && sets >= 16,
        "{made} {hints} {sets}"
    );
}

/// The same on all six sides.
#[test]
#[ignore = "takes minutes"]
fn a_round_face_and_cuts_on_every_side_name_a_set_that_makes_it() {
    let (made, hints, sets) = held(|_| (0..6).collect());
    println!("{made} made, {hints} hints, {sets} with a set");
}

/// With a face that could not be read nobody knows what a tool reaches (CamCraftLabs#1630): no hint, also when
/// another finding stops the part.
#[test]
fn a_part_with_an_unread_face_gets_no_hint() {
    let s = Settings::default();
    let b = reviewed();
    let mut a = analyze("part", &b, &s).expect("analyze");
    assert!(advise("part", &b, &a, &s, &|_| true).is_ok_and(|t| t.is_some()));
    a.unread = vec![0];
    assert_eq!(advise("part", &b, &a, &s, &|_| true), Ok(None));
}

/// A search that is stopped after any number of steps: a hint that leaves something open says that not all was
/// tried, and none says that the part cannot be made.
#[test]
fn a_search_that_is_cut_short_says_so() {
    let s = Settings::default();
    let b = reviewed();
    let a = analyze("part", &b, &s).expect("analyze");
    let whole = parse_directions("+z,+x").expect("directions");
    let mut is_named = false;
    for steps in 0..40 {
        let asked = AtomicUsize::new(0);
        let go_on = |_| asked.fetch_add(1, Ordering::Relaxed) < steps;
        let hint = advise("part", &b, &a, &s, &go_on).expect("advise");
        let hint = hint.expect("hint");
        let set = hint.needs.as_ref().filter(|n| n.made);
        let set = set.map(|n| parse_directions(&n.directions).expect("directions"));
        is_named = set.as_ref() == Some(&whole);
        let ended = "Not every way was tried: that takes too long for this part.";
        assert!(
            is_named || hint.text.ends_with(ended),
            "{steps}: {}",
            hint.text
        );
        assert_eq!(hint.complete, !hint.text.contains(ended), "{steps}");
        assert!(!hint.text.contains("cannot be made as designed"), "{steps}");
    }
    assert!(is_named);
}
