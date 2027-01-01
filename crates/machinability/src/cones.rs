//! What a cone is and how it leans (CamCraftLabs#1619): a countersink in a hole, the point that a
//! drill leaves at the end of one, or a chamfer; its angle from the surface itself, not the mesh.
//! Provenance: our own geometry on the B-rep faces and the exact normals of their edges.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cone;
use crate::hole_cross::MAX_DRILL;
use crate::hole_stack::Next;
use crate::hole_wall::SLACK;

/// The flats of a mesh lean at most this much more or less than the true cone, as a cosine (our own
/// screen): an edge normal farther off than this is not the cone's, and the mesh is believed.
const NEAR: f64 = 0.05;
/// A cone comes to a point when a corner of its mesh lies this near the axis of its hole, in mm.
const POINT: f64 = 1e-2;
/// Two faces lie on one cone when their tips are no farther apart than this, in mm, and their
/// included angles differ by less than `SAME_ANGLE` degrees. What is nearer than `SAME` touches.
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

/// The least and the greatest cosine between a face's facet normals and `d`, when the face is a cone
/// about `d`: then every facet leans the same. None for any other face.
pub fn leans(f: &Face, d: V) -> Option<[f64; 2]> {
    let normals = corners(f).map(|[a, b, c]| cross(sub(b, a), sub(c, a)));
    let whole = normals.filter(|n| len(*n) > 1e-12);
    let [lo, hi] = hole_cone::span(whole.map(|n| dot(unit(n), d)));
    (lo <= hi && hi - lo < 0.04).then_some([lo, hi])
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

/// Where the cone of a face lies on the axis of a hole, as heights over the middle of the hole.
struct Place {
    tip: f64,
    /// The included angle in degrees, below zero for a cone that opens against the axis.
    opens: f64,
    /// The lowest and the highest end of the face.
    span: [f64; 2],
}

impl Place {
    /// None for a face that is not on one cone about the axis of `hole`. The ends of its edges and
    /// its tip lie on the surface itself, whatever the mesh is.
    fn of(brep: &Brep, hole: &CylGroup, f: &Face) -> Option<Place> {
        let edges = brep.edges.iter().filter(|e| e.faces.contains(&f.id));
        let ends = edges.flat_map(|e| [e.a, e.b]).chain(tip(f, hole));
        let high = |p: &V| dot(sub(*p, hole.centre), hole.axis);
        let ends: Vec<(f64, f64)> = ends.map(|p| (high(&p), len(from_axis(hole, p)))).collect();
        let low = ends.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
        let wide = ends.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
        if wide.1 - low.1 < SAME {
            return None;
        }
        let rise = (wide.0 - low.0) / (wide.1 - low.1);
        let tip = wide.0 - rise * wide.1;
        let on = |(h, r): &(f64, f64)| (tip + rise * r - h).abs() < SAME;
        let heights = ends.iter().map(|e| e.0);
        ends.iter().all(on).then(|| Place {
            tip,
            opens: 2.0 * 1.0_f64.atan2(rise.abs()).to_degrees().copysign(rise),
            span: hole_cone::span(heights),
        })
    }

    /// True when the other face goes on with this one: the same tip and angle, open to the same
    /// side, and no gap between them. Near tips are no proof: two blind holes can meet tip to tip
    /// with a thin web between them.
    fn joins(&self, other: &Place) -> bool {
        (self.tip - other.tip).abs() < SAME
            && (self.opens - other.opens).abs() < SAME_ANGLE
            && self.span[0] < other.span[1] + SAME
            && other.span[0] < self.span[1] + SAME
    }
}

/// The round holes of a part that a drill makes, with what lies beside each face.
pub struct Holes {
    all: Vec<CylGroup>,
    next: Next,
}

impl Holes {
    /// The rim of a wider bore is cut by a chamfer mill that goes round it, so its cone stays a
    /// chamfer.
    pub fn new(brep: &Brep) -> Holes {
        let mut all = cyl::groups(brep);
        all.retain(|g| g.is_hole() && 2.0 * g.radius <= MAX_DRILL + SLACK);
        let next = Next::new(brep);
        Holes { all, next }
    }

    /// True when the face `face` has an edge on the wall of the hole `g`.
    fn touches(&self, g: &CylGroup, face: usize) -> bool {
        g.faces.iter().any(|wall| self.next.meet(*wall, face))
    }

    /// The cone `face` and the cones that it is joined to by edges, over other cones too.
    fn beside(&self, brep: &Brep, face: usize) -> Vec<usize> {
        let mut all = vec![face];
        let mut k = 0;
        while let Some(f) = all.get(k).copied() {
            for n in self.next.of(f).filter(|n| is_cone(brep, *n)) {
                if !all.contains(&n) {
                    all.push(n);
                }
            }
            k += 1;
        }
        all
    }

    /// All faces of the one cone about the axis of the hole `g` that `face` is a part of, in halves
    /// or in bands. Of these only some touch the wall of the hole, or have the tip.
    fn whole(&self, brep: &Brep, g: &CylGroup, face: usize) -> Vec<usize> {
        let place = |f: usize| Place::of(brep, g, brep.faces.get(f)?);
        let mut all = vec![face];
        let mut places: Vec<Place> = place(face).into_iter().collect();
        // Two halves can touch the same wall and have no common edge in the file.
        let on_wall = g.faces.iter().flat_map(|w| self.next.of(*w));
        let mut rest = self.beside(brep, face);
        rest.extend(on_wall.filter(|f| is_cone(brep, *f)));
        rest.sort_unstable();
        rest.dedup();
        let mut rest: Vec<(usize, Place)> = rest
            .into_iter()
            .filter(|f| *f != face)
            .filter_map(|f| Some((f, place(f)?)))
            .collect();
        while let Some(k) = rest
            .iter()
            .position(|(_, p)| places.iter().any(|q| q.joins(p)))
        {
            let (f, p) = rest.remove(k);
            all.push(f);
            places.push(p);
        }
        all
    }

    /// The axis of the cone `f` itself: that of a face beside it, or beside a cone it is joined to,
    /// when the cone is round about it. None when no such face tells it.
    pub fn axis(&self, brep: &Brep, f: &Face) -> Option<V> {
        let cones = self.beside(brep, f.id).into_iter();
        let cones = cones.filter_map(|g| brep.faces.get(g));
        let mut axes = cones.filter_map(|g| hole_cone::cone(brep, &self.next, g).map(|c| c.1));
        axes.find(|a| leans(f, *a).is_some())
    }
}

fn is_cone(brep: &Brep, face: usize) -> bool {
    brep.faces.get(face).is_some_and(|f| f.kind == "cone")
}

/// The ends of `holes` that a cone closes in a point, each once.
pub fn ends<'a>(brep: &Brep, holes: &'a Holes) -> Vec<End<'a>> {
    let mut out: Vec<End> = Vec::new();
    for f in brep.faces.iter().filter(|f| f.kind == "cone") {
        if out.iter().any(|end| end.faces.contains(&f.id)) {
            continue;
        }
        let Some(hole) = holes.all.iter().find(|g| holes.touches(g, f.id)) else {
            continue;
        };
        if in_hole(brep, holes, f.id, hole.axis) != Some(InHole::Point) {
            continue;
        }
        let Some(cos) = tilt_cos(brep, f.id, hole.axis) else {
            continue;
        };
        out.push(End {
            faces: holes.whole(brep, hole, f.id),
            hole,
            included: 2.0 * cos.abs().clamp(0.0, 1.0).asin().to_degrees(),
        });
    }
    out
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

/// What the cone that `face` is a part of is to the round hole whose wall it touches, `d` along its
/// axis; None for a cone that touches no hole, or that looks away from the hole's axis (a chamfer on
/// the outside of a tube).
pub fn in_hole(brep: &Brep, holes: &Holes, face: usize, d: V) -> Option<InHole> {
    let f = brep.faces.get(face)?;
    let beside = holes.beside(brep, face);
    let mut own = holes.all.iter().filter_map(|g| {
        let on_wall = |f: &usize| holes.touches(g, *f);
        if dot(g.axis, d).abs() <= 0.9999 || !beside.iter().any(on_wall) {
            return None;
        }
        let whole = holes.whole(brep, g, face);
        whole.iter().any(on_wall).then_some((g, whole))
    });
    let (g, whole) = own.next()?;
    let step = own.next().is_some();
    // The largest facet tells on which side of the cone the material lies.
    let facet = |[a, b, c]: [V; 3]| (cross(sub(b, a), sub(c, a)), add(a, add(b, c)));
    let (n, sum) = corners(f)
        .map(facet)
        .max_by(|x, y| len(x.0).total_cmp(&len(y.0)))?;
    if dot(n, from_axis(g, scale(sum, 1.0 / 3.0))) >= 0.0 {
        return None;
    }
    let closed = |f: &usize| brep.faces.get(*f).is_some_and(|f| tip(f, g).is_some());
    Some(match (whole.iter().any(closed), step) {
        (true, _) => InHole::Point,
        (false, true) => InHole::Step,
        (false, false) => InHole::Sink,
    })
}
