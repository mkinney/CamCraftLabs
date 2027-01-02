//! What a cone is and how it leans (CamCraftLabs#1619): a countersink in a hole, the point that a
//! drill leaves at the end of one, or a chamfer; its angle from the surface itself, not the mesh.
//! Provenance: our own geometry on the B-rep faces and the exact normals of their edges.

use crate::brep::{Brep, Face};
use crate::cone_parts;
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
    /// It joins two sizes of one hole: a countersink under a counterbore, or what the point of the
    /// larger drill leaves round the smaller hole.
    Step,
    /// It closes the hole: the point of the drill.
    Point,
}

/// The included angles of the points of common drills, in degrees. 90 to 140 for aluminium alloys,
/// 118 commonly, 118 to 135 for high strength steels: Machinery's Handbook, 31st ed., p. 1063; 118
/// for high-speed steel and 130 to 140 for solid drills: Mitsubishi Materials, Advanced Drilling
/// (both read on the web, rules/MACH-HOLE-POINT.json). The 70 to 118 of the handbook for magnesium
/// alloys are left out: such a drill is not common.
pub const POINTS: (f64, f64) = (90.0, 140.0);
/// An angle closer than this to a stock angle counts as that angle, degrees.
pub const ANGLE_TOL: f64 = 0.5;

/// True for the included angle of the point of a common drill.
pub fn is_drill_point(included: f64) -> bool {
    (POINTS.0 - ANGLE_TOL..=POINTS.1 + ANGLE_TOL).contains(&included)
}

/// The end of a blind hole: the faces of its cone, its hole and its included angle in degrees.
pub struct End<'a> {
    /// More than one when the file writes the cone in halves.
    pub faces: Vec<usize>,
    pub hole: &'a CylGroup,
    pub included: f64,
}

/// The ends of `holes` that a cone closes in a point, each once.
pub fn ends<'a>(brep: &Brep, holes: &'a [CylGroup]) -> Vec<End<'a>> {
    let mut out: Vec<(V, End)> = Vec::new();
    // A cone in rings has its tip in one face and the wall at another (CamCraftLabs#1651).
    for cone in cone_parts::groups(brep) {
        let at_wall = |g: &&CylGroup| cone.iter().any(|&f| touches(brep, g, f));
        let Some(hole) = holes.iter().find(at_wall) else {
            continue;
        };
        let pointed = |&f: &usize| {
            let at = tip(brep.faces.get(f)?, hole)?;
            Some((at, tilt_cos(brep, f, hole.axis)?))
        };
        let Some((tip, cos)) = cone.iter().find_map(pointed) else {
            continue;
        };
        if in_hole(brep, holes, &cone, hole.axis) != Some(InHole::Point) {
            continue;
        }
        // The halves of one cone meet in its tip.
        let known = out
            .iter_mut()
            .find(|(t, _)| len(sub(*t, tip)) < 2.0 * POINT);
        if let Some((_, end)) = known {
            end.faces.extend(cone);
            continue;
        }
        let end = End {
            faces: cone,
            hole,
            included: 2.0 * cos.abs().clamp(0.0, 1.0).asin().to_degrees(),
        };
        out.push((tip, end));
    }
    out.into_iter().map(|(_, end)| end).collect()
}

/// The corner of the cone `f` on the axis of the hole `g`: its tip.
fn tip(f: &Face, g: &CylGroup) -> Option<V> {
    let on_axis = |v: &&V| len(from_axis(g, **v)) < POINT;
    f.vertices.iter().find(on_axis).copied()
}

/// The way from the axis of the hole `g` to the point `v`, square to the axis.
fn from_axis(g: &CylGroup, v: V) -> V {
    let w = sub(v, g.centre);
    sub(w, scale(g.axis, dot(w, g.axis)))
}

/// True when the face `face` has an edge on the wall of the hole `g`.
fn touches(brep: &Brep, g: &CylGroup, face: usize) -> bool {
    let both = |e: &[usize]| e.contains(&face) && e.iter().any(|x| g.faces.contains(x));
    brep.edges.iter().any(|e| both(&e.faces))
}

/// What a cone along `d` is to the round hole whose wall it touches; None for a cone that touches no
/// hole, or that looks away from the hole's axis (a chamfer on the outside of a tube). `parts` are
/// the faces in which the file writes it: one can touch the wall and another hold the tip.
pub fn in_hole(brep: &Brep, holes: &[CylGroup], parts: &[usize], d: V) -> Option<InHole> {
    let faces: Vec<&Face> = parts.iter().filter_map(|&f| brep.faces.get(f)).collect();
    let wall = |g: &CylGroup| parts.iter().any(|&f| touches(brep, g, f));
    let mut own = holes
        .iter()
        .filter(|g| dot(g.axis, d).abs() > 0.9999 && wall(g));
    let g = own.next()?;
    let step = own.next().is_some();
    // The largest facet tells on which side of the cone the material lies.
    let facet = |[a, b, c]: [V; 3]| (cross(sub(b, a), sub(c, a)), add(a, add(b, c)));
    let (n, sum) = faces
        .iter()
        .flat_map(|f| corners(f))
        .map(facet)
        .max_by(|x, y| len(x.0).total_cmp(&len(y.0)))?;
    if dot(n, from_axis(g, scale(sum, 1.0 / 3.0))) >= 0.0 {
        return None;
    }
    let pointed = faces.iter().any(|f| tip(f, g).is_some());
    Some(match (pointed, step) {
        (true, _) => InHole::Point,
        (false, true) => InHole::Step,
        (false, false) => InHole::Sink,
    })
}

/// The round holes of a part that a drill makes. The rim of a wider bore is cut by a chamfer mill
/// that goes round it, so its cone stays a chamfer.
pub fn holes(brep: &Brep) -> Vec<CylGroup> {
    let mut all = cyl::groups(brep);
    all.retain(|g| g.is_hole() && 2.0 * g.radius <= MAX_DRILL);
    all
}
