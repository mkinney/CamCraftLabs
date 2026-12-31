//! Rays along one direction, answered from a grid of the triangles seen along that direction:
//! the same answer as `Mesh::blocked`, testing only the triangles whose shadow covers the ray.
//! Needed for parts with many round faces (CamCraftLabs#264: a plate after "Apply fix" has 72
//! fillets and its access check went from seconds to minutes). Provenance: a uniform grid over
//! the projected triangles, a textbook ray-casting speed-up; our own code.

use crate::geom::{Mesh, Tri, V, add, cross, dot, ray_tri, scale, unit};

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

    /// True when anything lies in front of `o` along the grid's direction.
    pub fn blocked(&self, o: V) -> bool {
        self.stopped(o, |_, _| true)
    }

    /// True when a triangle in front of `o` along the grid's direction stops the ray: `stops` tells
    /// it for the triangle and the point where the ray meets it.
    pub fn stopped(&self, o: V, stops: impl Fn(&Tri, V) -> bool) -> bool {
        let (x, y) = (dot(o, self.u), dot(o, self.v));
        let (gx, gy) = ((x - self.lo.0) / self.cell, (y - self.lo.1) / self.cell);
        if !(gx >= 0.0 && gy >= 0.0) || gx >= self.n.0 as f64 || gy >= self.n.1 as f64 {
            return false; // outside the shadow of every triangle
        }
        let Some(list) = self.cells.get(gx as usize * self.n.1 + gy as usize) else {
            return false;
        };
        list.iter().any(|&i| {
            self.mesh.tris.get(i as usize).is_some_and(|t| {
                let met = ray_tri(o, self.d, t);
                met.is_some_and(|far| stops(t, add(o, scale(self.d, far))))
            })
        })
    }
}
