//! Rays along one direction, answered from a grid of the triangles seen along that direction:
//! the same answer as `Mesh::blocked`, testing only the triangles whose shadow covers the ray.
//! Needed for parts with many round faces (CamCraftLabs#264: a plate after "Apply fix" has 72
//! fillets and its access check went from seconds to minutes). Provenance: a uniform grid over
//! the projected triangles, a textbook ray-casting speed-up; our own code.

use crate::geom::{Mesh, Tri, V, cross, dot, ray_tri, unit};

/// Cells on the longer side at most; the grid stays small for any part.
const MAX_CELLS: usize = 512;

pub struct RayGrid<'a> {
    mesh: &'a Mesh,
    d: V,
    u: V,
    v: V,
    lo: (f64, f64),
    cell: f64,
    n: (usize, usize),
    cells: Vec<Vec<u32>>,
}

impl<'a> RayGrid<'a> {
    /// The grid of `mesh` for rays along unit `d`.
    pub fn new(mesh: &'a Mesh, d: V) -> Self {
        let d = unit(d);
        let reference = if d[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(d, reference));
        let v = cross(d, u);
        let at = |p: V| (dot(p, u), dot(p, v));
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for t in &mesh.tris {
            for p in [t.a, t.b, t.c] {
                let q = at(p);
                lo = (lo.0.min(q.0), lo.1.min(q.1));
                hi = (hi.0.max(q.0), hi.1.max(q.1));
            }
        }
        if mesh.tris.is_empty() {
            return RayGrid {
                mesh,
                d,
                u,
                v,
                lo: (0.0, 0.0),
                cell: 1.0,
                n: (0, 0),
                cells: Vec::new(),
            };
        }
        let extent = (hi.0 - lo.0).max(hi.1 - lo.1).max(1e-9);
        // The ray test lets a ray pass about 1e-9 of an edge outside a triangle; a pad far above
        // that keeps every triangle that can answer in the cells of its shadow.
        let pad = 1e-6 * (1.0 + extent);
        lo = (lo.0 - pad, lo.1 - pad);
        hi = (hi.0 + pad, hi.1 + pad);
        let side = ((mesh.tris.len() as f64).sqrt() * 2.0).ceil() as usize;
        let cell = (hi.0 - lo.0).max(hi.1 - lo.1) / side.clamp(1, MAX_CELLS) as f64;
        let n = (
            (((hi.0 - lo.0) / cell).ceil() as usize).max(1),
            (((hi.1 - lo.1) / cell).ceil() as usize).max(1),
        );
        let mut cells = vec![Vec::new(); n.0 * n.1];
        let index =
            |x: f64, lo: f64, n: usize| (((x - lo) / cell).floor().max(0.0) as usize).min(n - 1);
        for (i, t) in mesh.tris.iter().enumerate() {
            let q = [at(t.a), at(t.b), at(t.c)];
            let (a0, a1) = (
                q.iter().map(|x| x.0).fold(f64::MAX, f64::min),
                q.iter().map(|x| x.0).fold(f64::MIN, f64::max),
            );
            let (b0, b1) = (
                q.iter().map(|x| x.1).fold(f64::MAX, f64::min),
                q.iter().map(|x| x.1).fold(f64::MIN, f64::max),
            );
            for gx in index(a0 - pad, lo.0, n.0)..=index(a1 + pad, lo.0, n.0) {
                for gy in index(b0 - pad, lo.1, n.1)..=index(b1 + pad, lo.1, n.1) {
                    cells[gx * n.1 + gy].push(i as u32);
                }
            }
        }
        RayGrid {
            mesh,
            d,
            u,
            v,
            lo,
            cell,
            n,
            cells,
        }
    }

    /// The triangles, by their number in the mesh, whose cells lie within `r` of the line through
    /// `o` along the grid's direction: all that are seen there, and some beside it.
    pub fn near(&self, o: V, r: f64) -> Vec<usize> {
        let (x, y) = (dot(o, self.u) - self.lo.0, dot(o, self.v) - self.lo.1);
        // From the first cell to the one after the last; none when the line is far outside.
        let span = |x: f64, n: usize| {
            let at = |x: f64| (x / self.cell).floor().clamp(0.0, n as f64) as usize;
            at(x - r)..(at(x + r) + 1).min(n)
        };
        let mut out: Vec<usize> = span(x, self.n.0)
            .flat_map(|gx| span(y, self.n.1).map(move |gy| (gx, gy)))
            .filter_map(|(gx, gy)| self.cells.get(gx * self.n.1 + gy))
            .flat_map(|list| list.iter().map(|i| *i as usize))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// True when anything lies in front of `o` along the grid's direction.
    pub fn blocked(&self, o: V) -> bool {
        self.shadowing(o).any(|t| ray_tri(o, self.d, t).is_some())
    }

    /// The triangles in front of `o` along the grid's direction with their distances, in the order
    /// in which a ray meets them; of equal ones, those that it goes into first.
    pub fn hits(&self, o: V) -> Vec<(f64, &'a Tri)> {
        let met = |t: &'a Tri| ray_tri(o, self.d, t).map(|far| (far, t));
        let mut hits: Vec<_> = self.shadowing(o).filter_map(met).collect();
        let out = |t: &Tri| dot(t.n, self.d) >= 0.0;
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(out(a.1).cmp(&out(b.1))));
        hits
    }

    /// The triangles whose shadow may cover `o`: none outside the shadow of every triangle.
    fn shadowing(&self, o: V) -> impl Iterator<Item = &'a Tri> {
        let (x, y) = (dot(o, self.u), dot(o, self.v));
        let (gx, gy) = ((x - self.lo.0) / self.cell, (y - self.lo.1) / self.cell);
        let inside = gx >= 0.0 && gy >= 0.0 && gx < self.n.0 as f64 && gy < self.n.1 as f64;
        let index = inside.then(|| gx as usize * self.n.1 + gy as usize);
        let list = index.and_then(|i| self.cells.get(i));
        let mesh = self.mesh;
        let list = list.into_iter().flatten();
        list.filter_map(move |&i| mesh.tris.get(i as usize))
    }
}
