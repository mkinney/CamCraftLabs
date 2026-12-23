//! Whether two faces meet at an angle along their edge ([`is_sharp`]), and the radius of a
//! rounding across its edge ([`radius_across`]), from the mesh points next to the edge
//! (CamCraftLabs#428, #565, #1064).
//!
//! The points of the mesh lie on the true surface, but its triangles do not: next to a round
//! edge a triangle leans by some degrees, by the width of its row and by the chord of the edge.
//! So a curved face is judged by its [`Profile`]: the points near the edge, turned round the
//! edge's own circle into one plane, and the circle through the edge and two of them.
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::topo::{near, near_tri, sphere_centre};
use machinability::brep::Face;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// The sine of the least angle between the normals of a sharp edge (about 1.1 degrees).
const SHARP: f64 = 0.02;
/// Points closer than this are the same point (mm).
const SAME: f64 = 1e-6;
/// The sine of the angle under which three points count as on one line.
const COLLINEAR: f64 = 1e-6;
/// The nearer profile point lies between this share of the distance of the further one and the
/// rest to it: closer to either end it says nothing about the curve.
const SPREAD: f64 = 0.02;
/// A point of the next ring that lies off the circle by more than this share of its distance
/// shows a bend that is not even (CamCraftLabs#1078).
const ON: f64 = 1e-3;
/// The point of the next ring lies at least this many times as far from the edge as the
/// furthest one of the first: closer, the cubic through them says little.
const NEXT: f64 = 1.25;
/// How often the cubic is fitted again along the direction of the fit before.
const FITS: usize = 4;

/// The edge of a face near one of its points: a circle (its centre and unit axis), or a line.
struct Rim {
    /// The unit direction of the edge at the point.
    t: V,
    /// The centre and the unit axis of the edge's circle; None for a line.
    circle: Option<(V, V)>,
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
    len(sub(p, add(a, scale(ab, k))))
}

/// The sides of the triangles of `f` that no other triangle of the face shares.
fn boundary(f: &Face) -> Vec<(V, V)> {
    let mut sides: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for t in &f.triangles {
        for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *sides.entry((i.min(j), i.max(j))).or_default() += 1;
        }
    }
    sides
        .into_iter()
        .filter(|(_, n)| *n == 1)
        .filter_map(|((i, j), _)| Some((*f.vertices.get(i)?, *f.vertices.get(j)?)))
        .filter(|(a, b)| len(sub(*b, *a)) > SAME)
        .collect()
}

/// The [`Rim`] of `f` at `mid`, a point of its edge: through `mid` and the boundary points on
/// either side of it. None when the face has no boundary there.
fn rim_at(f: &Face, mid: V) -> Option<Rim> {
    let sides = boundary(f);
    let &(a, b) = sides
        .iter()
        .min_by(|x, y| to_segment(mid, x.0, x.1).total_cmp(&to_segment(mid, y.0, y.1)))?;
    let is_mid = |p: V| len(sub(p, mid)) <= SAME;
    let (p, q) = if is_mid(a) || is_mid(b) {
        // `mid` is a boundary point itself: the next point back, on the side that runs
        // straightest on.
        let q = if is_mid(a) { b } else { a };
        let on = unit(sub(q, mid));
        let back = sides
            .iter()
            .filter_map(|(x, y)| match (is_mid(*x), is_mid(*y)) {
                (true, false) => Some(*y),
                (false, true) => Some(*x),
                _ => None,
            })
            .map(|p| (dot(unit(sub(p, mid)), on), p))
            .min_by(|x, y| x.0.total_cmp(&y.0))?;
        // No point behind it (a corner of the face): the side itself is the direction.
        if back.0 > -0.5 {
            return Some(Rim {
                t: on,
                circle: None,
            });
        }
        (back.1, q)
    } else {
        (a, b)
    };
    let (u, w) = (sub(p, mid), sub(q, mid));
    let x = cross(u, w);
    if len(x) <= COLLINEAR * len(u) * len(w) {
        return Some(Rim {
            t: unit(sub(q, p)),
            circle: None,
        });
    }
    // The circle through three points, from `mid`: ((u.u) w - (w.w) u) x (u x w) / 2 |u x w|^2.
    let m = sub(scale(w, dot(u, u)), scale(u, dot(w, w)));
    let centre = add(mid, scale(cross(m, x), 0.5 / dot(x, x)));
    let k = unit(x);
    Some(Rim {
        t: unit(cross(k, sub(mid, centre))),
        circle: Some((centre, k)),
    })
}

impl Rim {
    /// `p` moved along the edge to the plane across it at `mid`, from `mid`: turned round the
    /// edge's circle, or moved along its line. It keeps its distance from the edge.
    fn to_plane(&self, p: V, mid: V) -> V {
        match self.circle {
            Some((c, k)) => {
                let d = sub(p, c);
                let up = dot(d, k);
                let radial = len(sub(d, scale(k, up)));
                sub(
                    add(c, add(scale(k, up), scale(unit(sub(mid, c)), radial))),
                    mid,
                )
            }
            None => {
                let d = sub(p, mid);
                sub(d, scale(self.t, dot(d, self.t)))
            }
        }
    }
}

/// A face across its edge at one point.
struct Profile {
    /// The unit normal of the surface at the edge, square to the edge.
    normal: V,
    /// The radius of the surface across the edge, in mm; None when it runs straight there.
    radius: Option<f64>,
}

/// The [`Profile`] of `f` at `mid`, a point of its edge, from triangle `i` next to it (unit
/// normal `n`) and the triangles that share a corner with it. Their corners, moved along the
/// edge into one plane ([`Rim::to_plane`]), lie on the curve that the face follows across the
/// edge. The circle through `mid`, the furthest of them and the one nearest to half way gives
/// the direction and the radius at the edge, whatever the widths of the rows are. That is exact
/// for a rounding of constant radius along a line or a circle, and for a cone at its rim. With
/// one row of points only, the chord to it. None without a boundary or such a point.
fn profile(f: &Face, i: usize, n: V, mid: V) -> Option<Profile> {
    let rim = rim_at(f, mid)?;
    let tri = f.triangles.get(i)?;
    let ring = |corners: &[usize]| -> Vec<usize> {
        f.triangles
            .iter()
            .filter(|u| u.iter().any(|v| corners.contains(v)))
            .flatten()
            .copied()
            .collect()
    };
    let near_ring = ring(tri);
    let in_plane = |ks: &[usize]| -> Vec<V> {
        ks.iter()
            .filter_map(|k| f.vertices.get(*k))
            .map(|p| rim.to_plane(*p, mid))
            .collect()
    };
    let points = in_plane(&near_ring);
    let far = *points.iter().max_by(|a, b| len(**a).total_cmp(&len(**b)))?;
    let l = len(far);
    if l <= SAME {
        return None;
    }
    let off_half = |p: &V| (len(*p) - l / 2.0).abs();
    let half = points
        .iter()
        .filter(|p| len(**p) > SPREAD * l && len(sub(**p, far)) > SPREAD * l)
        .min_by(|a, b| off_half(a).total_cmp(&off_half(b)));
    // The direction of the curve at `mid`, and its radius. On the circle through 0, h and f the
    // centre c is ((h.h) f - (f.f) h) x (h x f) / 2 |h x f|^2, and the direction is square to it.
    let (along, centre) = match half {
        Some(&h) => {
            let x = cross(h, far);
            if len(x) <= COLLINEAR * len(h) * l {
                (far, None)
            } else {
                let m = sub(scale(far, dot(h, h)), scale(h, dot(far, far)));
                let c = scale(cross(m, x), 0.5 / dot(x, x));
                (cross(c, unit(x)), Some(c))
            }
        }
        None => (far, None),
    };
    let radius = centre.map(len);
    // The off-set of a point `p` from that curve: from the circle's radius, or from the line.
    let off = |p: V| match centre {
        Some(c) => (len(sub(p, c)) - len(c)).abs(),
        None => from_line(p, far),
    };
    // The points of this ring all lie on that circle (or line) when the face is turned round the
    // edge or runs along it; when they do not, the plane across the edge shows no single curve,
    // and the circle is kept as it is.
    let on_curve = points
        .iter()
        .filter(|p| len(**p) > SPREAD * l)
        .all(|p| off(*p) <= ON * len(*p));
    // The furthest point of the next ring: when it leaves that circle (or line), the face bends
    // unevenly, and the curve through all four points says more (CamCraftLabs#1078).
    let next = in_plane(&ring(&near_ring))
        .into_iter()
        .max_by(|a, b| len(*a).total_cmp(&len(*b)))
        .filter(|p| on_curve && len(*p) > NEXT * l && off(*p) > ON * len(*p));
    let (along, radius) = match (next, half) {
        (Some(p), Some(&h)) => cubic([h, far, p], rim.t).unwrap_or((along, radius)),
        _ => (along, radius),
    };
    let normal = unit(cross(along, rim.t));
    // The mesh says which side is outward.
    let side = dot(normal, n);
    (len(normal) > 0.5).then(|| Profile {
        normal: if side < 0.0 {
            scale(normal, -1.0)
        } else {
            normal
        },
        radius,
    })
}

/// The distance of `p` from the line through the origin along `d`.
fn from_line(p: V, d: V) -> f64 {
    let u = unit(d);
    len(sub(p, scale(u, dot(p, u))))
}

/// The direction at the origin, and the radius there, of the curve through the origin and the
/// three points `ps` of the plane square to `t`: fitted along the chord to the last point, then
/// again along the direction that each fit gives, so that the curve leaves the origin flat in
/// the last frame ([`cubic_along`]).
fn cubic(ps: [V; 3], t: V) -> Option<(V, Option<f64>)> {
    let mut fit = cubic_along(ps, t, ps[2])?;
    for _ in 0..FITS {
        fit = cubic_along(ps, t, fit.0)?;
    }
    Some(fit)
}

/// The curve h(s) = a s + b s^2 + c s^3 through the origin and the three points `ps` of the
/// plane square to `t`, s along `d` and h square to it in the plane: its direction and radius at
/// the origin. Exact for a cubic in that frame, and close for any smooth bend that the four
/// points follow. None when two points share an s.
fn cubic_along(ps: [V; 3], t: V, d: V) -> Option<(V, Option<f64>)> {
    // In units of the chord, so that the sums below are of one size.
    let l = len(ps[2]);
    let e1 = unit(d);
    let e2 = unit(cross(t, e1));
    let row = |p: &V| {
        let s = dot(*p, e1) / l;
        [s, s * s, s * s * s, dot(*p, e2) / l]
    };
    let m = [row(&ps[0]), row(&ps[1]), row(&ps[2])];
    let det = |c: [usize; 3]| {
        let at = |r: usize, k: usize| m[r][c[k]];
        at(0, 0) * (at(1, 1) * at(2, 2) - at(1, 2) * at(2, 1))
            - at(0, 1) * (at(1, 0) * at(2, 2) - at(1, 2) * at(2, 0))
            + at(0, 2) * (at(1, 0) * at(2, 1) - at(1, 1) * at(2, 0))
    };
    let d = det([0, 1, 2]);
    if d.abs() <= COLLINEAR {
        return None;
    }
    // Cramer's rule: the slope a, and b in units of the chord.
    let (a, b) = (det([3, 1, 2]) / d, det([0, 3, 2]) / d / l);
    let bend = 2.0 * b.abs() / (1.0 + a * a).powf(1.5);
    let radius = (bend * l > COLLINEAR).then(|| 1.0 / bend);
    Some((add(e1, scale(e2, a)), radius))
}

/// The exact outward normal of `f` at its point `p`, for a cylinder (along the radius: its
/// nearest triangle leans by up to half a mesh step, which made the tangent rounding of an
/// inside corner look sharp, CamCraftLabs#428) and for a sphere, the patch where three
/// roundings meet (CamCraftLabs#565), with its centre from the mesh points.
fn exact_normal(f: &Face, p: V) -> Option<V> {
    if !matches!(f.kind.as_str(), "plane" | "cylinder" | "cone" | "torus")
        && let Some(c) = sphere_centre(f)
        && let Some((_, mesh)) = near(f, p)
    {
        let out = unit(sub(p, c));
        // The mesh says which side is outward.
        return Some(if dot(out, mesh) < 0.0 {
            scale(out, -1.0)
        } else {
            out
        });
    }
    if let ("cylinder", Some(a), Some(o), Some(concave)) =
        (f.kind.as_str(), f.axis, f.origin, f.concave)
    {
        let (a, d) = (unit(a), sub(p, o));
        let out = unit(sub(d, scale(a, dot(d, a))));
        if len(out) > 0.5 {
            return Some(if concave { scale(out, -1.0) } else { out });
        }
    }
    None
}

/// The radius of `f` across its edge at `mid`, from the mesh, when the part file gives none: a
/// torus or a freeform rounding (CamCraftLabs#1064). None on a plane, a cylinder, a sphere, or a
/// face that runs straight across the edge.
pub(crate) fn radius_across(f: &Face, mid: V) -> Option<f64> {
    if f.kind == "plane" || exact_normal(f, mid).is_some() {
        return None;
    }
    let (i, _, n) = near_tri(f, mid)?;
    profile(f, i, n, mid)?.radius
}

/// The normal of `f` at `mid`, a point of its edge, by its nearest triangle and by its true
/// surface ([`exact_normal`], a plane's own, or [`Profile`]); the same one when the mesh shows
/// no more.
fn normals_at(f: &Face, mid: V) -> Option<(V, V)> {
    if let Some(n) = exact_normal(f, mid) {
        return Some((n, n));
    }
    let (i, _, n) = near_tri(f, mid)?;
    if f.kind == "plane" {
        return Some((n, n));
    }
    Some((n, profile(f, i, n, mid).map_or(n, |p| p.normal)))
}

/// True when the two faces meet at an angle at `mid` (not tangent): both the triangles next to
/// the edge and the true surfaces at the edge differ by more than [`SHARP`] ([`normals_at`]).
/// The triangles alone made a tangent rounding sharp (CamCraftLabs#1064); nothing is allowed for
/// their lean, so a crease next to a rounding stays, to either side.
pub fn is_sharp(a: &Face, b: &Face, mid: V) -> bool {
    let differ = |a: V, b: V| dot(a, b) < 0.0 || len(cross(a, b)) > SHARP;
    match (normals_at(a, mid), normals_at(b, mid)) {
        (Some((na, ta)), Some((nb, tb))) => len(cross(na, nb)) > SHARP && differ(ta, tb),
        _ => false,
    }
}
