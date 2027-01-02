//! Blocks with a slot through each of two or three sides (CamCraftLabs#1642). Seen from its end a slot has
//! sharp corners, so from one side a tool can reach every place of the part and still not make it; with a
//! setup from the side of each slot it can be made. "Cannot be made as designed" is said only when no set of
//! sides makes the part. Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/shapes.rs"]
mod shapes;

use cells::Box3;
use laid::{from, stops, untrue};
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::{Rotation, rate};
use machinability::settings::{parse_directions, six_axes};
use machinability::{Analysis, Settings};
use serde_json::json;

const SIZE: V = [80.0, 60.0, 50.0];
const NEVER: &str = "cannot be made as designed";

/// A slot 16 mm wide and 10 mm deep in the middle of the side `up`, through the block along the axis `along`.
fn slot(up: V, along: usize) -> Box3 {
    let (mut lo, mut hi) = ([0.0; 3], SIZE);
    for k in 0..3 {
        if up[k] > 0.5 {
            lo[k] = SIZE[k] - 10.0;
        } else if up[k] < -0.5 {
            hi[k] = 10.0;
        } else if k != along {
            (lo[k], hi[k]) = (SIZE[k] / 2.0 - 8.0, SIZE[k] / 2.0 + 8.0);
        }
    }
    [lo, hi]
}

fn axis(d: V) -> usize {
    (0..3).find(|k| d[*k].abs() > 0.5).expect("an axis")
}

/// The check from the top and its hint, held against the judge.
fn judged(b: &Brep, name: &str) -> (Analysis, Option<Rotation>) {
    let s = Settings::default();
    let mut a = rate("part", b, &s).expect("rate");
    let hint = a.rotate.take();
    let bad = untrue(b, &a, &json!(hint), &s);
    assert_eq!(bad, Vec::<String>::new(), "{name}");
    (a, hint)
}

/// The block of the triage: a slot in the top along X, one in the right side along Y. Each is cut from its
/// own side.
#[test]
fn two_slots_in_neighbouring_sides_take_a_setup_each() {
    let b = cells::without(SIZE, &[slot([0.0, 0.0, 1.0], 0), slot([1.0, 0.0, 0.0], 1)]);
    let (_, hint) = judged(&b, "top and right");
    let hint = hint.expect("hint");
    let needs = hint.needs.as_ref().expect("needs");
    assert_eq!((&needs.directions[..], needs.made), ("+z,+x", true));
    let want = format!(
        "No single way up helps. It can be made with a setup from each of these sides: top, right ({}).",
        needs.verdict
    );
    assert_eq!(hint.text, want);
    assert!(hint.complete && hint.sides.is_empty() && hint.gone.is_empty());
}

/// A block with a slot in each of the sides `ups`; the bit `n` of `runs` says along which of its two axes the
/// slot in the side `n` runs. Whether the hint, held against the judge, names a set of sides that makes it.
fn is_named(ups: &[V], runs: usize) -> bool {
    let along = |n: usize, d: V| {
        let mut free = (0..3).filter(|k| *k != axis(d));
        free.nth(runs >> n & 1).expect("an axis")
    };
    let slots = ups.iter().enumerate().map(|(n, d)| slot(*d, along(n, *d)));
    let b = cells::without(SIZE, &slots.collect::<Vec<_>>());
    let name = format!("{ups:?} {runs:b}");
    let (a, hint) = judged(&b, &name);
    // From the sides of the slots it can be made, or the check stops it from there too.
    if !stops(&a) || stops(&from(&b, ups, &Settings::default())) {
        return false;
    }
    let hint = hint.expect("hint");
    assert!(hint.complete, "{name}: {}", hint.text);
    assert!(!hint.text.contains(NEVER), "{name}: {}", hint.text);
    hint.needs.is_some_and(|n| n.made)
}

/// How many of the blocks have a hint that names a set of sides; four at the same time.
fn named(blocks: &[(Vec<V>, usize)]) -> usize {
    let of = |all: &[(Vec<V>, usize)]| {
        all.iter()
            .filter(|(ups, runs)| is_named(ups, *runs))
            .count()
    };
    std::thread::scope(|threads| {
        let parts = blocks.chunks(blocks.len().div_ceil(4));
        let all: Vec<_> = parts.map(|p| threads.spawn(move || of(p))).collect();
        all.into_iter().map(|t| t.join().expect("blocks")).sum()
    })
}

/// 24 blocks: each two sides that are not opposite, with the slots along two choices of axes.
#[test]
fn slots_in_two_neighbouring_sides_name_the_sides_that_make_it() {
    let six = six_axes();
    let mut blocks = Vec::new();
    for (n, a) in six.iter().enumerate() {
        for b in six[n + 1..].iter().filter(|b| axis(**b) != axis(*a)) {
            blocks.extend([1, 3].map(|runs| (vec![*a, *b], runs)));
        }
    }
    assert_eq!((blocks.len(), named(&blocks)), (24, 12));
}

#[test]
fn slots_in_three_sides_name_the_sides_that_make_it() {
    let ups = parse_directions("+z,+x,-z").expect("directions");
    let blocks = [0, 1, 4, 5].map(|runs| (ups.clone(), runs));
    assert_eq!(named(&blocks), 4);
}

/// All six sides offered at once (CamCraftLabs#1663): the check plans the same two setups as with
/// `+z,+x` alone, and a corner that no setup uses is not counted, so the part rates the same and
/// nothing says "along back".
#[test]
fn six_sides_count_no_corner_that_no_setup_uses() {
    let b = cells::without(SIZE, &[slot([0.0, 0.0, 1.0], 0), slot([1.0, 0.0, 0.0], 1)]);
    let s = &Settings::default();
    let two = from(&b, &parse_directions("+z,+x").expect("directions"), s);
    let six = from(&b, &six_axes(), s);
    let sharp = |a: &Analysis| {
        a.report
            .findings
            .iter()
            .filter(|f| f.rule_id == "MACH-SHARP-CORNER")
            .count()
    };
    assert_eq!(sharp(&two), 0);
    assert_eq!(sharp(&six), 0, "{}", six.verdict);
    assert_eq!(six.score, two.score);
    assert_eq!(six.setup_directions, two.setup_directions);
    assert!(!stops(&six));
}
