//! The shape of an edge (sharp or tangent, inside or outside) from the exact surface normals of
//! its two faces at its middle, which the STEP readers write (CamCraftLabs#1081). An edge without
//! them is judged from the mesh ([`is_sharp`], [`is_concave`]).
//! Provenance: our own geometry on the B-rep of machinability's reader.

use crate::sharp::{SHARP, is_sharp};
use crate::topo::is_concave;
use machinability::brep::{Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::BTreeMap;

/// Sides of the mesh as near to the edge's middle as the nearest one, within this, are all looked
/// at (mm): at a mesh corner two sides of the boundary meet.
const SAME: f64 = 1e-6;
/// The mesh side next to the middle runs along the edge when the cosine of the angle between them
/// is over this.
const ALONG: f64 = 0.7;

/// The unit outward normal of `f`, one of the two faces of `e`, at the middle of `e`, when the file
/// gives both normals of the edge and each is a direction (finite, and not near zero).
pub(crate) fn normal_on(e: &Edge, f: &Face) -> Option<V> {
    let [first, second] = e.normals?;
    let sound = |n: V| n.iter().all(|x| x.is_finite()) && len(n) > 0.5;
    if !sound(first) || !sound(second) {
        return None;
    }
    match e.faces.as_slice() {
        [x, y] if x != y && *x == f.id => Some(unit(first)),
        [x, y] if x != y && *y == f.id => Some(unit(second)),
        _ => None,
    }
}

/// [`normal_on`] of both faces.
fn exact(e: &Edge, a: &Face, b: &Face) -> Option<(V, V)> {
    normal_on(e, a).zip(normal_on(e, b))
}

/// True when the two faces of `e` meet at an angle: their exact normals differ by more than
/// [`SHARP`], or point away from each other (a feather edge, whose normals are opposite, is as
/// sharp as an edge can be). Without exact normals, by the mesh ([`is_sharp`]).
pub fn is_sharp_edge(e: &Edge, a: &Face, b: &Face) -> bool {
    match exact(e, a, b) {
        Some((na, nb)) => dot(na, nb) < 0.0 || len(cross(na, nb)) > SHARP,
        None => is_sharp(a, b, e.mid),
    }
}

/// True when `e` is an inside corner of the part. The two exact normals give the direction of the
/// edge (square to both) and how much each face rises over the other; the mesh only says to which
/// side of the edge each face lies, so its lean next to a bent or small face does not matter.
/// Where the normals give no direction (tangent faces, a feather edge) or there are none, by the
/// mesh ([`is_concave`]).
pub fn is_concave_edge(e: &Edge, a: &Face, b: &Face) -> bool {
    by_normals(e, a, b).unwrap_or_else(|| is_concave(a, b, e.mid))
}

/// [`is_concave_edge`] by the exact normals; None when they do not settle it.
fn by_normals(e: &Edge, a: &Face, b: &Face) -> Option<bool> {
    let (na, nb) = exact(e, a, b)?;
    let t = cross(na, nb);
    if len(t) <= SHARP {
        return None;
    }
    let t = unit(t);
    // With t along na x nb, the face b rises over a when it lies on the side of nb x t, and a
    // rises over b when it lies on the side of t x na. The face that reaches further from the
    // edge decides: a sliver has its far side as near to the middle as its own edge.
    let of_a = into(a, e.mid, t).map(|w| dot(w, cross(t, na)));
    let of_b = into(b, e.mid, t).map(|w| dot(w, cross(nb, t)));
    [of_a, of_b]
        .into_iter()
        .flatten()
        .max_by(|x, y| x.abs().total_cmp(&y.abs()))
        .filter(|x| x.abs() > SAME)
        .map(|x| x > 0.0)
}

/// The way from the edge into `f`, in mm: from the side of the mesh's boundary at `mid` that runs
/// along `t`, square to it, to the far corner of its triangle. None when no side there does.
fn into(f: &Face, mid: V, t: V) -> Option<V> {
    // The sides that only one triangle has, with the third corner of that triangle.
    let mut sides: BTreeMap<(usize, usize), (usize, usize)> = BTreeMap::new();
    for x in &f.triangles {
        for (i, j, k) in [(x[0], x[1], x[2]), (x[1], x[2], x[0]), (x[2], x[0], x[1])] {
            sides.entry((i.min(j), i.max(j))).or_insert((0, k)).0 += 1;
        }
    }
    let near: Vec<(f64, f64, V)> = sides
        .into_iter()
        .filter(|(_, (n, _))| *n == 1)
        .filter_map(|((i, j), (_, k))| {
            let (p, q) = (*f.vertices.get(i)?, *f.vertices.get(j)?);
            let (d, l) = (sub(q, p), len(sub(q, p)));
            if l <= SAME {
                return None;
            }
            let u = scale(d, 1.0 / l);
            let from = |x: V| dot(sub(x, p), u);
            let nearest = add(p, scale(u, from(mid).clamp(0.0, l)));
            let far = *f.vertices.get(k)?;
            let way = sub(far, add(p, scale(u, from(far))));
            Some((len(sub(mid, nearest)), dot(u, t).abs(), way))
        })
        .collect();
    let least = near.iter().map(|x| x.0).min_by(f64::total_cmp)?;
    near.into_iter()
        .filter(|x| x.0 <= least + SAME && x.1 > ALONG)
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .map(|x| x.2)
}
