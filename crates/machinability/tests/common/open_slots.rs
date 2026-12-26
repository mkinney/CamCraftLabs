//! Plates with a pocket of any outline, turned in the plate (CamCraftLabs#1253): a slot that opens
//! into a pocket, a slot with one curved wall and a slot with small teeth on a wall. All sizes in
//! mm. Provenance: our own geometry, with the helpers of `shapes.rs`; the triangles come from
//! plain ear clipping, written here.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, band, closed, down, rect, up, walls};
use machinability::brep::Brep;

/// The side of the square plate and its thickness.
const PLATE: f64 = 110.0;
const THICK: f64 = 20.0;

/// A pocket outline, counterclockwise from above, and its curved wall, if there is one: the first
/// side, the number of sides and the radius.
pub struct Outline {
    pub line: Vec<P>,
    pub curved: Option<(usize, usize, f64)>,
}

/// A slot 20 x 3 along X that runs into a pocket 10 x 12, both with one floor. The line starts at
/// a corner of the pocket: the triangles of the floor, and so the probes, follow from the start,
/// and with this one the median probe lay in the pocket at five of the turns.
pub fn slot_into_pocket() -> Outline {
    let line = vec![
        [15.0, -6.0],
        [15.0, 6.0],
        [5.0, 6.0],
        [5.0, 1.5],
        [-15.0, 1.5],
        [-15.0, -1.5],
        [5.0, -1.5],
        [5.0, -6.0],
    ];
    Outline { line, curved: None }
}

/// A slot 30 x 3 along X. Its lower wall is flat; the upper one is one shallow curve that bows
/// 0.3 out of the slot in the middle.
pub fn slot_with_curved_wall() -> Outline {
    let (x, y, sag, steps) = (15.0_f64, 1.5, 0.3, 12);
    let r = (x * x + sag * sag) / (2.0 * sag);
    let half = (x / r).asin();
    let mut line = vec![[-x, -y], [x, -y]];
    line.extend((0..=steps).map(|i| {
        let a = half * (1.0 - 2.0 * f64::from(i) / f64::from(steps));
        [r * a.sin(), y + sag - r + r * a.cos()]
    }));
    Outline {
        line,
        curved: Some((2, 12, r)),
    }
}

/// A slot 30 x 3 along X with straight walls.
pub fn plain_slot() -> Outline {
    let line = rect(30.0, 3.0);
    Outline { line, curved: None }
}

/// A slot 3 wide with two bends: arms of 15 along X, and a step of 12 between them.
pub fn z_slot() -> Outline {
    let line = vec![
        [-15.0, 0.0],
        [3.0, 0.0],
        [3.0, 12.0],
        [15.0, 12.0],
        [15.0, 15.0],
        [0.0, 15.0],
        [0.0, 3.0],
        [-15.0, 3.0],
    ];
    Outline { line, curved: None }
}

/// A slot `w` wide with one bend: an arm of 40 along X and one of 20 along Y.
pub fn l_slot(w: f64) -> Outline {
    let line = vec![
        [-20.0, -10.0],
        [20.0, -10.0],
        [20.0, 10.0],
        [20.0 - w, 10.0],
        [20.0 - w, w - 10.0],
        [-20.0, w - 10.0],
    ];
    Outline { line, curved: None }
}

/// The same part, but no wall of its pocket is a `"plane"` face: a STEP file can have a flat wall
/// as a spline surface. The walls of the pocket are the upright faces after the four sides.
pub fn without_plane_walls(mut b: Brep) -> Brep {
    let upright = b.faces.iter_mut().filter(|f| f.normal[2].abs() < 0.5);
    for f in upright.skip(4) {
        f.kind = "other".into();
    }
    b
}

/// A slot 20 x 3 along X. Flat teeth 0.5 high and 1 apart stand back from its upper wall, and
/// from the lower one too when `both`.
pub fn toothed_slot(both: bool) -> Outline {
    let teeth = |y: f64, tip: f64| -> Vec<P> {
        let depth = |i: i32| if i % 2 == 1 { tip } else { y };
        (0..=40)
            .map(|i| [10.0 - 0.5 * f64::from(i), depth(i)])
            .collect()
    };
    let mut line = if both {
        teeth(-1.5, -2.0).into_iter().rev().collect()
    } else {
        vec![[-10.0, -1.5], [10.0, -1.5]]
    };
    line.extend(teeth(1.5, 2.0));
    Outline { line, curved: None }
}

/// The plate with the pocket `o`, `deep` deep, turned `turn` degrees counterclockwise about the
/// origin and then moved by (3, 2), away from the middle of the plate.
pub fn plate_with(o: &Outline, turn: f64, deep: f64) -> Brep {
    let (sin, cos) = turn.to_radians().sin_cos();
    let hole: Vec<P> = o
        .line
        .iter()
        .map(|p| [cos * p[0] - sin * p[1] + 3.0, sin * p[0] + cos * p[1] + 2.0])
        .collect();
    let (outer, floor) = (rect(PLATE, PLATE), THICK - deep);
    let mut s = Shape::default();
    s.plane([0.0, 0.0, -1.0], vec![down(&outer, 0.0)]);
    walls(&mut s, &outer, &outer, 0.0, THICK);
    let up_all = |t: Vec<Vec<P>>, z: f64| t.iter().map(|p| up(p, z)).collect();
    s.plane(Z, up_all(ears(&with_hole(&outer, &hole)), THICK));
    s.plane(Z, up_all(ears(&hole), floor));
    let ring = closed(&hole);
    let run = o.curved.map_or(0..0, |(from, n, _)| from..from + n);
    for i in (0..hole.len()).filter(|i| !run.contains(i)) {
        let (a, b) = (ring[i], ring[i + 1]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = [(a[1] - b[1]) / l, (b[0] - a[0]) / l, 0.0];
        s.plane(n, band(&[b, a], &[b, a], floor, THICK));
    }
    if let Some((_, _, r)) = o.curved {
        let line: Vec<P> = ring[run.start..=run.end].iter().rev().copied().collect();
        s.round(r, band(&line, &line, floor, THICK));
    }
    let mut b = s.done();
    if let Some((_, _, r)) = o.curved {
        // `round` makes an outside face about the origin; this one is a wall of the slot.
        let c = 1.5 + 0.3 - r;
        for f in b.faces.iter_mut().filter(|f| f.kind == "cylinder") {
            f.origin = Some([-sin * c + 3.0, cos * c + 2.0, 0.0]);
            f.concave = Some(true);
        }
    }
    b
}

/// The outline `outer` with `hole` in it as one closed line: a cut from the rightmost corner of
/// the hole to a right corner of the plate, where nothing is in the way.
fn with_hole(outer: &[P], hole: &[P]) -> Vec<P> {
    let m = (0..hole.len())
        .max_by(|a, b| hole[*a][0].total_cmp(&hole[*b][0]))
        .unwrap_or(0);
    // Corner 1 of `rect` is the lower right one.
    let mut line = outer[..2].to_vec();
    line.extend((0..=hole.len()).map(|k| hole[(m + hole.len() - k) % hole.len()]));
    line.extend_from_slice(&outer[1..]);
    line
}

/// The triangles of a polygon that need not be convex, counterclockwise.
pub fn ears(line: &[P]) -> Vec<Vec<P>> {
    let turn = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut left = line.to_vec();
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let (a, b, c) = (left[(i + n - 1) % n], left[i], left[(i + 1) % n]);
            let inside = |p: &P| {
                ![a, b, c].contains(p)
                    && turn(a, b, *p) >= -1e-9
                    && turn(b, c, *p) >= -1e-9
                    && turn(c, a, *p) >= -1e-9
            };
            turn(a, b, c) > 1e-9 && !left.iter().any(inside)
        });
        let i = ear.expect("a simple polygon has an ear");
        out.push(vec![left[(i + n - 1) % n], left[i], left[(i + 1) % n]]);
        left.remove(i);
    }
    out.push(left);
    out
}
