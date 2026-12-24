//! A mesh that a vertical line crosses without gaps (CamCraftLabs#961): the vertices that faces
//! share are one, and a line that runs through an edge or a vertex crosses exactly one of the
//! triangles there. So the same shape gives the same columns, however its faces are divided.
//! Provenance: our own code. Breaking ties by an endless small shift of the point is the published
//! "simulation of simplicity" (Edelsbrunner and Muecke, 1990).

use machinability::brep::Brep;
use machinability::geom::{Tri, V};
use std::collections::HashMap;

/// Vertices are one across faces when they are this near, mm.
pub(crate) const WELD_MM: f64 = 1e-4;
/// The lattice of all points seen from above, 2^-30 mm: on it a side of an edge is an exact sum.
const UNIT_MM: f64 = 1.0 / (1u64 << 30) as f64;

/// The nearest place on the lattice.
pub(crate) fn snap(x: f64) -> f64 {
    (x / UNIT_MM).round() * UNIT_MM
}

/// Gives the vertices that faces share one place seen from above, on the lattice. The heights stay.
pub(crate) fn join(b: &mut Brep) {
    let cell = |p: V| p.map(|c| (c / WELD_MM).floor() as i64);
    // The first vertex of each group stands for it.
    let mut firsts: HashMap<[i64; 3], Vec<(V, [f64; 2])>> = HashMap::new();
    let mut known: HashMap<[u64; 3], [f64; 2]> = HashMap::new();
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        let bits = p.map(f64::to_bits);
        let at = known.get(&bits).copied().unwrap_or_else(|| {
            let c = cell(*p);
            let near = (0..27).find_map(|k| {
                let next = [c[0] + k / 9 - 1, c[1] + k / 3 % 3 - 1, c[2] + k % 3 - 1];
                let same = |q: &V| (0..3).all(|k| (q[k] - p[k]).abs() <= WELD_MM);
                firsts.get(&next)?.iter().find(|q| same(&q.0))
            });
            let at = near.map_or([snap(p[0]), snap(p[1])], |q| q.1);
            if near.is_none() {
                firsts.entry(c).or_default().push((*p, at));
            }
            known.insert(bits, at);
            at
        });
        (p[0], p[1]) = (at[0], at[1]);
    }
}

/// Twice the area of `a`, `b`, `p` seen from above, in square lattice units: exact for points on
/// the lattice.
fn twice(a: V, b: V, p: [f64; 2]) -> i128 {
    let to = |x: f64| (x / UNIT_MM) as i128;
    let (ax, ay) = (to(a[0]), to(a[1]));
    (to(b[0]) - ax) * (to(p[1]) - ay) - (to(b[1]) - ay) * (to(p[0]) - ax)
}

/// True when `p` is left of the way from `a` to `b`. A point on the way counts as moved by an
/// endless small step along X, and by a far smaller one along Y: always the same side, whichever
/// triangle asks.
pub(crate) fn left(a: V, b: V, p: [f64; 2]) -> bool {
    match twice(a, b, p) {
        0 if a[1] != b[1] => b[1] < a[1],
        0 => b[0] > a[0],
        w => w > 0,
    }
}

/// Where the vertical line through `p` crosses the triangle: the height, and whether the line
/// leaves the part there.
pub(crate) fn crossing(t: &Tri, p: [f64; 2]) -> Option<(f64, bool)> {
    let v = [t.a, t.b, t.c];
    let whole = twice(v[0], v[1], [v[2][0], v[2][1]]);
    let sides = [(1, 2), (2, 0), (0, 1)];
    if whole == 0
        || sides
            .iter()
            .any(|(a, b)| left(v[*a], v[*b], p) != (whole > 0))
    {
        return None;
    }
    let share = |(a, b): (usize, usize)| twice(v[a], v[b], p) as f64 / whole as f64;
    let z = (0..3).map(|k| share(sides[k]) * v[k][2]).sum();
    Some((z, whole > 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri(q: [V; 3]) -> Tri {
        Tri {
            a: q[0],
            b: q[1],
            c: q[2],
            n: [0.0, 0.0, 1.0],
            face: 0,
            area: 1.0,
        }
    }

    #[test]
    fn a_line_through_an_edge_or_a_vertex_crosses_one_triangle() {
        // A fan round the origin, with points on the axes, the diagonals and between them.
        let ring = [
            [2.0, 0.0],
            [2.0, 2.0],
            [0.0, 2.0],
            [-1.0, 3.0],
            [-2.0, 0.0],
            [-2.0, -2.0],
            [0.0, -2.0],
            [3.0, -1.0],
        ];
        let at = |p: [f64; 2]| [p[0], p[1], 5.0];
        let fan: Vec<Tri> = (0..8)
            .map(|i| tri([at([0.0, 0.0]), at(ring[i]), at(ring[(i + 1) % 8])]))
            .collect();
        let back: Vec<Tri> = fan.iter().map(|t| tri([t.a, t.c, t.b])).collect();
        let on_edges = ring.map(|p| p.map(|x| x / 2.0));
        for p in on_edges.into_iter().chain([[0.0, 0.0], [0.3, 0.4]]) {
            for (tris, up) in [(&fan, true), (&back, false)] {
                let hits: Vec<_> = tris.iter().filter_map(|t| crossing(t, p)).collect();
                assert_eq!(hits.len(), 1, "{p:?}: {hits:?}");
                assert!((hits[0].0 - 5.0).abs() < 1e-12 && hits[0].1 == up);
            }
        }
    }
}
