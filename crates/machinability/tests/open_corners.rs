//! An upright sharp inside corner that is open on two sides (CamCraftLabs#1356): the inside of an
//! L outline and the corner between two crossed ribs are found when no tool from a side can cut
//! them, at every turn of the part; the foot of a rib and the shoulder of a step are not.
//! Provenance: our own parts (tools/solidcraft-parts/other-ways) and plates built here.

mod common;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::{Analysis, reader};
use shapes::{P, Shape, Z, down, up, walls};
use turned::{about_z, rated};

const TURNS: [f64; 5] = [0.0, 17.0, 30.0, 45.0, 90.0];

fn stored(part: &str) -> Brep {
    let path = common::data(&format!("other-ways/{part}.brep.json"));
    reader::load(&path).expect("load")
}

/// The places of the sharp corners.
fn corners(a: &Analysis) -> Vec<V> {
    let sharp = a.marks.iter().filter(|m| m.rule_id == "MACH-SHARP-CORNER");
    sharp.map(|m| m.at).collect()
}

/// A bar 20 wide and 20 high that bends by `turn` degrees at the origin. Its inside corner is
/// upright there: one wall looks to +Y, the other is turned from it towards -X.
fn bent(turn: f64) -> Brep {
    let (long, wide) = (80.0, 20.0);
    let (s, c) = turn.to_radians().sin_cos();
    let out: P = [wide * (turn / 2.0).to_radians().tan(), -wide];
    let (far, inner) = (
        [long * c + wide * s, long * s - wide * c],
        [long * c, long * s],
    );
    let outline = [[-long, -wide], out, far, inner, [0.0, 0.0], [-long, 0.0]];
    let legs: [[P; 4]; 2] = [
        [outline[0], out, [0.0, 0.0], outline[5]],
        [out, far, inner, [0.0, 0.0]],
    ];
    let mut b = Shape::default();
    b.plane(
        [0.0, 0.0, -1.0],
        legs.iter().map(|p| down(p, 0.0)).collect(),
    );
    walls(&mut b, &outline, &outline, 0.0, 20.0);
    b.plane(Z, legs.iter().map(|p| up(p, 20.0)).collect());
    b.done()
}

#[test]
fn an_outline_and_crossed_ribs_have_their_corners_at_every_turn() {
    for (part, places) in [
        ("thick_outline", &[[150.0, 150.0, 30.0]][..]),
        (
            "ribbed_flange",
            &[
                [-2.5, 2.5, 17.5],
                [2.5, 2.5, 17.5],
                [-2.5, -2.5, 17.5],
                [2.5, -2.5, 17.5],
            ],
        ),
    ] {
        let b = stored(part);
        for deg in TURNS {
            let a = rated(&b, &[Z], deg);
            let got = corners(&a);
            assert_eq!(got.len(), places.len(), "{part} at {deg}: {got:?}");
            for p in places {
                let want = about_z(*p, deg);
                let near = |q: &V| q.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-6);
                assert!(got.iter().any(near), "{part} at {deg}: no corner {want:?}");
            }
            // A way for each corner (CamCraftLabs#1644): the cap of a possible part.
            assert_eq!(a.score, 69.0, "{part} at {deg}");
        }
    }
}

/// A mill that also comes from the sides cuts these corners with the end of the tool. So does one
/// side alone, when it is a side that one of the two walls looks to.
#[test]
fn a_tool_from_a_side_cuts_an_open_corner() {
    let six = common::six_sides().directions;
    for part in ["thick_outline", "ribbed_flange"] {
        for deg in TURNS {
            let got = corners(&rated(&stored(part), &six, deg));
            assert!(got.is_empty(), "{part} at {deg}: {got:?}");
        }
    }
    let b = bent(90.0);
    for (side, found) in [
        ([0.0, 1.0, 0.0], 0),
        ([-1.0, 0.0, 0.0], 0),
        ([1.0, 0.0, 0.0], 1),
        ([0.0, -1.0, 0.0], 1),
        ([0.0, 0.0, -1.0], 1),
    ] {
        for deg in TURNS {
            let got = corners(&rated(&b, &[Z, side], deg));
            assert_eq!(got.len(), found, "{side:?} at {deg}: {got:?}");
        }
    }
}

/// The step runs across the block and its shoulder lies flat: the tool from the top cuts it. The
/// ends of the step are outside edges on an L-shaped side face, and were taken for inside corners.
#[test]
fn the_shoulder_of_a_step_and_the_foot_of_a_rib_are_no_sharp_corners() {
    let six = common::six_sides().directions;
    for part in ["stepped_block", "machined_angle", "post_on_base"] {
        for deg in TURNS {
            for directions in [&[Z][..], &six] {
                let got = corners(&rated(&stored(part), directions, deg));
                assert!(got.is_empty(), "{part} at {deg}: {got:?}");
            }
        }
    }
    // The feet of the ribs lie flat; only the four upright corners between the ribs count.
    let flat = |v: &V| (v[2] - 5.0).abs() < 1e-6;
    let got = corners(&rated(&stored("ribbed_flange"), &[Z], 0.0));
    assert!(!got.iter().any(flat), "{got:?}");
}

/// The smallest tool leaves 1.24 mm in a square corner, 0.19 mm in a bend of 40 degrees and
/// 0.01 mm in one of 10 degrees.
#[test]
fn a_slight_bend_of_an_outline_is_milled_as_drawn() {
    for (turn, found) in [(90.0, 1), (40.0, 1), (10.0, 0), (3.0, 0)] {
        for deg in TURNS {
            let got = corners(&rated(&bent(turn), &[Z], deg));
            assert_eq!(got.len(), found, "bend {turn} at {deg}: {got:?}");
        }
    }
}
