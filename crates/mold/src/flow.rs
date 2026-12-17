//! The fill estimate of the gate and weld-line hints (CamCraftLabs#571): the inside of the part
//! as voxels, filled from the gates along shortest paths, the speed scaled by the local
//! thickness (a thick section fills first). Our approximation of the flow-pattern method of
//! Menges, Michaeli and Mohren (How to Make Injection Molds, 3rd ed., section 5.9): the fronts
//! drawn from the gate, which show where they meet and where the air is trapped. An estimate, not
//! a flow simulation. Two fronts meet where neighbouring voxels were reached from different gates,
//! or from directions far apart (round the two sides of a hole). Provenance: our own geometry.

pub use crate::voxels::Grid;
use crate::voxels::{Item, offsets};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use std::collections::BinaryHeap;

/// The flow direction at a voxel is measured over this many voxel sizes of its path back (our
/// own choice: long enough that the steps of the grid scatter the direction by less than
/// about 20 degrees).
pub const BACK: f64 = 8.0;
/// Two neighbours are a meeting of fronts when their flow directions differ by more than this
/// many degrees (our own choice, twice the scatter of the grid).
pub const SPLIT_DEG: f64 = 40.0;
/// The slowest and the fastest speed, as a share of the speed in the nominal wall.
const SPEED: (f64, f64) = (0.25, 4.0);
const NONE: usize = usize::MAX;

/// The fronts from the gates.
pub struct Fill {
    pub grid: Grid,
    /// Fill time at each voxel, in mm of flow at the speed of the nominal wall; infinite where
    /// no front reaches.
    pub time: Vec<f64>,
    /// Length of the path from the gate, in mm.
    pub length: Vec<f64>,
    pub parent: Vec<usize>,
    /// The gate (index into the gates) whose front reached the voxel first.
    pub gate: Vec<usize>,
}

/// Fills `grid` from the gate voxels `gates`; `nominal` is the wall at speed 1.
pub fn fill(grid: Grid, gates: &[usize], nominal: f64) -> Fill {
    let n = grid.len();
    let (mut time, mut length) = (vec![f64::INFINITY; n], vec![0.0; n]);
    let (mut parent, mut gate) = (vec![NONE; n], vec![NONE; n]);
    let speed = |i: usize| (grid.thickness(i) / nominal.max(1e-6)).clamp(SPEED.0, SPEED.1);
    let offs = offsets();
    let mut heap = BinaryHeap::new();
    for (g, &id) in gates.iter().enumerate() {
        if id < n && grid.inside[id] && time[id] > 0.0 {
            time[id] = 0.0;
            gate[id] = g;
            heap.push(Item(0.0, id));
        }
    }
    while let Some(Item(t, i)) = heap.pop() {
        if t > time[i] {
            continue;
        }
        for (j, l) in grid.neighbours(i, &offs) {
            let tj = t + 2.0 * l / (speed(i) + speed(j));
            if tj < time[j] {
                time[j] = tj;
                length[j] = length[i] + l;
                parent[j] = i;
                gate[j] = gate[i];
                heap.push(Item(tj, j));
            }
        }
    }
    Fill {
        grid,
        time,
        length,
        parent,
        gate,
    }
}

/// Two neighbouring voxels where fronts meet.
#[derive(Debug, Clone, Copy)]
pub struct Meet {
    pub a: usize,
    pub b: usize,
    /// The angle between the two fronts in degrees: 0 when they run into each other head on,
    /// 180 when they flow side by side.
    pub angle: f64,
    /// True when the two voxels were filled from different gates.
    pub gates: bool,
}

impl Fill {
    pub fn reached(&self, i: usize) -> bool {
        self.time[i].is_finite()
    }

    /// The flow direction at `i`: from the point of its path `BACK` voxel sizes back. None near
    /// the gate, where the path is too short to give a direction.
    pub fn direction(&self, i: usize) -> Option<V> {
        let back = BACK * self.grid.h;
        if !self.reached(i) || self.length[i] < 1.5 * back {
            return None;
        }
        let mut k = i;
        while self.parent[k] != NONE && self.length[i] - self.length[k] < back {
            k = self.parent[k];
        }
        let d = sub(self.grid.centre(i), self.grid.centre(k));
        (len(d) > 1e-9).then(|| unit(d))
    }

    /// Every pair of neighbours where two fronts meet.
    pub fn meetings(&self) -> Vec<Meet> {
        let dirs: Vec<Option<V>> = (0..self.grid.len()).map(|i| self.direction(i)).collect();
        let offs = offsets();
        let split = SPLIT_DEG.to_radians().cos();
        let mut out = Vec::new();
        for (a, da) in dirs.iter().enumerate() {
            let Some(da) = da else { continue };
            for (b, _) in self.grid.neighbours(a, &offs) {
                let Some(db) = dirs[b].filter(|_| b > a) else {
                    continue;
                };
                let c = dot(*da, db).clamp(-1.0, 1.0);
                let gates = self.gate[a] != self.gate[b];
                if gates || c < split {
                    out.push(Meet {
                        a,
                        b,
                        angle: 180.0 - c.acos().to_degrees(),
                        gates,
                    });
                }
            }
        }
        out
    }

    /// The reached voxel filled last.
    pub fn last(&self) -> Option<usize> {
        (0..self.grid.len())
            .filter(|&i| self.reached(i))
            .max_by(|a, b| self.time[*a].total_cmp(&self.time[*b]))
    }

    /// The share of the inside voxels that a front reaches.
    pub fn reach(&self) -> f64 {
        let inside = self.grid.inside.iter().filter(|x| **x).count();
        let reached = (0..self.grid.len()).filter(|&i| self.reached(i)).count();
        reached as f64 / inside.max(1) as f64
    }

    /// The longest path from a gate, in mm.
    pub fn longest(&self) -> f64 {
        (0..self.grid.len())
            .filter(|&i| self.reached(i))
            .map(|i| self.length[i])
            .fold(0.0, f64::max)
    }
}

/// Groups of meetings that touch (their voxels neighbours or the same): one weld line each.
pub fn lines(f: &Fill, meets: &[Meet]) -> Vec<Vec<Meet>> {
    let mut root: Vec<usize> = (0..meets.len()).collect();
    fn find(root: &mut [usize], mut x: usize) -> usize {
        while root[x] != x {
            root[x] = root[root[x]];
            x = root[x];
        }
        x
    }
    let mut by_voxel: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (k, m) in meets.iter().enumerate() {
        by_voxel.entry(m.a).or_default().push(k);
        by_voxel.entry(m.b).or_default().push(k);
    }
    let offs = offsets();
    for (&v, ks) in &by_voxel {
        let mut touching: Vec<usize> = ks.clone();
        for (w, _) in f.grid.neighbours(v, &offs) {
            if let Some(more) = by_voxel.get(&w) {
                touching.extend(more);
            }
        }
        for k in touching.iter().skip(1) {
            let (x, y) = (find(&mut root, touching[0]), find(&mut root, *k));
            root[x] = y;
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<Meet>> = Default::default();
    for (k, m) in meets.iter().enumerate() {
        let r = find(&mut root, k);
        groups.entry(r).or_default().push(*m);
    }
    groups.into_values().collect()
}

/// The middle of two voxels.
pub fn mid(f: &Fill, m: &Meet) -> V {
    scale(add(f.grid.centre(m.a), f.grid.centre(m.b)), 0.5)
}
