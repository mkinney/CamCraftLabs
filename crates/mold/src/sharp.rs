//! Whether two faces meet at an angle along their edge ([`is_sharp`]), from the normals of the
//! two faces next to the edge, within what the mesh can show (CamCraftLabs#428, #565, #1064).
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::topo::{near, near_tri, sphere_centre};
use machinability::brep::Face;
use machinability::geom::{V, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// The sine of the least angle between the normals of a sharp edge (about 1.1 degrees).
const SHARP: f64 = 0.02;
/// A bend between two triangles of one face wider than this (radians, 45 degrees) is a fold or
/// a flipped triangle of the mesh, not the turn of a smooth face, and gives no slack.
const SMOOTH_BEND: f64 = std::f64::consts::FRAC_PI_4;

/// The angle between two unit vectors, in radians.
fn angle(a: V, b: V) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}

/// `n` without its part along the unit edge direction `t`, as a unit vector: the normal as seen
/// across the edge. `n` itself when there is no `t`, or nothing is left.
fn across(n: V, t: Option<V>) -> V {
    match t {
        Some(t) => {
            let m = sub(n, scale(t, dot(n, t)));
            if len(m) > 1e-9 { unit(m) } else { n }
        }
        None => n,
    }
}

/// The unit normal of triangle `t` of `f` (None for a sliver).
fn tri_normal(f: &Face, t: &[usize; 3]) -> Option<V> {
    let a = *f.vertices.get(t[0])?;
    let b = *f.vertices.get(t[1])?;
    let c = *f.vertices.get(t[2])?;
    let x = cross(sub(b, a), sub(c, a));
    (len(x) >= 1e-12).then(|| unit(x))
}

/// The distance from `p` to the segment `ab`.
fn to_segment(p: V, a: V, b: V) -> f64 {
    let ab = sub(b, a);
    let l = dot(ab, ab);
    let k = if l > 0.0 {
        (dot(sub(p, a), ab) / l).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(p, sub(a, scale(ab, -k))))
}

/// The sine of the angle under which two sides of a boundary run straight on (about 0.06 deg).
const STRAIGHT: f64 = 1e-3;

/// The boundary of `f` next to `p`: the direction of the side of a triangle that no other
/// triangle of the face shares, nearest to `p`, and whether the boundary runs straight there
/// (every boundary side that meets it at a corner runs along it). None when the face has no
/// such side.
fn boundary_at(f: &Face, p: V) -> Option<(V, bool)> {
    let mut sides: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for t in &f.triangles {
        for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *sides.entry((i.min(j), i.max(j))).or_default() += 1;
        }
    }
    let rim: Vec<(usize, usize, V, V)> = sides
        .into_iter()
        .filter(|(_, n)| *n == 1)
        .filter_map(|((i, j), _)| {
            let (a, b) = (*f.vertices.get(i)?, *f.vertices.get(j)?);
            (len(sub(b, a)) > 1e-9).then_some((i, j, a, b))
        })
        .collect();
    let &(i, j, a, b) = rim
        .iter()
        .min_by(|x, y| to_segment(p, x.2, x.3).total_cmp(&to_segment(p, y.2, y.3)))?;
    let d = unit(sub(b, a));
    let mut next = rim
        .iter()
        .filter(|s| (s.0, s.1) != (i, j) && [s.0, s.1].iter().any(|v| *v == i || *v == j))
        .peekable();
    let straight =
        next.peek().is_some() && next.all(|s| len(cross(d, unit(sub(s.3, s.2)))) < STRAIGHT);
    Some((d, straight))
}

/// The direction of the edge at `mid`, from the boundary of `a`, else of `b`.
fn edge_direction(a: &Face, b: &Face, mid: V) -> Option<V> {
    boundary_at(a, mid)
        .or_else(|| boundary_at(b, mid))
        .map(|(d, _)| d)
}

/// The centre of triangle `t` of `f`.
fn centre(f: &Face, t: &[usize; 3]) -> Option<V> {
    let a = *f.vertices.get(t[0])?;
    let b = *f.vertices.get(t[1])?;
    let c = *f.vertices.get(t[2])?;
    Some(scale(
        [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]],
        1.0 / 3.0,
    ))
}

/// True when `d` points more across the edge of direction `t` than along it (always without
/// `t`).
fn lies_across(d: V, t: Option<V>) -> bool {
    t.is_none_or(|t| {
        let along = dot(d, t);
        len(sub(d, scale(t, along))) >= along.abs()
    })
}

/// The largest bend across the edge (direction `t`) from triangle `i` of `f` to a triangle of
/// the face that shares a corner with it and lies across the edge from it (radians). The turn
/// along the edge is left out, as it is from the normals, and so are the triangles beside it
/// along the edge: on a cone cut into a fan, they reach far round the axis.
fn bend_across(f: &Face, i: usize, t: Option<V>) -> f64 {
    let Some(tri) = f.triangles.get(i) else {
        return 0.0;
    };
    let (Some(n), Some(c)) = (tri_normal(f, tri), centre(f, tri)) else {
        return 0.0;
    };
    f.triangles
        .iter()
        .filter(|u| u.iter().any(|v| tri.contains(v)))
        .filter(|u| centre(f, u).is_some_and(|d| lies_across(sub(d, c), t)))
        .filter_map(|u| tri_normal(f, u))
        .filter(|m| angle(n, *m) < SMOOTH_BEND)
        .map(|m| angle(across(n, t), across(m, t)))
        .fold(0.0, f64::max)
}

/// How far the true surface may lean, across the edge (direction `t`), from the normal of
/// triangle `i` of `f` anywhere over it: half its [`bend_across`]. A chord triangle of a curved
/// face is parallel to the surface somewhere inside it, and the surface turns by about the bend
/// to the next triangle over one triangle's width, so at the triangle's edge it leans by about
/// half of that (CamCraftLabs#1064: the first triangle of an 18 mm rounding leans 2.3 degrees
/// from the plane it is tangent to). Zero on a plane.
fn facet_slack(f: &Face, i: usize, t: Option<V>) -> f64 {
    bend_across(f, i, t) / 2.0
}

/// True when `f` has an exact normal at `p` ([`normal_at`]: a cylinder or sphere), or is a cone
/// at a curved rim: its triangles then show no bend across the edge.
fn exact_at(f: &Face, p: V) -> bool {
    let cylinder =
        f.kind == "cylinder" && f.axis.is_some() && f.origin.is_some() && f.concave.is_some();
    let sphere = !matches!(f.kind.as_str(), "plane" | "cylinder" | "cone" | "torus")
        && sphere_centre(f).is_some();
    let rim = f.kind == "cone" && boundary_at(f, p).is_some_and(|(_, straight)| !straight);
    cylinder || sphere || rim
}

/// The least bend across an edge (radians, about 0.06 degree) that names a radius; less is flat.
const LEAST_BEND: f64 = 1e-3;

/// The radius of `f` across its edge with `other` at `mid`, from the mesh, when the part file
/// gives none: a torus or a freeform rounding (CamCraftLabs#1064). A chord of a circle of radius
/// R that turns by a bend b is 2 R sin(b / 2) wide, so R is the width of the nearest triangle
/// across the edge over 2 sin(b / 2), with b its [`bend_across`]. None on a plane, a face with
/// an exact normal, or one that does not bend across the edge.
pub(crate) fn radius_across(f: &Face, other: &Face, mid: V) -> Option<f64> {
    if f.kind == "plane" || exact_at(f, mid) {
        return None;
    }
    let t = edge_direction(f, other, mid);
    let (i, _, n) = near_tri(f, mid)?;
    let tri = f.triangles.get(i)?;
    let b = bend_across(f, i, t);
    if b < LEAST_BEND {
        return None;
    }
    // The width of the triangle across the edge, in its own plane.
    let u = unit(cross(n, t?));
    let along_u: Vec<f64> = tri
        .iter()
        .filter_map(|k| f.vertices.get(*k))
        .map(|v| dot(*v, u))
        .collect();
    let lo = along_u.iter().copied().fold(f64::MAX, f64::min);
    let hi = along_u.iter().copied().fold(f64::MIN, f64::max);
    Some((hi - lo) / (2.0 * (b / 2.0).sin()))
}

/// The outward normal of `f` at its point `p`, and how far the true normal may lean from it
/// across the edge of direction `t`. A cylinder's own normal, along the radius: its nearest
/// triangle leans by up to half a mesh step, which made the tangent rounding of an inside corner
/// look sharp (CamCraftLabs#428). The same for a sphere, the patch where three roundings meet
/// (CamCraftLabs#565), with its centre from the mesh points. Both are exact. Any other face: the
/// normal of the nearest triangle, with its [`facet_slack`] (none on the rim of a cone).
fn normal_at(f: &Face, p: V, t: Option<V>) -> Option<(V, f64)> {
    if !matches!(f.kind.as_str(), "plane" | "cylinder" | "cone" | "torus")
        && let Some(c) = sphere_centre(f)
        && let Some((_, mesh)) = near(f, p)
    {
        let out = unit(sub(p, c));
        // The mesh says which side is outward.
        return Some((
            if dot(out, mesh) < 0.0 {
                scale(out, -1.0)
            } else {
                out
            },
            0.0,
        ));
    }
    if let ("cylinder", Some(a), Some(o), Some(concave)) =
        (f.kind.as_str(), f.axis, f.origin, f.concave)
    {
        let (a, d) = (unit(a), sub(p, o));
        let out = unit(sub(d, scale(a, dot(d, a))));
        if len(out) > 0.5 {
            return Some((if concave { scale(out, -1.0) } else { out }, 0.0));
        }
    }
    // A cone is straight along its generators: across a curved rim its triangles lean as the
    // true surface does, and only across a straight seam do they turn round its axis.
    let rim = exact_at(f, p);
    near_tri(f, p).map(|(i, _, n)| (n, if rim { 0.0 } else { facet_slack(f, i, t) }))
}

/// True when the two faces meet at an angle at `mid` (not tangent): their normals differ by
/// more than [`SHARP`], and so do they as seen across the edge, by more than the lean that the
/// mesh allows each one ([`normal_at`]). Across the edge, because a triangle of a curved face
/// turns along the edge too (the next one round a rounded end), and that turn is no crease; a
/// crease within the lean is below what the mesh shows (CamCraftLabs#1064).
pub fn is_sharp(a: &Face, b: &Face, mid: V) -> bool {
    let t = edge_direction(a, b, mid);
    match (normal_at(a, mid, t), normal_at(b, mid, t)) {
        (Some((na, sa)), Some((nb, sb))) => {
            len(cross(na, nb)) > SHARP
                && angle(across(na, t), across(nb, t)) > SHARP.asin() + sa + sb
        }
        _ => false,
    }
}
