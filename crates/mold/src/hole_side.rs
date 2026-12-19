//! The side face nearest to a hole, for MOLD-HOLE-EDGE (CamCraftLabs#613): the thinnest web from
//! the hole wall to a flat side face, in any direction around the axis.
//! Provenance: our own geometry (nearest point of the face triangles to the hole axis, confirmed
//! by a ray from the hole wall).

use machinability::brep::Brep;
use machinability::cyl::CylGroup;
use machinability::geom::{Mesh, Tri, V, add, dot, len, scale, sub, unit};

/// A side face leans at most this much from the hole axis (sine of the angle, about 10 degrees:
/// our own choice), so a side face with draft counts and a 45 degree chamfer does not.
const LEAN: f64 = 0.174;
/// The depth of the hole is searched in this many slices: a face that is hidden at the depth of
/// its nearest point is still found at another one.
const SLICES: usize = 5;
/// The ray starts this far into the material from the hole wall.
const START: f64 = 1e-3;
/// The ray aims this far inside a piece of the face, so that it does not pass along an edge.
const INSIDE: f64 = 1e-3;
const EPS: f64 = 1e-6;

/// The side face with the thinnest web.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Side {
    pub web: f64,
    pub face: usize,
}

/// The side face with the thinnest web under `need`.
pub(crate) fn nearest_side(brep: &Brep, mesh: &Mesh, g: &CylGroup, need: f64) -> Option<Side> {
    let mut best: Option<Side> = None;
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let n = f.normal;
        if (len(n) - 1.0).abs() > 1e-3 || dot(n, g.axis).abs() > LEAN {
            continue;
        }
        for t in mesh.tris.iter().filter(|t| t.face == f.id) {
            // The hole is on the material side of the face, not beyond it.
            if dot(sub(t.a, g.centre), n) <= START {
                continue;
            }
            for k in 0..SLICES {
                let slice = |i: usize| (i as f64 / SLICES as f64 - 0.5) * g.depth;
                let piece = clip(t, g, slice(k), slice(k + 1));
                let limit = best.map_or(need, |b| b.web);
                if let Some(web) = piece_web(mesh, g, f.id, &piece, limit) {
                    best = Some(Side { web, face: f.id });
                }
            }
        }
    }
    best
}

/// The part of a triangle between the depths `lo` and `hi` along the hole axis (from its middle).
fn clip(t: &Tri, g: &CylGroup, lo: f64, hi: f64) -> Vec<V> {
    let mut poly = vec![t.a, t.b, t.c];
    for (end, sign) in [(lo, 1.0), (hi, -1.0)] {
        let inside = |p: V| sign * (dot(sub(p, g.centre), g.axis) - end);
        let mut next = Vec::new();
        for (i, p) in poly.iter().enumerate() {
            let q = poly[(i + 1) % poly.len()];
            let (a, b) = (inside(*p), inside(q));
            if a >= 0.0 {
                next.push(*p);
            }
            if a * b < 0.0 {
                next.push(add(*p, scale(sub(q, *p), a / (a - b))));
            }
        }
        poly = next;
    }
    poly
}

/// The web from the hole wall to a convex piece of face `face`, when it is under `limit`, is
/// material (the hole does not break through there) and no other face is between. The nearest
/// point of the piece to the axis is on its outline: a face along the axis, seen along the axis,
/// is a line, and on a leaning face the distance has its smallest value on an edge or at an end
/// of the slice.
fn piece_web(mesh: &Mesh, g: &CylGroup, face: usize, piece: &[V], limit: f64) -> Option<f64> {
    if piece.len() < 3 {
        return None;
    }
    // The part of the vector from the hole centre to `p` that is square to the axis.
    let radial = |p: V| {
        let v = sub(p, g.centre);
        sub(v, scale(g.axis, dot(v, g.axis)))
    };
    let mut near: Option<(f64, V)> = None;
    for (i, a) in piece.iter().enumerate() {
        let step = sub(piece[(i + 1) % piece.len()], *a);
        let (from, along) = (radial(*a), sub(radial(add(*a, step)), radial(*a)));
        let square = dot(along, along);
        let u = if square > EPS * EPS {
            (-dot(from, along) / square).clamp(0.0, 1.0)
        } else {
            0.5
        };
        let p = add(*a, scale(step, u));
        let d = len(radial(p));
        if near.is_none_or(|(best, _)| d < best) {
            near = Some((d, p));
        }
    }
    let (distance, p) = near?;
    let web = distance - g.radius;
    if !web.is_finite() || web <= EPS || web >= limit - EPS {
        return None;
    }
    let middle = scale(
        piece.iter().fold([0.0; 3], |s, v| add(s, *v)),
        1.0 / piece.len() as f64,
    );
    let inward = sub(middle, p);
    let q = add(p, scale(inward, (INSIDE / len(inward).max(EPS)).min(1.0)));
    let out = unit(radial(q));
    let axis_point = add(g.centre, scale(g.axis, dot(sub(q, g.centre), g.axis)));
    let origin = add(axis_point, scale(out, g.radius + START));
    let expected = len(radial(q)) - g.radius;
    mesh.hit(origin, out)
        .is_some_and(|(t, tri)| {
            mesh.tris.get(tri).is_some_and(|x| x.face == face)
                && (t + START - expected).abs() < 1e-3
        })
        .then_some(web)
}
