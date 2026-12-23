//! Outside corners of MOLD-CORNER (CamCraftLabs#614): the outside corner behind an inside corner, its radius and the section across the corner along the corner's bisector.
//! Provenance: our own geometry; the rule (outside radius = inside radius + wall) and its sources are in data/mold/rules.json.

use crate::bosses::Boss;
use crate::catalog::{f2, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::ribs;
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{adjacency, cluster, is_concave_edge, is_sharp_edge, middle, near, pair};
use machinability::brep::{Brep, Edge};
use machinability::cyl::{self, CylGroup};
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeSet;

/// The widest inside rounding that is still a corner between two walls, in radians (just under
/// a half turn; a wider arc is a slot end or a hole).
const MAX_ARC: f64 = 3.0;
/// An edge lies in the parting plane when both its ends are this close to it, in mm.
const PARTING_TOL: f64 = 0.01;
/// The ray starts this far inside the part, in mm, and the section adds it back.
const START: f64 = 1e-3;

/// What the corner measure needs of the check: the nominal wall, the pull and the height of the
/// flat parting plane along the pull.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub wall: f64,
    pub pull: V,
    pub parting: f64,
}

impl Frame {
    fn usable(&self) -> bool {
        self.wall.is_finite()
            && self.wall > 0.0
            && self.parting.is_finite()
            && self.pull.iter().all(|x| x.is_finite())
            && len(self.pull) > 1e-9
    }
}

/// The outside corner that the bisector of an inside corner leaves the part through.
#[derive(Debug, Clone, PartialEq)]
pub struct Outside {
    /// The section across the corner along the bisector, in mm.
    pub section: f64,
    /// The outside radius in mm; 0 for a sharp outside edge.
    pub radius: f64,
    /// A point on the sharp outside edge (the point a fillet step names); None when it is round.
    pub edge: Option<V>,
    /// The faces of the outside corner: the two faces of the edge, or the outside rounding.
    pub faces: Vec<usize>,
}

/// A rounded inside corner and the outside corner behind it.
#[derive(Debug, Clone)]
pub struct Corner {
    /// The faces of the inside rounding.
    pub inside: Vec<usize>,
    /// The inside radius in mm.
    pub radius: f64,
    /// The middle of the inside rounding, where the bisector starts.
    pub at: V,
    pub outside: Outside,
}

/// The faces where an inside corner is a joint, not a corner between two walls: the faces of the
/// bosses and the sides of the ribs. The check and the Round corners fix both leave these out.
pub fn joints(brep: &Brep, field: &Field, bosses: &[Boss], pull: V) -> BTreeSet<usize> {
    bosses
        .iter()
        .flat_map(|b| b.faces.iter().chain(&b.hole_faces).copied())
        .chain(ribs::find(brep, field, pull).iter().flat_map(|r| r.sides))
        .collect()
}

/// The section across a right-angled corner of two walls `t` thick, with inside radius `ri` and
/// outside radius `ro`, along the bisector: sqrt(2) (t + ri) - ri - (sqrt(2) - 1) ro. It is `t`
/// when ro = ri + t (both arcs on one centre). Our own geometry; the check measures the section
/// on the part, so it is not limited to right angles.
pub fn right_section(t: f64, ri: f64, ro: f64) -> f64 {
    let r2 = std::f64::consts::SQRT_2;
    r2 * (t + ri) - ri - (r2 - 1.0) * ro
}

/// The distance from `p` to the segment `a`-`b`.
fn segment_dist(p: V, a: V, b: V) -> f64 {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let k = if l2 > 1e-18 {
        (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(p, add(a, scale(ab, k))))
}

/// The outside corner met by a ray from `from` (on the inside corner) along `d` (into the part),
/// for an inside corner that runs along `along`. None when the ray leaves through no outside
/// corner (a rib or a wall that meets another one, a thick block), or through an edge that lies
/// in the parting plane, which stays sharp so the two halves shut off on it.
fn facing(brep: &Brep, mesh: &Mesh, from: V, d: V, along: V, f: &Frame) -> Option<Outside> {
    let o = add(from, scale(d, START));
    let (s, k) = mesh.hit(o, d)?;
    let section = s + START;
    if !section.is_finite() {
        return None;
    }
    let q = add(o, scale(d, s));
    let face = brep.faces.get(mesh.tris.get(k)?.face)?;
    let parallel = |a: V| dot(unit(a), along).abs() > 0.9;
    if face.kind == "cylinder" && face.concave == Some(false) && face.axis.is_some_and(parallel) {
        return Some(Outside {
            section,
            radius: face.radius.filter(|r| r.is_finite()).unwrap_or(0.0),
            edge: None,
            faces: vec![face.id],
        });
    }
    let reach = 0.5 * f.wall;
    let edge = brep
        .edges
        .iter()
        .filter(|e| parallel(sub(e.b, e.a)) && segment_dist(q, e.a, e.b) <= reach)
        .filter(|e| {
            pair(brep, e).is_some_and(|(a, b)| is_sharp_edge(e, a, b) && !is_concave_edge(e, a, b))
        })
        .min_by(|a, b| segment_dist(q, a.a, a.b).total_cmp(&segment_dist(q, b.a, b.b)))?;
    let on_parting = |p: V| (dot(p, unit(f.pull)) - f.parting).abs() < PARTING_TOL;
    if on_parting(edge.a) && on_parting(edge.b) {
        return None;
    }
    Some(Outside {
        section,
        radius: 0.0,
        edge: Some(edge.mid),
        faces: edge.faces.clone(),
    })
}

/// The direction from the axis of an inside rounding to the middle of its arc (into the part),
/// from the angles of its mesh points about the axis. None when the arc is no corner.
pub(crate) fn bisector(brep: &Brep, g: &CylGroup) -> Option<V> {
    let a = unit(g.axis);
    let perp = |v: &V| {
        let r = sub(*v, g.centre);
        sub(r, scale(a, dot(r, a)))
    };
    let points: Vec<V> = g
        .faces
        .iter()
        .filter_map(|i| brep.faces.get(*i))
        .flat_map(|f| f.vertices.iter().map(perp))
        .filter(|p| len(*p) > 1e-9)
        .collect();
    let u = unit(*points.first()?);
    let w = cross(a, u);
    let (lo, hi) = points
        .iter()
        .map(|p| dot(*p, w).atan2(dot(*p, u)))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    let span = hi - lo;
    if !span.is_finite() || !(1e-3..=MAX_ARC).contains(&span) {
        return None;
    }
    let m = (lo + hi) / 2.0;
    let d = unit(add(scale(u, m.cos()), scale(w, m.sin())));
    (len(d) > 0.5).then_some(d)
}

/// Each rounded inside corner (a concave cylinder that is no hole) with the outside corner
/// behind it. A rounding next to a face of `skip` (rib sides, bosses) is left out: there the
/// inside corner is a joint, not a corner between two walls.
pub fn rounded(brep: &Brep, mesh: &Mesh, f: &Frame, skip: &BTreeSet<usize>) -> Vec<Corner> {
    if !f.usable() {
        return Vec::new();
    }
    let adj = adjacency(brep);
    let near_skip = |x: &usize| {
        skip.contains(x)
            || adj
                .get(*x)
                .is_some_and(|n| n.iter().any(|y| skip.contains(y)))
    };
    cyl::groups(brep)
        .into_iter()
        .filter(|g| !g.is_hole() && g.radius.is_finite() && g.radius > 0.0)
        .filter(|g| !g.faces.iter().any(near_skip))
        .filter_map(|g| {
            let d = bisector(brep, &g)?;
            let at = add(g.centre, scale(d, g.radius));
            let outside = facing(brep, mesh, at, d, g.axis, f)?;
            Some(Corner {
                inside: g.faces,
                radius: g.radius,
                at,
                outside,
            })
        })
        .collect()
}

/// The outside corner behind a sharp inside edge `e`, along the bisector of its two faces.
pub fn behind_edge(brep: &Brep, mesh: &Mesh, e: &Edge, f: &Frame) -> Option<Outside> {
    if !f.usable() {
        return None;
    }
    let (a, b) = pair(brep, e)?;
    let (_, na) = near(a, e.mid)?;
    let (_, nb) = near(b, e.mid)?;
    let d = unit(scale(add(na, nb), -1.0));
    if len(d) < 0.5 {
        return None;
    }
    facing(brep, mesh, e.mid, d, unit(sub(e.b, e.a)), f)
}

/// The rounded inside corners whose section across the corner is over the limit, as MOLD-CORNER
/// findings. Corners that share a wall are one finding, measured at the thickest.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    f: &Frame,
    skip: &BTreeSet<usize>,
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("MOLD-CORNER", "outside_section_ratio")?;
    let limit = ratio * f.wall;
    let over: Vec<Corner> = rounded(brep, mesh, f, skip)
        .into_iter()
        .filter(|c| c.outside.section > limit + 1e-6)
        .collect();
    let adj = adjacency(brep);
    let walls: Vec<BTreeSet<usize>> = over
        .iter()
        .map(|c| {
            c.inside
                .iter()
                .flat_map(|x| adj.get(*x).into_iter().flatten().copied())
                .chain(c.outside.faces.iter().copied())
                .collect()
        })
        .collect();
    let mut out = Vec::new();
    for group in cluster(over.len(), |i, j| !walls[i].is_disjoint(&walls[j])) {
        let Some(worst) = group
            .iter()
            .map(|&k| &over[k])
            .max_by(|a, b| a.outside.section.total_cmp(&b.outside.section))
        else {
            continue;
        };
        let faces: BTreeSet<usize> = group
            .iter()
            .flat_map(|&k| over[k].inside.iter().chain(&over[k].outside.faces).copied())
            .collect();
        let faces: Vec<usize> = faces.into_iter().collect();
        let inside: BTreeSet<usize> = group
            .iter()
            .flat_map(|&k| over[k].inside.iter().copied())
            .collect();
        let inside: Vec<usize> = inside.into_iter().collect();
        let at = middle(&group.iter().map(|&k| over[k].at).collect::<Vec<_>>());
        let (s, t, ri, ro) = (
            worst.outside.section,
            f.wall,
            worst.radius,
            worst.outside.radius,
        );
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-CORNER",
                severity: None,
                what: tr!(
                    "corner.outside.what",
                    n = group.len(),
                    inside = f2(ri),
                    faces = face_list(&inside),
                    section = f2(s),
                    times = f2(s / t)
                ),
                detail: tr!(
                    "corner.outside.place",
                    faces = face_list(&faces),
                    at = p3(at)
                ),
                measure: Some((
                    tr!(
                        "corner.outside.measure",
                        section = f2(s),
                        times = f2(s / t),
                        t = f2(t),
                        outside = f2(ro)
                    ),
                    tr!(
                        "corner.outside.limit",
                        max = f2(limit),
                        ratio = ratio,
                        outside = f2(ri + t),
                        inside = f2(ri)
                    ),
                )),
                extra: tr!("corner.outside.why", t = f2(t), ratio = ratio),
                first_fix: None,
                faces,
                at,
            },
        ));
    }
    Ok(out)
}
