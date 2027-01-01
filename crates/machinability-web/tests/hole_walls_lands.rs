//! The land between two holes whose mouths have a round or a blunt cone (MACH-HOLE-EDGE,
//! CamCraftLabs#1618): the flat between the two rims is the shortest way between the holes, and it is
//! the wall, however slowly the mouths go down from it. A round is measured on its mesh: the land is
//! said as not measured, with its number. Each part is rated as it is, turned with its round walls in
//! halves, and both in a mirror; and once from a file in inches.
//! Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holepart::{Bore, Cut, End, Floored, Piece, Small, floored, part};
use holerate::{block, four_ways, numbers, plain_text, thin};
use machinability::Analysis;

const LANDS: [f64; 7] = [0.05, 0.3, 0.5, 0.7, 0.8, 0.9, 1.2];
const INCH: f64 = 25.4;

fn through(wall: Vec<[f64; 2]>) -> Bore {
    let end = End::Through;
    Bore { wall, end }
}

/// Two D6 holes with the rounds `q` at the top edge, `land` between the rounds; the numbers in the
/// file count `unit` mm.
fn rounds(q: [f64; 2], land: f64, unit: f64) -> String {
    let n = |x: f64| x / unit;
    let far = 6.0 + q[0] + q[1] + land;
    let hole = |x: f64, q: f64| Cut::Rounded {
        at: [n(x), n(25.0)],
        bore: through(vec![[0.0, n(3.0)], [n(20.0 - q), n(3.0)]]),
        round: n(q),
        from_top: true,
    };
    let cuts = [hole(20.0, q[0]), hole(20.0 + far, q[1])];
    part(block(n(60.0), n(50.0), n(20.0)), &cuts)
}

/// D4 sunk to D8 by a cone of `whole` degrees, and beside it the same or a plain D6.
fn cones(whole: f64, both: bool, land: f64, unit: f64) -> String {
    let n = |x: f64| x / unit;
    let deep = 2.0 / (whole / 2.0).to_radians().tan();
    let sunk = vec![[0.0, 2.0], [20.0 - deep, 2.0], [20.0, 4.0]];
    let (other, r) = if both {
        (sunk.clone(), 4.0)
    } else {
        (vec![[0.0, 3.0], [20.0, 3.0]], 3.0)
    };
    let hole = |x: f64, wall: Vec<[f64; 2]>| Cut::Bore {
        at: [n(x), n(20.0)],
        bore: through(wall.iter().map(|p| p.map(n)).collect()),
        from_top: true,
    };
    let cuts = [hole(20.0, sunk), hole(20.0 + 4.0 + r + land, other)];
    part(block(n(60.0), n(40.0), n(20.0)), &cuts)
}

/// The same numbers, and the file says that they are inches.
fn in_inches(text: &str) -> String {
    let mm = "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))";
    let inch = "(CONVERSION_BASED_UNIT('INCH',#1)LENGTH_UNIT()NAMED_UNIT(*))";
    assert!(text.contains(mm));
    text.replace(mm, inch)
}

/// The land is the least number that is told; a wall to a round is said, not judged.
fn is_said(at: &str, a: &Analysis, land: f64) {
    let (walls, said) = (thin(a), numbers(a));
    let all = format!("{at}: findings {walls:?}, not measured {said:?}");
    if land > 1.0 {
        assert!(walls.is_empty() && said.is_empty(), "{all}");
        return;
    }
    let least = said.iter().copied().fold(f64::MAX, f64::min);
    assert!((least - land).abs() < 0.011, "{all}");
    assert!(walls.iter().all(|w| *w > land), "{all}");
}

fn rounds_are_said(q: [f64; 2], lands: &[f64]) {
    for land in lands {
        for a in four_ways(&rounds(q, *land, 1.0)) {
            is_said(&format!("{q:?}, land {land}"), &a, *land);
        }
    }
}

#[test]
fn a_land_between_two_rounds_of_0_5() {
    rounds_are_said([0.5; 2], &LANDS);
}

#[test]
fn a_land_between_two_rounds_of_1() {
    rounds_are_said([1.0; 2], &LANDS);
}

#[test]
fn a_land_between_two_rounds_of_2() {
    rounds_are_said([2.0; 2], &LANDS);
}

#[test]
fn a_land_between_two_rounds_of_3() {
    rounds_are_said([3.0; 2], &LANDS);
}

#[test]
fn a_land_between_two_large_rounds_or_two_that_differ() {
    for q in [[6.0, 6.0], [8.0, 8.0], [0.5, 3.0], [8.0, 1.0]] {
        rounds_are_said(q, &[0.3, 0.9, 1.2]);
    }
}

#[test]
fn a_land_between_two_rounds_in_inches() {
    for q in [0.5, 1.0, 2.0, 3.0] {
        for land in LANDS {
            let a = plain_text(&in_inches(&rounds([q; 2], land, INCH)));
            is_said(&format!("R{q}, land {land}, in inches"), &a, land);
        }
    }
}

fn cones_are_told(whole: f64) {
    for both in [true, false] {
        for land in [0.2, 0.5, 0.8, 0.9, 0.95, 1.2] {
            let at = format!("{whole} degrees, two {both}, land {land}");
            let inch = plain_text(&in_inches(&cones(whole, both, land, INCH)));
            let mm = four_ways(&cones(whole, both, land, 1.0));
            for a in mm.iter().chain([&inch]) {
                let walls = thin(a);
                let want = usize::from(land < 1.0);
                assert_eq!(walls.len(), want, "{at}: {walls:?}");
                let same = walls.iter().all(|w| (w - land).abs() < 0.011);
                assert!(same, "{at}: {walls:?}");
                assert!(a.not_measured.is_empty(), "{at}: {:?}", a.not_measured);
            }
        }
    }
}

#[test]
fn a_land_beside_a_cone_of_120_or_140_degrees() {
    cones_are_told(120.0);
    cones_are_told(140.0);
}

#[test]
fn a_land_beside_a_cone_of_150_degrees() {
    cones_are_told(150.0);
}

#[test]
fn a_land_beside_a_cone_of_160_degrees() {
    cones_are_told(160.0);
}

#[test]
fn a_land_beside_a_cone_of_170_degrees() {
    cones_are_told(170.0);
}

/// A flat D20 hole with its floor at z = 14, and through that floor a D4 hole with the round `q` at
/// its mouth; or with this wall. The mouth is `gap` from the wall of the wide hole.
fn in_a_floor(wall: Vec<[f64; 2]>, q: f64, gap: f64) -> String {
    let mouth = wall[wall.len() - 1][1] + q;
    floored(&Floored {
        size: [60.0, 50.0, 30.0],
        side: (0.0, vec![Piece::Line([0.0, 30.0])]),
        at: [30.0, 25.0],
        wide: Bore {
            wall: vec![[14.0, 10.0], [30.0, 10.0]],
            end: End::Flat,
        },
        from_top: true,
        small: vec![Small {
            at: [30.0 + 10.0 - mouth - gap, 25.0],
            step: None,
            bore: through(wall),
            round: q,
        }],
        more: Vec::new(),
    })
}

fn is_quiet(at: &str, text: &str) {
    for a in four_ways(text) {
        let (walls, said) = (thin(&a), &a.not_measured);
        assert!(
            walls.is_empty() && said.is_empty(),
            "{at}: {walls:?} {said:?}"
        );
    }
}

#[test]
fn the_way_along_a_floor_from_a_round_is_no_wall() {
    for gap in [0.2, 0.4, 0.75, 0.95, 1.3] {
        for q in [0.5, 1.0, 2.0, 3.0] {
            let wall = vec![[0.0, 2.0], [14.0 - q, 2.0]];
            is_quiet(&format!("R{q}, {gap}"), &in_a_floor(wall, q, gap));
        }
    }
}

#[test]
fn the_way_along_a_floor_from_a_blunt_cone_is_no_wall() {
    for gap in [0.2, 0.4, 0.75, 0.95, 1.3] {
        for whole in [140.0_f64, 150.0, 160.0, 170.0] {
            let deep = 2.0 / (whole / 2.0).to_radians().tan();
            let wall = vec![[0.0, 2.0], [14.0 - deep, 2.0], [14.0, 4.0]];
            let text = in_a_floor(wall, 0.0, gap);
            is_quiet(&format!("{whole} degrees, {gap}"), &text);
        }
    }
}
