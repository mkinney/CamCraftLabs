//! The size of a hook whose ledge is not square to the pull (CamCraftLabs#961, RESIN-SHELL): a mold
//! that stands a little askew, and a rib whose underside falls to its tip.
//! Provenance: our own parts and sums.

#[path = "support/cut_box.rs"]
mod cut_box;
#[path = "support/shells.rs"]
mod shells;

use cut_box::{P, brep, cut_box, face};
use machinability::brep::Brep;
use shells::{bar, depth, look, near};
use std::f64::consts::TAU;

/// A wall at x = 0 with one rib of the half in a groove of the silicone, at z = 10 to 14: the half is
/// `behind` mm thick beside it. The top and the underside of the rib fall by `top` and `low` to its
/// tip. Both bodies are 26 mm high and `long` mm long.
fn ribbed(deep: f64, behind: f64, top: f64, low: f64, long: f64) -> (Brep, Brep) {
    let tip = [[-deep, 10.0 - low], [-deep, 14.0 - top]];
    let skin = bar(
        &[
            [-40.0, 0.0],
            [0.0, 0.0],
            [0.0, 10.0],
            tip[0],
            tip[1],
            [0.0, 14.0],
            [0.0, 26.0],
            [-40.0, 26.0],
        ],
        long,
    );
    let half = bar(
        &[
            [0.0, 0.0],
            [behind, 0.0],
            [behind, 26.0],
            [0.0, 26.0],
            [0.0, 14.0],
            tip[1],
            tip[0],
            [0.0, 10.0],
        ],
        long,
    );
    (skin, half)
}

fn size((skin, half): (Brep, Brep), pull: P) -> f64 {
    depth(&look(skin, vec![("half", half, Some(pull))]).halves[0])
}

#[test]
fn a_pull_a_little_off_the_axis_does_not_change_the_size() {
    for deep in [1.0, 5.0] {
        for lean in [0.0, -0.002, 0.002, -0.01, 0.01] {
            let got = size(ribbed(deep, 10.0, 0.0, 0.0, 100.0), [lean, 0.0, -1.0]);
            // Seen along the pull, the wall under the rib leans by up to 14 x 0.01 mm.
            near(got, deep, 0.17);
        }
        let got = size(ribbed(deep, 10.0, 0.0, 0.0, 100.0), [0.0, 0.01, -1.0]);
        near(got, deep, 0.02);
    }
}

#[test]
fn a_ledge_that_rises_to_its_tip_is_climbed() {
    // Downward the underside of the rib is the ledge, upward its top.
    for fall in [0.02, 0.1, 1.0, 4.0] {
        let got = size(ribbed(5.0, 10.0, 0.0, fall, 60.0), [0.0, 0.0, -1.0]);
        near(got, 5.0, 0.03);
        let got = size(ribbed(5.0, 10.0, -fall, 0.0, 60.0), [0.0, 0.0, 1.0]);
        near(got, 5.0, 0.03);
    }
    // The wall behind the rib is 2 mm: the outside of the half is nearer than the tip, and no way.
    for fall in [0.0, 0.1, 4.0] {
        let got = size(ribbed(5.0, 2.0, 0.0, fall, 60.0), [0.0, 0.0, -1.0]);
        near(got, 5.0, 0.03);
    }
    // Steeper than 60 degrees, a barb, with the same thin wall.
    let got = size(ribbed(3.0, 2.0, 0.0, 6.0, 60.0), [0.0, 0.0, -1.0]);
    near(got, 3.0, 0.03);
}

/// A body turned round Z from this outline (radius, z), which turns to the left.
fn turned(outline: &[[f64; 2]]) -> Brep {
    const AROUND: usize = 72;
    let at = |[r, z]: [f64; 2], i: usize| {
        let a = TAU * (i % AROUND) as f64 / AROUND as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    let n = outline.len();
    let faces = (0..n).map(|k| {
        let (p, q) = (outline[k], outline[(k + 1) % n]);
        let (mut v, mut t) = (Vec::new(), Vec::new());
        for i in 0..AROUND {
            let m = v.len();
            v.extend([at(p, i), at(p, i + 1), at(q, i + 1), at(q, i)]);
            // On the axis a side has no length.
            if p[0] > 0.0 {
                t.push([m, m + 1, m + 2]);
            }
            if q[0] > 0.0 {
                t.push([m, m + 2, m + 3]);
            }
        }
        face(k, v, t)
    });
    // A side along the axis has no surface.
    brep(faces.filter(|f| !f.triangles.is_empty()).collect())
}

#[test]
fn a_ring_closes_every_side() {
    // Silicone of 40 mm radius with a groove all round it, in a ring with 2 mm of wall.
    for deep in [6.0, 10.0] {
        for fall in [0.0, 0.1, 1.0] {
            let tip = [[40.0 - deep, 10.0 - fall], [40.0 - deep, 14.0]];
            let (low, high) = ([40.0, 10.0], [40.0, 14.0]);
            let skin = turned(&[
                [0.0, 0.0],
                [40.0, 0.0],
                low,
                tip[0],
                tip[1],
                high,
                [40.0, 26.0],
                [0.0, 26.0],
            ]);
            let ring = turned(&[
                [40.0, 0.0],
                [42.0, 0.0],
                [42.0, 26.0],
                [40.0, 26.0],
                high,
                tip[1],
                tip[0],
                low,
            ]);
            near(size((skin, ring), [0.0, 0.0, -1.0]), deep, 0.1);
        }
    }
}

#[test]
fn a_lip_at_the_edge_of_a_shelf_is_climbed_and_a_wall_is_not() {
    // The half is a shelf under a block of silicone, with a lip that rises 1 mm over its last 2 mm.
    let skin = bar(
        &[
            [0.0, 1.0],
            [2.0, 0.0],
            [10.0, 0.0],
            [10.0, 20.0],
            [0.0, 20.0],
        ],
        60.0,
    );
    let half = bar(
        &[
            [0.0, -5.0],
            [14.0, -5.0],
            [14.0, 20.0],
            [10.0, 20.0],
            [10.0, 0.0],
            [2.0, 0.0],
            [0.0, 1.0],
        ],
        60.0,
    );
    near(size((skin, half), [0.0, 0.0, 1.0]), 10.0, 0.05);
    // A half that covers the block all round has no way over a ledge, only through its walls.
    let block = shells::moved(cut_box([20.0, 20.0, 10.0], &[]), [5.0; 3]);
    let cup = cut_box([30.0, 30.0, 15.0], &[([5.0; 3], [25.0, 25.0, 16.0])]);
    assert!(size((block, cup), [0.0, 0.0, 1.0]) > 10.0);
}
