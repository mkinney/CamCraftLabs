//! The voxels of the fill estimate (CamCraftLabs#571): the cells of a grid round the part whose
//! centre is inside it (one ray up each column), and each one's distance to the outside, from
//! which the local thickness is read. Provenance: our own geometry.

use machinability::geom::{Mesh, V, len, sub};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// At most about this many voxels in the box round the part; a large part gets larger voxels.
pub const MAX_VOXELS: f64 = 80_000.0;

/// The voxels inside the part.
pub struct Grid {
    pub lo: V,
    pub h: f64,
    pub n: [usize; 3],
    pub inside: Vec<bool>,
    /// Distance in voxel sizes to the nearest voxel outside the part (1 at a flat surface);
    /// infinite outside the part and where no outside voxel is found.
    pub depth: Vec<f64>,
}

/// The 26 neighbour offsets with their lengths in voxel sizes.
pub(crate) fn offsets() -> Vec<([i64; 3], f64)> {
    let mut out = Vec::with_capacity(26);
    for x in -1..=1i64 {
        for y in -1..=1i64 {
            for z in -1..=1i64 {
                let k = x.abs() + y.abs() + z.abs();
                if k > 0 {
                    out.push(([x, y, z], (k as f64).sqrt()));
                }
            }
        }
    }
    out
}

impl Grid {
    /// The voxel size for a part: `h`, or larger so that the box holds about MAX_VOXELS.
    pub fn size_for(mesh: &Mesh, h: f64) -> f64 {
        let d = sub(mesh.hi, mesh.lo);
        let vol = d.iter().map(|x| x.max(1e-3)).product::<f64>();
        h.max((vol / MAX_VOXELS).cbrt())
    }

    /// Marks the voxels whose centre is inside the mesh: one ray up each column, the inside
    /// between an odd and the next even crossing.
    pub fn build(mesh: &Mesh, h: f64) -> Grid {
        let d = sub(mesh.hi, mesh.lo);
        let n = [0, 1, 2].map(|k| ((d[k] / h).ceil() as usize).max(1));
        let mut inside = vec![false; n[0] * n[1] * n[2]];
        // A small offset off the grid, so that a column does not run along an edge of the mesh.
        let jitter = [0.000_731 * h, 0.000_457 * h];
        for i in 0..n[0] {
            for j in 0..n[1] {
                let x = mesh.lo[0] + (i as f64 + 0.5) * h + jitter[0];
                let y = mesh.lo[1] + (j as f64 + 0.5) * h + jitter[1];
                let mut o = [x, y, mesh.lo[2] - h];
                let mut cross = Vec::new();
                while cross.len() < 10_000 {
                    let Some((t, _)) = mesh.hit(o, [0.0, 0.0, 1.0]) else {
                        break;
                    };
                    let z = o[2] + t;
                    cross.push(z);
                    o[2] = z + 1e-6;
                }
                if cross.len() % 2 == 1 {
                    cross.pop();
                }
                for pair in cross.chunks(2) {
                    let (z0, z1) = (pair[0], pair[1]);
                    for k in 0..n[2] {
                        let z = mesh.lo[2] + (k as f64 + 0.5) * h;
                        if z > z0 && z < z1 {
                            inside[(i * n[1] + j) * n[2] + k] = true;
                        }
                    }
                }
            }
        }
        let mut g = Grid {
            lo: mesh.lo,
            h,
            n,
            depth: vec![f64::INFINITY; inside.len()],
            inside,
        };
        g.measure_depth();
        g
    }

    pub fn len(&self) -> usize {
        self.inside.len()
    }

    pub fn is_empty(&self) -> bool {
        !self.inside.iter().any(|x| *x)
    }

    pub fn coords(&self, id: usize) -> [usize; 3] {
        let k = id % self.n[2];
        let j = (id / self.n[2]) % self.n[1];
        [id / (self.n[2] * self.n[1]), j, k]
    }

    pub fn centre(&self, id: usize) -> V {
        let c = self.coords(id);
        [0, 1, 2].map(|k| self.lo[k] + (c[k] as f64 + 0.5) * self.h)
    }

    /// The voxel at `c` moved by `o`, when it is on the grid.
    fn step(&self, c: [usize; 3], o: [i64; 3]) -> Option<usize> {
        let mut m = [0usize; 3];
        for k in 0..3 {
            let v = c[k] as i64 + o[k];
            if v < 0 || v >= self.n[k] as i64 {
                return None;
            }
            m[k] = v as usize;
        }
        Some((m[0] * self.n[1] + m[1]) * self.n[2] + m[2])
    }

    /// The inside voxels next to `id` (26 neighbours) with the length of the step in mm.
    pub fn neighbours(&self, id: usize, offs: &[([i64; 3], f64)]) -> Vec<(usize, f64)> {
        let c = self.coords(id);
        offs.iter()
            .filter_map(|(o, l)| {
                let j = self.step(c, *o)?;
                self.inside[j].then_some((j, l * self.h))
            })
            .collect()
    }

    /// Distance in voxel sizes from each inside voxel to the nearest outside voxel, along
    /// steps to the 26 neighbours (a chamfer distance, close to the straight distance, so an
    /// inside corner does not read as twice as thick as its walls).
    fn measure_depth(&mut self) {
        let offs = offsets();
        let mut heap = BinaryHeap::new();
        for id in 0..self.len() {
            if !self.inside[id] {
                continue;
            }
            let c = self.coords(id);
            let edge = offs
                .iter()
                .filter(|(o, _)| self.step(c, *o).is_none_or(|j| !self.inside[j]))
                .map(|(_, l)| *l)
                .fold(f64::INFINITY, f64::min);
            self.depth[id] = edge;
            if edge.is_finite() {
                heap.push(Item(edge, id));
            }
        }
        while let Some(Item(d, id)) = heap.pop() {
            if d > self.depth[id] {
                continue;
            }
            for (j, l) in self.neighbours(id, &offs) {
                let dj = d + l / self.h;
                if dj < self.depth[j] {
                    self.depth[j] = dj;
                    heap.push(Item(dj, j));
                }
            }
        }
    }

    /// The local thickness at a voxel in mm: twice its distance to the outside.
    pub fn thickness(&self, id: usize) -> f64 {
        if self.inside[id] && self.depth[id].is_finite() {
            2.0 * self.depth[id] * self.h
        } else {
            0.0
        }
    }

    /// The inside voxel that holds `p`, if any.
    pub fn at(&self, p: V) -> Option<usize> {
        let mut c = [0usize; 3];
        for k in 0..3 {
            let x = (p[k] - self.lo[k]) / self.h;
            if !x.is_finite() || x < 0.0 || x >= self.n[k] as f64 {
                return None;
            }
            c[k] = x as usize;
        }
        let id = (c[0] * self.n[1] + c[1]) * self.n[2] + c[2];
        self.inside.get(id).copied().unwrap_or(false).then_some(id)
    }

    /// The inside voxel nearest to `p`, and its distance.
    pub fn nearest(&self, p: V) -> Option<(usize, f64)> {
        (0..self.len())
            .filter(|&i| self.inside[i])
            .map(|i| (i, len(sub(self.centre(i), p))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

#[derive(PartialEq)]
pub(crate) struct Item(pub f64, pub usize);
impl Eq for Item {}
impl PartialOrd for Item {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Item {
    fn cmp(&self, o: &Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
    }
}
