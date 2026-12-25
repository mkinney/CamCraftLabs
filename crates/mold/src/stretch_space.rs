//! Where silicone can run to round a part that stands on its board, for the demolding stretch
//! (stretch.rs, CamCraftLabs#1219). The empty space on one side of an unbroken surface hangs
//! together, however narrow or winding it is. So the surface is parted along the board, and a
//! piece of it that is joined to the outside, by the surface itself or by a free line of sight,
//! gets silicone. A recess that the board closes and a sealed hollow are joined to nothing.
//! Provenance: our own geometry; the joined sets are the textbook union-find.

use crate::stretch_section::Sets;
use machinability::geom::{Mesh, V, add, dot, scale, sub, unit};
use std::collections::HashMap;

/// Corners closer together than this are one corner, mm.
const SAME_MM: f64 = 1e-3;
/// A corner no further than this from the last height lies on the board, mm.
const ON_BOARD_MM: f64 = 1e-2;
/// A line of sight starts this far off its face, mm.
const OFF_MM: f64 = 1e-3;

/// For each triangle of the mesh, whether silicone reaches the space in front of it.
pub(crate) struct Space(Vec<bool>);

impl Space {
    /// `opening` is the height of the board along `out`; `u` and `v` are level.
    pub fn new(mesh: &Mesh, opening: f64, (u, v, out): (V, V, V)) -> Space {
        let count = mesh.tris.len();
        // The triangles, and after them the outside.
        let outside = count;
        let mut sets = Sets::new(count + 1);
        join_corners(mesh, opening, out, &mut sets);
        let ways = [scale(out, -1.0), u, scale(u, -1.0), v, scale(v, -1.0)];
        for (i, t) in mesh.tris.iter().enumerate() {
            let middle = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
            let start = add(middle, scale(t.n, OFF_MM));
            // The face's own way, level where it looks at the board: a line never goes through it.
            let own = sub(t.n, scale(out, dot(t.n, out).max(0.0)));
            for way in ways.into_iter().chain([unit(own)]) {
                if dot(way, t.n) < 0.1 {
                    continue;
                }
                match mesh.hit(start, way) {
                    None => sets.join(i, outside),
                    // A face met from behind: the line began in the material of a second body.
                    Some((_, j)) if dot(mesh.tris[j].n, way) < 0.0 => sets.join(i, j),
                    Some(_) => {}
                }
            }
        }
        let open = sets.root(outside);
        Space((0..count).map(|i| sets.root(i) == open).collect())
    }

    /// True when silicone reaches the point `p` of the surface, whose normal is `n`.
    pub fn reaches(&self, mesh: &Mesh, p: V, n: V) -> bool {
        // The triangle that the point lies on is the first one behind it.
        let own = mesh.hit(add(p, scale(n, OFF_MM)), scale(n, -1.0));
        // A point that is not found again keeps its finding.
        own.is_none_or(|(_, i)| self.0.get(i).copied().unwrap_or(true))
    }
}

/// Joins the triangles that share a corner which does not lie on the board.
fn join_corners(mesh: &Mesh, opening: f64, out: V, sets: &mut Sets) {
    let mut seen: HashMap<[i64; 3], Vec<(V, usize)>> = HashMap::new();
    for (i, t) in mesh.tris.iter().enumerate() {
        for p in [t.a, t.b, t.c] {
            if opening - dot(p, out) < ON_BOARD_MM {
                continue;
            }
            let cell = p.map(|x| (x / SAME_MM).floor() as i64);
            let mut known = false;
            for k in 0..27 {
                let near = [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1];
                let at = [0, 1, 2].map(|a| cell[a] + near[a]);
                for (q, j) in seen.get(&at).into_iter().flatten() {
                    let d = sub(p, *q);
                    if dot(d, d) <= SAME_MM * SAME_MM {
                        sets.join(i, *j);
                        known |= p == *q;
                    }
                }
            }
            if !known {
                seen.entry(cell).or_default().push((p, i));
            }
        }
    }
}
