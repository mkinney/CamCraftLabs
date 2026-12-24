//! Rays in any direction against a mesh, answered from a tree of boxes around its triangles: the
//! same answers as testing every triangle (`Mesh::hit` gives the nearest hit and, of equal
//! hits, the triangle listed first), testing only the triangles whose box the ray passes. The
//! same tree finds the triangle nearest to a point (`Mesh::nearest`, CamCraftLabs#1063).
//! Needed for parts of hundreds of faces (CamCraftLabs#315: a 500-face part ran out of the
//! plugin's fuel, its wall checks casting each ray at every triangle). Provenance: a bounding
//! volume hierarchy split at the median, a textbook ray-casting speed-up; our own code.

use crate::geom::{Tri, V, ray_tri};

/// Triangles in a leaf at most.
const LEAF: usize = 4;

#[derive(Debug, Clone)]
struct Node {
    lo: V,
    hi: V,
    /// A leaf (`count > 0`) holds `order[start..start + count]`; any other node has the two
    /// children `left` and `right`.
    start: usize,
    count: usize,
    left: usize,
    right: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Bvh {
    nodes: Vec<Node>,
    order: Vec<usize>,
}

fn tri_box(t: &Tri, pad: f64) -> (V, V) {
    let mut lo = t.a;
    let mut hi = t.a;
    for p in [t.b, t.c] {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    for k in 0..3 {
        lo[k] -= pad;
        hi[k] += pad;
    }
    (lo, hi)
}

impl Bvh {
    pub fn new(tris: &[Tri]) -> Bvh {
        if tris.is_empty() {
            return Bvh::default();
        }
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for t in tris {
            for p in [t.a, t.b, t.c] {
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
        let extent = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        // The ray test lets a ray pass about 1e-9 of an edge outside a triangle; a pad far above
        // that keeps every triangle that can answer inside the boxes the ray passes.
        let pad = 1e-6 * (1.0 + extent);
        let boxes: Vec<(V, V)> = tris.iter().map(|t| tri_box(t, pad)).collect();
        let mut b = Bvh {
            nodes: Vec::with_capacity(2 * tris.len() / LEAF + 1),
            order: (0..tris.len()).collect(),
        };
        b.build(&boxes, 0, tris.len());
        b
    }

    fn build(&mut self, boxes: &[(V, V)], start: usize, end: usize) -> usize {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for &i in &self.order[start..end] {
            for k in 0..3 {
                lo[k] = lo[k].min(boxes[i].0[k]);
                hi[k] = hi[k].max(boxes[i].1[k]);
            }
        }
        let id = self.nodes.len();
        self.nodes.push(Node {
            lo,
            hi,
            start,
            count: end - start,
            left: 0,
            right: 0,
        });
        if end - start <= LEAF {
            return id;
        }
        let axis = (0..3)
            .max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
            .unwrap_or(0);
        let mid = start + (end - start) / 2;
        let centre = |i: usize| boxes[i].0[axis] + boxes[i].1[axis];
        self.order[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
            centre(a).total_cmp(&centre(b)).then(a.cmp(&b))
        });
        let left = self.build(boxes, start, mid);
        let right = self.build(boxes, mid, end);
        let n = &mut self.nodes[id];
        n.count = 0;
        n.left = left;
        n.right = right;
        id
    }

    /// Where along `o + t d` (t from 0) the ray is inside node `n`'s box: the entry `t`, or
    /// `None` when it misses.
    fn enter(&self, n: usize, o: V, d: V) -> Option<f64> {
        let node = &self.nodes[n];
        let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
        for k in 0..3 {
            if d[k] == 0.0 {
                if o[k] < node.lo[k] || o[k] > node.hi[k] {
                    return None;
                }
                continue;
            }
            let inv = 1.0 / d[k];
            let (a, b) = ((node.lo[k] - o[k]) * inv, (node.hi[k] - o[k]) * inv);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
        (t0 <= t1).then_some(t0)
    }

    /// Calls `visit` with each triangle whose box the ray passes, skipping boxes the ray enters
    /// beyond `limit()`; stops when `visit` returns true.
    fn walk(
        &self,
        o: V,
        d: V,
        limit: &dyn Fn() -> f64,
        visit: &mut dyn FnMut(usize) -> bool,
    ) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let mut stack = vec![0usize];
        while let Some(n) = stack.pop() {
            match self.enter(n, o, d) {
                Some(t) if t <= limit() => {}
                _ => continue,
            }
            let node = &self.nodes[n];
            if node.count > 0 {
                for &i in &self.order[node.start..node.start + node.count] {
                    if visit(i) {
                        return true;
                    }
                }
            } else {
                stack.push(node.right);
                stack.push(node.left);
            }
        }
        false
    }

    /// `Mesh::hit` over `tris`: the nearest hit, the lowest index of equal ones.
    pub fn hit(&self, tris: &[Tri], o: V, d: V) -> Option<(f64, usize)> {
        let best = std::cell::Cell::new(None::<(f64, usize)>);
        self.walk(
            o,
            d,
            &|| best.get().map_or(f64::INFINITY, |b| b.0),
            &mut |i| {
                if let Some(s) = tris.get(i).and_then(|t| ray_tri(o, d, t)) {
                    let better = match best.get() {
                        None => true,
                        Some((b, j)) => s < b || (s == b && i < j),
                    };
                    if better {
                        best.set(Some((s, i)));
                    }
                }
                false
            },
        );
        best.get()
    }

    /// `Mesh::blocked` over `tris`: anything in front of `o` along `d`.
    pub fn blocked(&self, tris: &[Tri], o: V, d: V) -> bool {
        self.walk(o, d, &|| f64::INFINITY, &mut |i| {
            tris.get(i).and_then(|t| ray_tri(o, d, t)).is_some()
        })
    }

    /// The square of the distance from `p` to node `n`'s box (0 inside it).
    fn box_dist2(&self, n: usize, p: V) -> f64 {
        let node = &self.nodes[n];
        let gx = (node.lo[0] - p[0]).max(p[0] - node.hi[0]).max(0.0);
        let gy = (node.lo[1] - p[1]).max(p[1] - node.hi[1]).max(0.0);
        let gz = (node.lo[2] - p[2]).max(p[2] - node.hi[2]).max(0.0);
        gx * gx + gy * gy + gz * gz
    }

    /// `Mesh::nearest` over the triangle indices: of the triangles `i` with `gap(i, most)` below
    /// `below`, the one of least gap, the lowest index of equal ones, as testing every triangle
    /// in order gives. `gap(i, most)` is the distance from `p` to triangle `i`, or anything above
    /// `most` when that is above `most`. The boxes are padded far above rounding, so a box
    /// farther than the best so far holds no triangle that is nearer or as near. The best so far
    /// starts at the triangle `seed`, when it is given and nearer than `below`.
    pub fn nearest(
        &self,
        p: V,
        below: f64,
        seed: Option<usize>,
        gap: &mut dyn FnMut(usize, f64) -> f64,
    ) -> Option<(usize, f64)> {
        if self.nodes.is_empty() {
            return None;
        }
        // The best so far: found, its index and its gap (`below` until one is found).
        let (mut found, mut at, mut most) = (false, 0usize, below);
        if let Some(i) = seed {
            let d = gap(i, below);
            if d < below {
                (found, at, most) = (true, i, d);
            }
        }
        let mut stack: Vec<(usize, f64)> = Vec::with_capacity(64);
        stack.push((0, self.box_dist2(0, p)));
        while let Some((n, near)) = stack.pop() {
            if near > most * most {
                continue;
            }
            let node = &self.nodes[n];
            if node.count > 0 {
                for &i in &self.order[node.start..node.start + node.count] {
                    let d = gap(i, most);
                    if d < most || (found && d == most && i < at) {
                        (found, at, most) = (true, i, d);
                    }
                }
            } else {
                let (l, r) = (node.left, node.right);
                let (dl, dr) = (self.box_dist2(l, p), self.box_dist2(r, p));
                // The nearer child is looked at first.
                if dl <= dr {
                    stack.push((r, dr));
                    stack.push((l, dl));
                } else {
                    stack.push((l, dl));
                    stack.push((r, dr));
                }
            }
        }
        found.then_some((at, most))
    }
}
