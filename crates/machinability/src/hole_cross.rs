//! Holes that cross another hole, break into a pocket, or start or end on a curved face
//! (MACH-HOLE-CROSS, CamCraftLabs#636).
//! Provenance: our own geometry (shared mesh points of neighbour faces, rays from the hole axis);
//! the guideline is Bralla, Design for Manufacturability Handbook, 2nd ed., pp. 4.49-4.50, 4.52.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, add, dot, scale, sub, unit};
use crate::hole_open::{depths, frame, neighbours, off_axis, parallel, rim, side};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::text::{f2, faces, tr};

const RULE: &str = "MACH-HOLE-CROSS";
/// A wider hole is bored or milled, not drilled (the widest common drill of holes.rs), mm.
pub const MAX_DRILL: f64 = 32.0;
/// An end is curved when its rim rises and falls by more than this many diameters. A flatter one
/// (a small hole in a large round) is as good as square to the drill.
const CURVED: f64 = 0.01;
/// Rays round the axis at one depth.
const RAYS: usize = 72;
/// The first ray's angle: no ray runs along a wall that is parallel to a part axis.
const FIRST: f64 = 0.0123;
/// The wall is gone on one side when one opening takes this many of the rays (170 degrees: the
/// axis is in the open, or on the wall).
const ONE_SIDE: usize = 34;
/// Depth levels over an opening.
const LEVELS: usize = 24;
/// Two points of a wall closer in depth than this are at one depth, mm.
const SAME_DEPTH: f64 = 1e-3;
/// The wall must be gone on one side over this many diameters of depth.
const ONE_SIDE_DEPTH: f64 = 0.1;

pub fn check(rules: &Rules, brep: &Brep, mesh: &Mesh) -> Vec<Hit> {
    let groups = cyl::groups(brep);
    let holes: Vec<&CylGroup> = groups
        .iter()
        .filter(|g| g.is_hole() || has_full_ring(brep, mesh, g))
        .collect();
    let mut out = Vec::new();
    for (i, g) in holes.iter().enumerate() {
        let drilled = 2.0 * g.radius <= MAX_DRILL;
        let next = neighbours(brep, &g.faces);
        // Another hole: one finding for the two, at the first of them.
        for other in holes.iter().skip(i + 1) {
            if !(drilled || 2.0 * other.radius <= MAX_DRILL) || coaxial(g, other) {
                continue;
            }
            if next.iter().any(|f| other.faces.contains(f)) {
                out.push(crossing(rules, brep, mesh, g, other));
            }
        }
        if !drilled {
            continue;
        }
        let of_hole = |f: &usize| holes.iter().any(|h| h.faces.contains(f));
        let mut own: Vec<&Face> = next
            .iter()
            .filter(|f| !of_hole(f))
            .filter_map(|f| brep.faces.get(*f))
            .collect();
        if let Some((faces, edge)) = side(brep, g, &own) {
            out.push(pocket(rules, mesh, g, &faces, &edge));
            own.retain(|f| !faces.contains(&f.id));
        }
        let ends = curved_ends(brep, g, &own);
        if !ends.is_empty() {
            out.push(curved(rules, g, &ends));
        }
    }
    out
}

/// The same axis line: a stepped hole or a counterbore.
fn coaxial(a: &CylGroup, b: &CylGroup) -> bool {
    dot(a.axis, b.axis).abs() > 0.9999 && off_axis(a, b.centre) < 1e-2
}

/// The curved faces that the hole starts or ends on, also behind a countersink.
fn curved_ends(brep: &Brep, g: &CylGroup, next: &[&Face]) -> Vec<usize> {
    let d = 2.0 * g.radius;
    let mut out = Vec::new();
    for f in next {
        let edge = rim(brep, &g.faces, &[f.id]);
        if is_curved_end(g, f, &edge, d) {
            out.push(f.id);
        } else if f.kind == "cone" {
            for k in neighbours(brep, &[f.id]) {
                if g.faces.contains(&k) || out.contains(&k) || same_cone(brep, f.id, k) {
                    continue;
                }
                if let Some(o) = brep.faces.get(k)
                    && is_curved_end(g, o, &rim(brep, &[f.id], &[k]), d)
                {
                    out.push(k);
                }
            }
        }
    }
    out
}

/// True when `a` and `b` are two faces of one cone, split along a seam: the surface runs smooth
/// over the edge between them, so that edge is a seam of the cone and not a step between two
/// cones (CamCraftLabs#1637). The reader's exact normals of the two faces agree along a seam; a
/// file that gives none: the seam of a cone is its generatrix, a straight line.
fn same_cone(brep: &Brep, a: usize, b: usize) -> bool {
    let cone = |id: usize| brep.faces.get(id).is_some_and(|f| f.kind == "cone");
    if !(cone(a) && cone(b)) {
        return false;
    }
    brep.edges.iter().any(|e| {
        e.faces.len() == 2
            && e.faces.contains(&a)
            && e.faces.contains(&b)
            && match &e.normals {
                Some([x, y]) => dot(unit(*x), unit(*y)) > 1.0 - 1e-6,
                None => e.line,
            }
    })
}

/// True for a face, not flat, whose rim round the hole rises and falls at one end, or that falls
/// away from the hole on all sides (a ball or a dome). A countersink, a rounded mouth and a
/// ball-end floor have a level rim and do not fall away. A cylinder parallel to the hole is the
/// next step of the hole, or opens its side ([`side`]).
fn is_curved_end(g: &CylGroup, f: &Face, rim: &[V], d: f64) -> bool {
    if f.kind == "plane" || (f.kind == "cylinder" && parallel(g, f)) {
        return false;
    }
    let (low, high): (Vec<V>, Vec<V>) = rim
        .iter()
        .partition(|p| dot(sub(**p, g.centre), g.axis) < 0.0);
    [low, high].iter().filter(|end| !end.is_empty()).any(|end| {
        let (lo, hi) = depths(g, end);
        hi - lo > CURVED * d
            || (matches!(f.kind.as_str(), "sphere" | "other") && falls_away(g, f, end, d))
    })
}

/// True when every point of the face lies outside the rim and below it, and the round through
/// the rim and such a point stands more than `CURVED` diameters high inside the hole.
fn falls_away(g: &CylGroup, f: &Face, rim: &[V], d: f64) -> bool {
    let height = |p: &V| dot(sub(*p, g.centre), g.axis);
    let level = rim.iter().map(height).sum::<f64>() / rim.len() as f64;
    let out = level.signum();
    let r = rim.iter().map(|p| off_axis(g, *p)).fold(0.0, f64::max);
    let mut high = 0.0_f64;
    for v in &f.vertices {
        let (far, drop) = (off_axis(g, *v), (level - height(v)) * out);
        if far < r * 0.999 || drop < -1e-3 * d {
            return false;
        }
        if far > 1.01 * r && drop > 0.0 {
            // The radius of the round from its chord, then its height over the hole.
            let round = (far * far - r * r) / (2.0 * drop);
            high = high.max(r * r / (2.0 * round));
        }
    }
    high > CURVED * d
}

/// True when ray `k` from the axis at depth `t` (from the middle of the hole) finds the wall of
/// the hole. With `inner`, a face nearer than the wall (the flat of a D-shaped bore) counts too.
fn finds_wall(mesh: &Mesh, g: &CylGroup, t: f64, k: usize, inner: bool) -> bool {
    let (u, v) = frame(g);
    let a = FIRST + std::f64::consts::TAU * k as f64 / RAYS as f64;
    let d = add(scale(u, a.cos()), scale(v, a.sin()));
    let Some((far, tri)) = mesh.hit(add(g.centre, scale(g.axis, t)), d) else {
        return false;
    };
    let own = |t: &crate::geom::Tri| g.faces.contains(&t.face);
    (inner && far < 0.98 * g.radius) || mesh.tris.get(tri).is_some_and(own)
}

/// The middle of each of `LEVELS` equal steps from `lo` to `hi`.
fn levels(lo: f64, hi: f64) -> impl Iterator<Item = f64> {
    (0..LEVELS).map(move |k| lo + (hi - lo) * (k as f64 + 0.5) / LEVELS as f64)
}

/// True when the wall goes all the way round at some depth. A hole that a pocket opens over most
/// of its depth covers too small an angle for [`CylGroup::is_hole`], but below the pocket it is a
/// whole ring; a round pocket corner, a slot end and a corner relief never are. The wall changes
/// only at the depth of one of its points, so one look between each two depths misses no ring,
/// however short.
pub(crate) fn has_full_ring(brep: &Brep, mesh: &Mesh, g: &CylGroup) -> bool {
    let mut at: Vec<f64> = g
        .faces
        .iter()
        .filter_map(|f| brep.faces.get(*f))
        .flat_map(|f| &f.vertices)
        .map(|p| dot(sub(*p, g.centre), g.axis))
        .collect();
    at.sort_by(f64::total_cmp);
    at.windows(2)
        .filter(|w| w[1] - w[0] > SAME_DEPTH)
        .any(|w| (0..RAYS).all(|k| finds_wall(mesh, g, (w[0] + w[1]) / 2.0, k, false)))
}

/// True when the drill has metal on one side only over a real part of the opening: one
/// opening takes 170 degrees or more of the wall, so the axis is in the open (or on the wall) and
/// nothing holds the point. Two openings opposite each other push the drill both ways and do not
/// count.
fn one_sided(mesh: &Mesh, g: &CylGroup, edge: &[V]) -> bool {
    let h = g.depth / 2.0;
    let (lo, hi) = depths(g, edge);
    let (lo, hi) = (lo.max(-h), hi.min(h));
    let bad = levels(lo, hi)
        .filter(|t| {
            let wall: [bool; RAYS] = std::array::from_fn(|k| finds_wall(mesh, g, *t, k, true));
            let gone = wall.iter().filter(|w| !**w).count();
            let starts = (0..RAYS)
                .filter(|&k| wall[k] && !wall[(k + 1) % RAYS])
                .count();
            starts == 1 && gone >= ONE_SIDE
        })
        .count();
    bad as f64 * (hi - lo) / LEVELS as f64 > ONE_SIDE_DEPTH * 2.0 * g.radius
}

fn name(g: &CylGroup) -> String {
    tr!("hole.name", d = f2(2.0 * g.radius))
}

fn place(g: &CylGroup) -> String {
    tr!("hole.at", d = f2(2.0 * g.radius), at = p3(g.centre))
}

const POINT_IN_OPEN: &str = "cross.point_open";
const POINT_IN_SOLID: &str = "cross.point_solid";

fn point(bad: bool) -> Option<(String, String)> {
    let got = if bad { POINT_IN_OPEN } else { POINT_IN_SOLID };
    Some((tr!(got), tr!("cross.limit")))
}

/// Two holes that meet. Drilled in the right order, the second drill keeps its point in solid
/// material when either hole has enough wall left; only when neither has is it the bad case.
fn crossing(rules: &Rules, brep: &Brep, mesh: &Mesh, a: &CylGroup, b: &CylGroup) -> Hit {
    let edge = rim(brep, &a.faces, &b.faces);
    let (bad_a, bad_b) = (one_sided(mesh, a, &edge), one_sided(mesh, b, &edge));
    let first =
        |x: &CylGroup, y: &CylGroup| tr!("cross.first", first = place(x), second = place(y));
    let extra = match (bad_a, bad_b) {
        (true, true) => tr!("cross.one_side"),
        (true, false) => first(a, b),
        (false, true) => first(b, a),
        (false, false) => String::new(),
    };
    let n = edge.len().max(1) as f64;
    let at = scale(edge.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / n);
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!("cross.meet.what", a = name(a), b = name(b)),
            detail: tr!("place.two", a = place(a), b = place(b)),
            measure: point(bad_a && bad_b),
            extra,
            faces: a.faces.iter().chain(&b.faces).copied().collect(),
            at,
        },
    )
}

fn face_list(ids: &[usize]) -> String {
    let n: Vec<String> = ids.iter().map(usize::to_string).collect();
    faces(&n)
}

/// A hole whose side is open to a pocket, a step or the outside of the part.
fn pocket(rules: &Rules, mesh: &Mesh, g: &CylGroup, open: &[usize], edge: &[V]) -> Hit {
    let bad = one_sided(mesh, g, edge);
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!("cross.side.what", hole = name(g), faces = face_list(open)),
            detail: place(g),
            measure: point(bad),
            extra: if bad {
                tr!("cross.one_side")
            } else {
                String::new()
            },
            faces: g.faces.iter().chain(open).copied().collect(),
            at: g.centre,
        },
    )
}

/// A hole that starts or ends on a curved face.
fn curved(rules: &Rules, g: &CylGroup, ends: &[usize]) -> Hit {
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!("cross.curved.what", hole = name(g), faces = face_list(ends)),
            detail: place(g),
            measure: Some((tr!("cross.curved.measure"), tr!("cross.curved.limit"))),
            extra: String::new(),
            faces: g.faces.iter().chain(ends).copied().collect(),
            at: g.centre,
        },
    )
}

#[cfg(test)]
#[path = "hole_cross_tests.rs"]
mod tests;
