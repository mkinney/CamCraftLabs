//! How far a point over a rigid body can go to the side before that body stops it
//! (CamCraftLabs#961): straight on, or up the ledge that it lies on.
//! Provenance: our own geometry and ray casting.

use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub};

/// A point is lifted this far off the surface it may lie on, mm.
pub const LIFT_MM: f64 = 1e-3;
/// The most surfaces that a way to the side leaves before it gives up.
const LEAVES: usize = 8;
/// A ledge is climbed when its normal has more than this along the pull, so up to 75 degrees; what
/// is steeper is a wall.
const LEDGE: f64 = 0.26;
/// The most triangles that a way climbs over.
const CLIMBS: usize = 2000;
/// A climb ends this far before the side of its triangle, mm. It is less than the lift, so that the
/// way ahead passes over that side and still meets a wall that stands on it.
const SHORT_MM: f64 = LIFT_MM / 4.0;

/// How far a point can go from `p` along `side` before it runs into the moving body. A surface that
/// it leaves from inside does not stop it: two meshes of one round surface cross each other.
pub fn room(moving: &Mesh, p: V, side: V) -> f64 {
    let (mut from, mut gone) = (p, 0.0);
    for _ in 0..LEAVES {
        let Some((t, i)) = moving.hit(from, side) else {
            return f64::INFINITY;
        };
        if moving.tris.get(i).is_none_or(|t| dot(t.n, side) < 0.0) {
            return gone + t;
        }
        gone += t + LIFT_MM;
        from = add(p, scale(side, gone));
    }
    gone
}

/// How far it is from `p`, a point on the plane of `t`, along `d` in that plane to the side of `t`
/// where it leaves the triangle.
fn across(t: &Tri, p: V, d: V) -> f64 {
    let sides = [(t.a, t.b), (t.b, t.c), (t.c, t.a)].into_iter();
    let ends = sides.filter_map(|(a, b)| {
        // Outward from this side, in the plane.
        let out = cross(sub(b, a), t.n);
        let toward = dot(d, out);
        (toward > 1e-12 * len(out)).then(|| dot(sub(a, p), out) / toward)
    });
    ends.fold(f64::INFINITY, f64::min).max(0.0)
}

/// The first surface of the moving body that stands against a way of `most` along the unit `d`.
fn stop(moving: &Mesh, p: V, d: V, most: f64) -> Option<(f64, usize)> {
    let (t, i) = moving.hit(p, d)?;
    let against = moving.tris.get(i).is_some_and(|t| dot(t.n, d) < 0.0);
    (against && t <= most).then_some((t, i))
}

/// As [`room`], but a ledge that rises on the way is climbed: the point goes up along `pull` on the
/// surface. A wall, or a roof over the ledge, stops it.
pub fn climbing_room(moving: &Mesh, p: V, side: V, pull: V) -> f64 {
    let (mut at, mut leaves) = (p, 0);
    let gone = |at: V| dot(sub(at, p), side);
    // The surface ahead: found by the way to the side, or by the climb before.
    let mut ahead: Option<(V, usize)> = None;
    for _ in 0..CLIMBS {
        let (on, i) = match ahead.take() {
            Some(found) => found,
            None => match moving.hit(at, side) {
                None => return f64::INFINITY,
                Some((t, i)) => (add(at, scale(side, t)), i),
            },
        };
        let Some(t) = moving.tris.get(i) else {
            return gone(on);
        };
        if dot(t.n, side) >= 0.0 {
            leaves += 1;
            if leaves == LEAVES {
                return gone(on);
            }
            at = add(on, scale(side, LIFT_MM));
            continue;
        }
        let up = dot(t.n, pull);
        if up <= LEDGE
            || stop(moving, sub(on, scale(side, SHORT_MM)), pull, 2.0 * LIFT_MM).is_some()
        {
            return gone(on);
        }
        // Up the slope of this triangle, to just before its end.
        let slope = add(side, scale(pull, -dot(t.n, side) / up));
        let (long, start) = (len(slope), add(on, scale(pull, LIFT_MM)));
        let d = scale(slope, 1.0 / long);
        let most = (across(t, on, d) - SHORT_MM * long).max(0.0);
        ahead = stop(moving, start, d, most).map(|(far, i)| (add(start, scale(d, far)), i));
        at = add(start, scale(d, most));
    }
    gone(at)
}
