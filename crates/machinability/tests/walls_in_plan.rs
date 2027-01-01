//! An upright flat wall at an angle in plan is cut by the side of an end mill and is no odd
//! angle (CamCraftLabs#1639). A wall that leans, one that something stands over, and a hole in a
//! rotated wall keep the finding.
//! Provenance: our own blocks, against the crate's own analysis.

#[path = "common/cuts.rs"]
mod cuts;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use cuts::{from_side, with_hole};
use machinability::Analysis;
use machinability::brep::Brep;
use machinability::geom::V;
use shapes::{P, Shape, Z, closed, down, up, walls};
use turned::{rated, signature};

const TURNS: [f64; 4] = [0.0, 17.0, 45.0, 90.0];
const DOWN: V = [0.0, 0.0, -1.0];
const SIX: [V; 6] = [
    Z,
    DOWN,
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
];

/// A block 60 x 40 whose right side is rotated by `deg` degrees in plan and moved in by `x`.
fn outline(deg: f64, x: f64) -> Vec<P> {
    let run = 20.0 * deg.to_radians().tan();
    let right = 60.0 - x;
    vec![
        [0.0, 0.0],
        [right + run, 0.0],
        [right - run, 40.0],
        [0.0, 40.0],
    ]
}

/// A block between two outlines, 20 high.
fn block(low: &[P], high: &[P]) -> Brep {
    let mut s = Shape::default();
    s.plane(DOWN, vec![down(low, 0.0)]);
    walls(&mut s, low, high, 0.0, 20.0);
    s.plane(Z, vec![up(high, 20.0)]);
    s.done()
}

/// The block of `low`, 10 high, under a plate of the outline `high`, which stands out over it.
fn covered(low: &[P], high: &[P]) -> Brep {
    let mut s = Shape::default();
    s.plane(DOWN, vec![down(low, 0.0)]);
    walls(&mut s, low, low, 0.0, 10.0);
    let (i, o) = (closed(low), closed(high));
    let ring = (1..o.len()).map(|k| down(&[o[k - 1], o[k], i[k], i[k - 1]], 10.0));
    s.plane(DOWN, ring.collect());
    walls(&mut s, high, high, 10.0, 20.0);
    s.plane(Z, vec![up(high, 20.0)]);
    s.done()
}

/// The findings that call for a tilted part or a tapered tool.
fn angles(a: &Analysis) -> Vec<&str> {
    let odd = |r: &str| r == "MACH-ODD-ANGLE" || r == "MACH-DRAFT";
    let found = a.report.findings.iter().filter(|f| odd(&f.rule_id));
    found.map(|f| f.what.as_str()).collect()
}

fn check(name: &str, b: &Brep, directions: &[V], want: usize) {
    for turn in TURNS {
        let a = rated(b, directions, turn);
        let got = angles(&a);
        let n = directions.len();
        assert_eq!(got.len(), want, "{name}, {n} sides, at {turn}: {got:?}");
    }
}

/// Also at the angles of a stock taper: seen from the side, such a wall looked like a draft.
#[test]
fn an_upright_wall_has_no_odd_angle_at_any_turn_in_plan() {
    for deg in [0.6, 3.0, 5.0, 7.125, 20.0, 40.0, 52.0] {
        let o = outline(deg, 0.0);
        for directions in [&[Z][..], &[DOWN], &SIX] {
            check(&format!("wall {deg}"), &block(&o, &o), directions, 0);
        }
    }
}

/// A part that lies on its side in the file and is rated from there only (CamCraftLabs#1642) gets the
/// same findings and score as the part that stands, from the top: with upright walls and with walls
/// that lean.
#[test]
fn a_part_rated_from_a_side_has_the_angles_of_the_rotated_part() {
    for deg in [3.0, 5.0, 7.125, 20.0] {
        for (x, want) in [(0.0, 0), (4.0, 1)] {
            let b = block(&outline(deg, 0.0), &outline(deg, x));
            for side in &SIX[2..] {
                // The top of the block looks away from `side` when `side` is up.
                let (laid, top) = (laid::upright(&b, *side), side.map(|k| -k));
                for both in [false, true] {
                    let n = 1 + usize::from(both);
                    let stands = rated(&b, &SIX[..n], 0.0);
                    let lies = rated(&laid, &[top, *side][..n], 0.0);
                    let name = format!("{deg} degrees, lean {x}, top to {top:?}, {n} sides");
                    assert_eq!(angles(&lies).len(), want, "{name}: {:?}", angles(&lies));
                    assert_eq!(signature(&lies), signature(&stands), "{name}");
                }
            }
        }
    }
}

/// The wall is rotated by 20 degrees and its top lies `x` further in (or out, below 0). Over 20 mm
/// 0.1 mm is a lean of 0.27 degrees, which counts as upright, and 0.3 mm one of 0.81.
#[test]
fn a_turned_wall_that_leans_keeps_its_odd_angle() {
    for (x, want) in [(0.1, 0), (0.3, 1), (4.0, 1), (-0.3, 1), (-4.0, 1)] {
        let b = block(&outline(20.0, 0.0), &outline(20.0, x));
        check(&format!("lean {x}"), &b, &[Z], want);
    }
}

/// The right side leans in by 4 mm over its height of 20. A tool along Y would cut it with its side,
/// but with all six sides the plan is one setup, from the top, and there the wall leans.
#[test]
fn a_side_that_the_plan_does_not_use_does_not_count() {
    let b = block(&outline(0.0, 0.0), &outline(0.0, 4.0));
    for turn in TURNS {
        assert_eq!(rated(&b, &SIX, turn).setups, Some(1), "at {turn}");
    }
    check("leans from the top", &b, &[Z], 1);
    check("leans from the top", &b, &SIX, 1);
    check("tool along the wall", &b, &[[0.0, 1.0, 0.0]], 0);
}

/// The plate stands 10 mm over the rotated wall: a tool from the top never gets there, one from
/// below does.
#[test]
fn a_covered_wall_keeps_its_odd_angle() {
    let b = covered(&outline(20.0, 10.0), &outline(20.0, 0.0));
    let of_wall = |directions: &[V], turn: f64| {
        let a = rated(&b, directions, turn);
        let odd = a.marks.iter().filter(|m| m.rule_id == "MACH-ODD-ANGLE");
        odd.map(|m| m.at[2]).collect::<Vec<f64>>()
    };
    for turn in TURNS {
        assert_eq!(of_wall(&[Z], turn).len(), 1, "from the top, at {turn}");
        assert!(of_wall(&[Z], turn)[0] < 10.0, "the lower wall, at {turn}");
        assert!(of_wall(&[Z, DOWN], turn).is_empty(), "both, at {turn}");
    }
}

/// How far the nearest point of the face lies inside the side of the part that has the hole.
fn reaches_in(b: &Brep, face: usize) -> f64 {
    let y = |f: usize| b.faces[f].vertices.iter().map(|v| v[1]);
    let side = (0..b.faces.len()).flat_map(y).fold(f64::MAX, f64::min);
    y(face).fold(f64::MAX, f64::min) - side
}

#[test]
fn a_hole_in_a_turned_wall_keeps_its_odd_angle() {
    let b = with_hole(&from_side(&outline(20.0, 0.0), 1), 8.0, 15.0);
    for turn in TURNS {
        for directions in [&[Z][..], &SIX] {
            let a = rated(&b, directions, turn);
            let got = angles(&a);
            // The hole and its flat floor, and not the wall that it is in.
            assert_eq!(got.len(), 2, "at {turn}: {got:?}");
            let axis = got.iter().filter(|w| w.contains("hole axis")).count();
            assert_eq!(axis, 1, "at {turn}: {got:?}");
            let odd = a.marks.iter().filter(|m| m.rule_id == "MACH-ODD-ANGLE");
            let deep = 15.0 - 1e-6;
            let floor = |f: &usize| b.faces[*f].kind == "plane" && reaches_in(&b, *f) >= deep;
            let flat = |f: &usize| b.faces[*f].kind == "plane";
            let planes: Vec<usize> = odd.flat_map(|m| m.faces.clone()).filter(flat).collect();
            assert!(planes.iter().all(floor), "at {turn}: {planes:?}");
        }
    }
}
