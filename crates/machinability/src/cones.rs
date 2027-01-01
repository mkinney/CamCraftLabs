//! What a cone is and how it leans (CamCraftLabs#1619): a countersink in a hole, the point that a
//! drill leaves at the end of one, or a chamfer; its angle from the surface itself, not the mesh.
//! Provenance: our own geometry on the B-rep faces and the exact normals of their edges.

use crate::brep::{Brep, Edge, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::MAX_DRILL;

/// The flats of a mesh lean at most this much more or less than the true cone, as a cosine (our own
/// screen): an edge normal farther off than this is not the cone's, and the mesh is believed.
const NEAR: f64 = 0.05;
/// A cone comes to a point when a corner of its mesh lies this near the axis of its hole, in mm.
const POINT: f64 = 1e-2;
/// Two faces lie on one cone when their tips are no farther apart than this, in mm, and their
/// included angles differ by less than `SAME_ANGLE` degrees. They have one rim within `SAME` too.
const SAME: f64 = 1e-3;
const SAME_ANGLE: f64 = 0.1;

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

/// Where the cone of a face lies. Its axis is that of its hole.
struct Place {
    tip: V,
    axis: V,
    /// The included angle in degrees, below zero for a cone that opens against `axis`.
    opens: f64,
    /// How far along the axis the cone meets the wall of its hole.
    rim: f64,
}

impl Place {
    fn of(brep: &Brep, hole: &CylGroup, f: &Face) -> Option<Place> {
        let cos = tilt_cos(brep, f.id, hole.axis)?;
        Some(Place {
            tip: tip(f, hole)?,
            axis: hole.axis,
            opens: 2.0 * cos.clamp(-1.0, 1.0).asin().to_degrees(),
            rim: dot(rims(brep, hole, f.id).next()?.mid, hole.axis),
        })
    }

    /// True when both faces lie on one cone: the same tip, axis and angle, open to the same side.
    fn same_cone(&self, other: &Place) -> bool {
        len(sub(self.tip, other.tip)) < SAME
            && len(sub(self.axis, other.axis)) < 1e-4
            && (self.opens - other.opens).abs() < SAME_ANGLE
    }
}

/// The ends of `holes` that a cone closes in a point, each once.
pub fn ends<'a>(brep: &Brep, holes: &'a [CylGroup]) -> Vec<End<'a>> {
    let mut out: Vec<(Place, End)> = Vec::new();
    for f in brep.faces.iter().filter(|f| f.kind == "cone") {
        let Some(hole) = holes.iter().find(|g| touches(brep, g, f.id)) else {
            continue;
        };
        let Some(place) = Place::of(brep, hole, f) else {
            continue;
        };
        if in_hole(brep, holes, f.id, hole.axis) != Some(InHole::Point) {
            continue;
        }
        // The halves of one end lie on one cone and are joined. Near tips are no proof: two blind
        // holes can meet tip to tip with a thin web between them.
        let edge_with = |end: &End| {
            let both = |e: &[usize]| e.contains(&f.id) && e.iter().any(|x| end.faces.contains(x));
            brep.edges.iter().any(|e| both(&e.faces))
        };
        let known = out.iter_mut().find(|(p, end)| {
            p.same_cone(&place) && ((p.rim - place.rim).abs() < SAME || edge_with(end))
        });
        if let Some((_, end)) = known {
            end.faces.push(f.id);
            continue;
        }
        let end = End {
            faces: vec![f.id],
            hole,
            included: place.opens.abs(),
        };
        out.push((place, end));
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

/// The edges of the face `face` on the wall of the hole `g`.
fn rims<'a>(brep: &'a Brep, g: &'a CylGroup, face: usize) -> impl Iterator<Item = &'a Edge> {
    let both = move |e: &[usize]| e.contains(&face) && e.iter().any(|x| g.faces.contains(x));
    brep.edges.iter().filter(move |e| both(&e.faces))
}

/// True when the face `face` has an edge on the wall of the hole `g`.
fn touches(brep: &Brep, g: &CylGroup, face: usize) -> bool {
    rims(brep, g, face).next().is_some()
}

/// What the cone `face` along `d` is to the round hole whose wall it touches; None for a cone that
/// touches no hole, or that looks away from the hole's axis (a chamfer on the outside of a tube).
pub fn in_hole(brep: &Brep, holes: &[CylGroup], face: usize, d: V) -> Option<InHole> {
    let f = brep.faces.get(face)?;
    let mut own = holes
        .iter()
        .filter(|g| dot(g.axis, d).abs() > 0.9999 && touches(brep, g, face));
    let g = own.next()?;
    let step = own.next().is_some();
    // The largest facet tells on which side of the cone the material lies.
    let facet = |[a, b, c]: [V; 3]| (cross(sub(b, a), sub(c, a)), add(a, add(b, c)));
    let (n, sum) = corners(f)
        .map(facet)
        .max_by(|x, y| len(x.0).total_cmp(&len(y.0)))?;
    if dot(n, from_axis(g, scale(sum, 1.0 / 3.0))) >= 0.0 {
        return None;
    }
    Some(match (tip(f, g).is_some(), step) {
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
