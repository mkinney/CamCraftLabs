//! A box with its four upright corners rounded and its top edge rounded (CamCraftLabs#1656): the
//! corner blend is a torus about the corner axis, of the radius the top round runs with and a tube
//! of the top round's own, so its tube is fatter than the radius it runs about when the top round
//! is more than a quarter of the corner round -- a torus that cuts through itself. The faces, in
//! the order of the file: the bottom, the four sides, the four corner rounds, the four top-edge
//! rounds, the four corner blends (faces 13 to 16), the top. Provenance: our own test geometry;
//! the entities are those of ISO 10303-42.

use super::{P, Step, X, Z};

/// The outward normal of side `k` in plan: side 0 is at y 0, side 1 at x w, side 2 at y d and
/// side 3 at x 0; the corners run counter-clockwise seen from above, and corner `k` meets side
/// `k` at its tangent point `tan[k][k]` and side `k - 1` at `tan[k][(k + 3) % 4]`.
const SIDES: [P; 4] = [
    [0.0, -1.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [-1.0, 0.0, 0.0],
];

fn add(a: P, b: P, by: f64) -> P {
    [a[0] + b[0] * by, a[1] + b[1] * by, a[2]]
}

/// The unit vector square to the plane of a quarter arc from `a` to `b` about `o`, so that the
/// arc runs from `a` to `b` counter-clockwise about it.
fn axis_of(a: P, b: P, o: P) -> P {
    let (u, v) = (
        [a[0] - o[0], a[1] - o[1], a[2] - o[2]],
        [b[0] - o[0], b[1] - o[1], b[2] - o[2]],
    );
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    [n[0] / l, n[1] / l, n[2] / l]
}

/// The STEP text of a box of `size` [x, y, z] mm from the origin, with its upright corners rounded
/// by `corner` and its top edge rounded by `top`. Both must leave the box whole: `corner` below
/// half of each side and above `top`.
pub fn box_round(size: P, corner: f64, top: f64) -> String {
    let [w, d, h] = size;
    let (r, t) = (corner, top);
    let z1 = h - t;
    let mut s = Step::new();
    // The axis of each corner round in plan.
    let axes: [P; 4] = [
        [r, r, 0.0],
        [w - r, r, 0.0],
        [w - r, d - r, 0.0],
        [r, d - r, 0.0],
    ];
    // tan[k][side] is where the round of corner k meets side `side`; op[k][side] is the point of
    // the top face over it, one top round in from the corner axis.
    let tan: Vec<Vec<P>> = (0..4)
        .map(|k| (0..4).map(|side| add(axes[k], SIDES[side], r)).collect())
        .collect();
    let op: Vec<Vec<P>> = (0..4)
        .map(|k| {
            (0..4)
                .map(|side| add(axes[k], SIDES[side], r - t))
                .collect()
        })
        .collect();
    let mut up = |p: P, z: f64| s.vertex([p[0], p[1], z]);
    // The vertices, once each: the tangent points at the foot and at the shoulder of the top
    // round, and the corners of the top face.
    let foot: Vec<Vec<(usize, P)>> = (0..4)
        .map(|k| (0..4).map(|side| up(tan[k][side], 0.0)).collect())
        .collect();
    let shoulder: Vec<Vec<(usize, P)>> = (0..4)
        .map(|k| (0..4).map(|side| up(tan[k][side], z1)).collect())
        .collect();
    let lid: Vec<Vec<(usize, P)>> = (0..4)
        .map(|k| (0..4).map(|side| up(op[k][side], h)).collect())
        .collect();
    // The edges, each once.
    let arc = |s: &mut Step, a: (usize, P), b: (usize, P), o: P, radius: f64| {
        let axis = axis_of(a.1, b.1, o);
        let x = if axis[0].abs() > 0.9 { Z } else { X };
        s.arc(a, b, o, axis, x, radius)
    };
    // The verticals of the sides: at each tangent point, from the foot to the shoulder.
    let vert: Vec<Vec<usize>> = (0..4)
        .map(|k| {
            (0..4)
                .map(|side| s.line(foot[k][side], shoulder[k][side]))
                .collect()
        })
        .collect();
    // The lines of each side at the foot and at the shoulder, and the tangent lines of the top
    // face on the top rounds.
    let mut side_line = |k: usize, at: &Vec<Vec<(usize, P)>>| s.line(at[k][k], at[(k + 1) % 4][k]);
    let sbot: Vec<usize> = (0..4).map(|k| side_line(k, &foot)).collect();
    let stop: Vec<usize> = (0..4).map(|k| side_line(k, &shoulder)).collect();
    let stop_top: Vec<usize> = (0..4)
        .map(|k| s.line(lid[k][k], lid[(k + 1) % 4][k]))
        .collect();
    // The arcs of the corner rounds at the foot and at the shoulder, from the tangent point on
    // side k - 1 to the one on side k, counter-clockwise about the corner axis.
    let mut corner_arc = |k: usize, z: f64, at: &Vec<Vec<(usize, P)>>| {
        arc(
            &mut s,
            at[k][(k + 3) % 4],
            at[k][k],
            [axes[k][0], axes[k][1], z],
            r,
        )
    };
    let eqbot: Vec<usize> = (0..4).map(|k| corner_arc(k, 0.0, &foot)).collect();
    let eq: Vec<usize> = (0..4).map(|k| corner_arc(k, z1, &shoulder)).collect();
    // The junction arcs of each top round with the corner blends, and the arcs of the top face.
    let mut junc = |k: usize, side: usize| -> usize {
        arc(
            &mut s,
            shoulder[k][side],
            lid[k][side],
            [op[k][side][0], op[k][side][1], z1],
            t,
        )
    };
    let j_b: Vec<usize> = (0..4).map(|k| junc(k, k)).collect();
    let j_a: Vec<usize> = (0..4).map(|k| junc(k, (k + 3) % 4)).collect();
    let toparc: Vec<usize> = (0..4)
        .map(|k| {
            arc(
                &mut s,
                lid[k][(k + 3) % 4],
                lid[k][k],
                [axes[k][0], axes[k][1], h],
                r - t,
            )
        })
        .collect();
    // The faces.
    let rev = |lp: &[(usize, bool)]| -> Vec<(usize, bool)> {
        lp.iter().rev().map(|(e, f)| (*e, !*f)).collect()
    };
    let mut faces = Vec::new();
    // The bottom, seen from below: the outline of the file run the other way.
    let outline = [
        (sbot[0], true),
        (eqbot[1], true),
        (sbot[1], true),
        (eqbot[2], true),
        (sbot[2], true),
        (eqbot[3], true),
        (sbot[3], true),
        (eqbot[0], true),
    ];
    let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    faces.push(s.face(bottom, true, &rev(&outline)));
    // The four sides.
    for k in 0..4 {
        let j = (k + 1) % 4;
        let wall = s.plane([tan[k][k][0], tan[k][k][1], 0.0], SIDES[k], Z);
        faces.push(s.face(
            wall,
            true,
            &[
                (sbot[k], true),
                (vert[j][k], true),
                (stop[k], false),
                (vert[k][k], false),
            ],
        ));
    }
    // The four corner rounds.
    for k in 0..4 {
        let j = (k + 3) % 4;
        let wall = s.cylinder([axes[k][0], axes[k][1], 0.0], Z, X, r);
        faces.push(s.face(
            wall,
            true,
            &[
                (eqbot[k], true),
                (vert[k][k], true),
                (eq[k], false),
                (vert[k][j], false),
            ],
        ));
    }
    // The four top-edge rounds.
    for k in 0..4 {
        let j = (k + 1) % 4;
        let o = match k {
            0 => [0.0, t, z1],
            1 => [w - t, 0.0, z1],
            2 => [0.0, d - t, z1],
            _ => [t, 0.0, z1],
        };
        let zdir = if k % 2 == 0 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        // The x direction of the surface keeps the seam of the cylinder away from the face: the
        // face runs from the side's tangent line to the top face's, a quarter turn.
        let xref = match k {
            0 => [0.0, 1.0, 0.0],
            1 => [-1.0, 0.0, 0.0],
            2 => [0.0, -1.0, 0.0],
            _ => [1.0, 0.0, 0.0],
        };
        let round = s.cylinder(o, zdir, xref, t);
        faces.push(s.face(
            round,
            true,
            &[
                (stop[k], true),
                (j_a[j], true),
                (stop_top[k], false),
                (j_b[k], false),
            ],
        ));
    }
    // The four corner blends: the torus that cuts through itself when the top round is more than
    // a quarter of the corner round (CamCraftLabs#1656).
    for k in 0..4 {
        let blend = s.torus([axes[k][0], axes[k][1], z1], Z, X, r - t, t);
        faces.push(s.face(
            blend,
            true,
            &[
                (eq[k], true),
                (j_b[k], true),
                (toparc[k], false),
                (j_a[k], false),
            ],
        ));
    }
    // The top.
    let top = s.plane([0.0, 0.0, h], Z, X);
    faces.push(s.face(
        top,
        true,
        &[
            (stop_top[0], true),
            (toparc[1], true),
            (stop_top[1], true),
            (toparc[2], true),
            (stop_top[2], true),
            (toparc[3], true),
            (stop_top[3], true),
            (toparc[0], true),
        ],
    ));
    s.text(&faces)
}
