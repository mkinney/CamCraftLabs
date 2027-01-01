//! The silicone between the cavity and a face that the cavity runs out at (CamCraftLabs#961): an
//! opening, a parting face, a spout or a vent. It is measured straight in from the cavity wall.
//! Provenance: our own geometry. The ray against the triangles is `Mesh::hit` of `machinability`.

use crate::finished_gap::Gap;
use machinability::geom::{Mesh, Tri, V, add, dot, len, scale, sub};
use std::collections::BTreeSet;

/// A cavity triangle gets a point for each piece of about this size, mm.
const STEP_MM: f64 = 1.0;
/// The most pieces along one side of a triangle.
const MOST_STEPS: usize = 8;

/// The points on a triangle that the rays start from: the middles of its equal pieces.
fn points(t: &Tri) -> Vec<V> {
    let (u, v) = (sub(t.b, t.a), sub(t.c, t.a));
    let longest = len(u).max(len(v)).max(len(sub(t.c, t.b)));
    let n = ((longest / STEP_MM).ceil() as usize).clamp(1, MOST_STEPS);
    let at = |i: f64, j: f64| add(t.a, add(scale(u, i / n as f64), scale(v, j / n as f64)));
    let mut out = Vec::new();
    for i in 0..n {
        for j in 0..n - i {
            let (x, y) = (i as f64, j as f64);
            out.push(at(x + 1.0 / 3.0, y + 1.0 / 3.0));
            // The piece that stands on its corner, between this one and the next row.
            if i + j + 1 < n {
                out.push(at(x + 2.0 / 3.0, y + 2.0 / 3.0));
            }
        }
    }
    out
}

/// The least silicone between a `cavity` face and a face that the cavity runs out at. `meets` has
/// each such face with the cavity face that it meets.
///
/// A ray goes from each point of the cavity into the silicone, against the normal of its triangle
/// (the normals of the silicone look into the cavity there). It counts when the first thing that
/// it reaches is one of those faces. A wall that stands square on the opening sends its rays along
/// the opening and never reaches it. A wall that leans over the opening would reach it as near
/// to the rim as its mesh is fine, so a cavity face is not measured to the face that it meets.
pub(crate) fn to_opening(
    mesh: &Mesh,
    cavity: &BTreeSet<usize>,
    meets: &BTreeSet<(usize, usize)>,
) -> Option<Gap> {
    let mut best: Option<Gap> = None;
    for s in mesh.tris.iter().filter(|s| cavity.contains(&s.face)) {
        let way = scale(s.n, -1.0);
        for p in points(s) {
            let Some((mm, i)) = mesh.hit(p, way) else {
                continue;
            };
            let Some(t) = mesh.tris.get(i) else {
                continue;
            };
            let opening = meets.range((t.face, 0)..=(t.face, usize::MAX)).next();
            let lip = meets.contains(&(t.face, s.face));
            // Out of the silicone through that face, not into it from the air.
            let out = dot(way, t.n) > 0.0;
            if opening.is_some() && !lip && out && best.is_none_or(|b| mm < b.mm) {
                best = Some(Gap {
                    mm,
                    from: p,
                    from_face: s.face,
                    to: add(p, scale(way, mm)),
                    to_face: t.face,
                });
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_points_are_the_middles_of_equal_pieces() {
        let tri = |b: V, c: V| Tri {
            a: [0.0; 3],
            b,
            c,
            n: [0.0, 0.0, 1.0],
            face: 0,
            area: 0.0,
        };
        // A small triangle has its middle alone.
        let small = points(&tri([0.6, 0.0, 0.0], [0.0, 0.6, 0.0]));
        assert_eq!(small.len(), 1);
        assert!((small[0][0] - 0.2).abs() < 1e-12 && (small[0][1] - 0.2).abs() < 1e-12);
        // The longest side is 2.97 mm: 3 pieces along each side, 9 in all, and their middles add
        // up to 9 times the middle of the triangle, (0.7, 0.7).
        let nine = points(&tri([2.1, 0.0, 0.0], [0.0, 2.1, 0.0]));
        assert_eq!(nine.len(), 9);
        let sum = nine.iter().fold([0.0; 3], |s, p| add(s, *p));
        assert!((sum[0] - 6.3).abs() < 1e-12 && (sum[1] - 6.3).abs() < 1e-12);
        // A very large one has 8 pieces along each side: 64.
        assert_eq!(points(&tri([90.0, 0.0, 0.0], [0.0, 90.0, 0.0])).len(), 64);
    }
}
