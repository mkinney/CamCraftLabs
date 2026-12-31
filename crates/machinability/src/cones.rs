//! What a cone is and how it leans (CamCraftLabs#1619): a countersink in a hole, the point that a
//! drill leaves at the end of one, or a chamfer; its angle from the surface itself, not the mesh.
//! Provenance: our own geometry on the B-rep faces and the exact normals of their edges.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::MAX_DRILL;

/// The flats of a mesh lean at most this much more or less than the true cone, as a cosine (our own
/// screen): an edge normal farther off than this is not the cone's, and the mesh is believed.
const NEAR: f64 = 0.05;
/// A cone comes to a point when a corner of its mesh lies this near the axis of its hole, in mm.
const POINT: f64 = 1e-2;

/// The cosine between the outward normal of the cone `face` and `d`, a direction along its axis:
/// the normal of the cone's surface at one of its edges. A file whose edges have no normals gives
/// the mean of its mesh, which leans up to 0.4 degrees more than the cone.
pub fn tilt_cos(brep: &Brep, face: usize, d: V) -> Option<f64> {
    let mean = mesh_cos(brep.faces.get(face)?, d)?;
    let of_surface = brep.edges.iter().find_map(|e| {
        let side = e.faces.iter().position(|f| *f == face)?;
        let cos = dot(unit(*e.normals.as_ref()?.get(side)?), d);
        ((cos - mean).abs() < NEAR).then_some(cos)
    });
    Some(of_surface.unwrap_or(mean))
}

/// The mean cosine between a face's facet normals and `d`.
fn mesh_cos(f: &Face, d: V) -> Option<f64> {
    let (mut sum, mut w) = (0.0, 0.0);
    for [a, b, c] in corners(f) {
        // twice the area times the unit normal
        let n = cross(sub(b, a), sub(c, a));
        sum += dot(n, d);
        w += len(n);
    }
    (w > 0.0).then_some(sum / w)
}

/// The corners of a face's triangles.
fn corners(f: &Face) -> impl Iterator<Item = [V; 3]> + '_ {
    f.triangles.iter().filter_map(|t| {
        let at = |k: usize| f.vertices.get(t[k]).copied();
        Some([at(0)?, at(1)?, at(2)?])
    })
}

/// What a cone in a hole is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InHole {
    /// It opens the hole, or a step of it: a countersink.
    Sink,
    /// It closes the hole: the point of the drill.
    Point,
}

/// What the cone `face` along `d` is to the round hole whose wall it touches; None for a cone that
/// touches no hole, or that looks away from the hole's axis (a chamfer on the outside of a tube).
pub fn in_hole(brep: &Brep, holes: &[CylGroup], face: usize, d: V) -> Option<InHole> {
    let f = brep.faces.get(face)?;
    let touches = |g: &CylGroup| {
        let both = |e: &[usize]| e.contains(&face) && e.iter().any(|x| g.faces.contains(x));
        dot(g.axis, d).abs() > 0.9999 && brep.edges.iter().any(|e| both(&e.faces))
    };
    let g = holes.iter().find(|g| touches(g))?;
    let out = |v: V| {
        let w = sub(v, g.centre);
        sub(w, scale(g.axis, dot(w, g.axis)))
    };
    // The largest facet tells on which side of the cone the material lies.
    let facet = |[a, b, c]: [V; 3]| (cross(sub(b, a), sub(c, a)), add(a, add(b, c)));
    let (n, sum) = corners(f)
        .map(facet)
        .max_by(|x, y| len(x.0).total_cmp(&len(y.0)))?;
    if dot(n, out(scale(sum, 1.0 / 3.0))) >= 0.0 {
        return None;
    }
    let pointed = f.vertices.iter().any(|v| len(out(*v)) < POINT);
    Some(if pointed { InHole::Point } else { InHole::Sink })
}

/// The round holes of a part that a drill makes. The rim of a wider bore is cut by a chamfer mill
/// that goes round it, so its cone stays a chamfer.
pub fn holes(brep: &Brep) -> Vec<CylGroup> {
    let mut all = cyl::groups(brep);
    all.retain(|g| g.is_hole() && 2.0 * g.radius <= MAX_DRILL);
    all
}
