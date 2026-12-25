//! The face at the opening of the mold for the demolding stretch (stretch.rs, CamCraftLabs#970).
//! The part stands on it, so no silicone lies there. When it is not quite square to the way out,
//! the last cuts go through the face itself and meet only a sliver of it, which would count as a
//! very tight loop. So that face is made level first. Provenance: our own geometry.

use crate::stretch::{LEAST_DEPTH_MM, OFF_SQUARE};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use std::collections::HashSet;

/// Corners of two faces closer together than this are one corner, mm.
const SAME_MM: f64 = 1e-3;
/// A face whose corners all lie this near to one plane is flat, mm.
const FLAT_MM: f64 = 1e-2;

/// A face at the opening leans by no more than this anywhere (the sine of 5 degrees): a side with
/// draft does, the round of an edge does not, and its undercut counts.
const MOST_LEAN: f64 = 0.087;

/// The sum of the normals of the face's triangles, each as long as twice its area, and whether
/// each of them looks along `out`, to within `MOST_LEAN`.
fn normal(f: &Face, out: V) -> (V, bool) {
    let (mut sum, mut all) = ([0.0; 3], true);
    for t in &f.triangles {
        if let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) {
            let n = cross(sub(*b, *a), sub(*c, *a));
            // A triangle with no area has no side.
            let looks_out = dot(n, out) > 0.0 && len(cross(unit(n), out)) <= MOST_LEAN;
            all &= len(n) < 1e-9 || looks_out;
            sum = add(sum, n);
        }
    }
    (sum, all && len(sum) > 0.0)
}

/// A flat face at the opening that stands square to `out` (within `OFF_SQUARE`): the one with the
/// greatest area, when the part has one. The way out is then taken as square to that face: a lean
/// of up to about half a degree is how far a direction typed with two decimals can be off
/// (CamCraftLabs#1219; docs/tools/mold-stretch.md). `out` is a unit vector.
pub(crate) fn square_to(brep: &Brep, out: V) -> Option<V> {
    let height = |p: &V| dot(*p, out);
    let top = brep
        .faces
        .iter()
        .flat_map(|f| &f.vertices)
        .map(height)
        .fold(f64::MIN, f64::max);
    let mut best: Option<(f64, V)> = None;
    for f in &brep.faces {
        let (sum, all) = normal(f, out);
        if !all {
            continue;
        }
        let n = unit(sum);
        let Some(p) = f.vertices.iter().find(|p| top - height(p) < FLAT_MM) else {
            continue;
        };
        // The face lies at the opening, falls away by no more than the mesh is off, is flat, and
        // stands square to the way out.
        let near = |q: &V| top - height(q) < LEAST_DEPTH_MM + OFF_SQUARE * len(sub(*q, *p));
        let flat = len(cross(n, out)) <= OFF_SQUARE
            && f.vertices.iter().all(near)
            && f.vertices
                .iter()
                .all(|q| dot(sub(*q, *p), n).abs() < FLAT_MM);
        if !flat {
            continue;
        }
        let area: f64 = f
            .triangles
            .iter()
            .filter_map(|t| {
                let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i)) else {
                    return None;
                };
                Some(len(cross(sub(*b, *a), sub(*c, *a))) / 2.0)
            })
            .sum();
        if best.is_none_or(|(a, _)| area > a) {
            best = Some((area, n));
        }
    }
    best.map(|(_, n)| n)
}

/// The corners moved so far, found again by their place.
#[derive(Default)]
struct Corners(HashSet<[i64; 3]>);

impl Corners {
    fn cell(p: V) -> [i64; 3] {
        p.map(|x| (x / SAME_MM).round() as i64)
    }

    fn has(&self, p: V) -> bool {
        let c = Corners::cell(p);
        let near = |i: i64| [i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1];
        (0..27).map(near).any(|d| {
            let q = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
            self.0.contains(&q)
        })
    }
}

/// The part with its faces at the opening made level at its last height. A face lies at the opening
/// when it looks out of the mold, nearly along the way out, reaches the last height, and falls away
/// from there by no more than `LEAST_DEPTH_MM` and what `OFF_SQUARE` adds on the way. The other faces
/// on the plane of a flat one are at the opening too: two feet of one part stand on one plane.
/// With it, whether there is such a face: on a round end or an edge there is none.
pub(crate) fn level_opening(brep: &Brep, out: V) -> (Brep, bool) {
    let mut level = brep.clone();
    let height = |p: &V| dot(*p, out);
    let corners = || brep.faces.iter().flat_map(|f| &f.vertices);
    let top = corners().map(height).fold(f64::MIN, f64::max);
    let faces = brep.faces.iter().filter_map(|f| {
        let (n, all) = normal(f, out);
        all.then_some((f, unit(n)))
    });
    let faces: Vec<(&Face, V)> = faces.collect();
    let on_plane = |f: &Face, n: V, p: V| {
        let off = |q: &V| dot(sub(*q, p), n).abs();
        f.vertices.iter().all(|q| off(q) < FLAT_MM)
    };
    let mut at_opening = vec![false; faces.len()];
    for (f, n) in &faces {
        let Some(p) = f.vertices.iter().find(|p| top - height(p) < FLAT_MM) else {
            continue;
        };
        let near = |q: &V| top - height(q) < LEAST_DEPTH_MM + OFF_SQUARE * len(sub(*q, *p));
        let flat = len(cross(*n, out)) <= OFF_SQUARE && on_plane(f, *n, *p);
        for (at, (g, _)) in at_opening.iter_mut().zip(&faces) {
            *at |= flat && on_plane(g, *n, *p) || g.id == f.id && f.vertices.iter().all(near);
        }
    }
    let mut moved = Corners::default();
    for ((f, _), _) in faces.iter().zip(&at_opening).filter(|(_, at)| **at) {
        moved.0.extend(f.vertices.iter().map(|p| Corners::cell(*p)));
    }
    for p in level.faces.iter_mut().flat_map(|f| &mut f.vertices) {
        if moved.has(*p) {
            *p = add(*p, scale(out, top - height(p)));
        }
    }
    (level, at_opening.contains(&true))
}
