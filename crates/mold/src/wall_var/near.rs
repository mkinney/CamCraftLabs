//! MOLD-WALL-VAR: a grid of points, so that only points near each other are compared, for the
//! regions of like thickness and for the ball beside a region (CamCraftLabs#1063: the rule ran
//! twice as long as before, comparing every pair of measures in each of its two rules).
//! Provenance: a uniform grid of cells, a textbook neighbour search; our own code.

use crate::sample::dist;
use crate::topo::cluster_later;
use machinability::geom::V;
use std::collections::BTreeMap;

/// Items at points, by the cell of a grid that each point is in.
pub(super) struct Grid {
    size: f64,
    cells: BTreeMap<[i64; 3], Vec<usize>>,
}

impl Grid {
    /// A grid for finding the items within `near` of a point. Its cells are a little larger than
    /// `near`, so that rounding never puts two points within `near` of each other more than one
    /// cell apart.
    pub(super) fn new(items: impl IntoIterator<Item = (V, usize)>, near: f64) -> Grid {
        let mut g = Grid {
            size: 1.01 * near,
            cells: BTreeMap::new(),
        };
        for (q, k) in items {
            let c = g.cell(q);
            g.cells.entry(c).or_default().push(k);
        }
        g
    }

    fn cell(&self, q: V) -> [i64; 3] {
        q.map(|x| (x / self.size).floor() as i64)
    }

    /// Adds to `out` every item at a point within `near` of `q`, and some farther ones (those in
    /// the cells next to that of `q`); an item at two points may come twice.
    pub(super) fn around(&self, q: V, out: &mut Vec<usize>) {
        let c = self.cell(q);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if let Some(list) = self.cells.get(&[c[0] + x, c[1] + y, c[2] + z]) {
                        out.extend_from_slice(list);
                    }
                }
            }
        }
    }
}

/// The box round some points, grown by a distance: every point within that distance of one of
/// them is in it (and a little more, for rounding).
pub(super) struct Round {
    lo: V,
    hi: V,
}

impl Round {
    pub(super) fn new(points: impl IntoIterator<Item = V>, grow: f64) -> Round {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in points {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let g = grow * (1.0 + 1e-9) + 1e-9;
        Round {
            lo: lo.map(|x| x - g),
            hi: hi.map(|x| x + g),
        }
    }

    pub(super) fn holds(&self, q: V) -> bool {
        (0..3).all(|k| q[k] >= self.lo[k] && q[k] <= self.hi[k])
    }
}

/// The groups of `topo::cluster(walls.len(), joined)` for walls (sample point, point across the
/// wall), where `joined(a, b)` can hold only when the point of `b` is within `near` of the point
/// or of the point across of `a`: the same groups in the same order, as each item is joined to
/// the same later items in the same order.
pub(super) fn cluster_near(
    walls: &[(V, V)],
    near: f64,
    joined: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<usize>> {
    let grid = Grid::new(walls.iter().enumerate().map(|(k, w)| (w.0, k)), near);
    cluster_later(walls.len(), |a| {
        let (p, across) = walls[a];
        let mut out: Vec<usize> = Vec::new();
        grid.around(p, &mut out);
        grid.around(across, &mut out);
        out.retain(|&b| b > a && dist(p, walls[b].0).min(dist(across, walls[b].0)) <= near);
        out.sort_unstable();
        out.dedup();
        out.retain(|&b| joined(a, b));
        out
    })
}

/// For each of `kept`, the items of `rest` (both are places in `walls`: sample point, point across
/// the wall) that are `like` it, where that can hold only as in `cluster_near`.
pub(super) fn beside(
    walls: &[(V, V)],
    (kept, rest): (&[usize], &[usize]),
    near: f64,
    like: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); kept.len()];
    let grid = Grid::new(kept.iter().enumerate().map(|(k, &a)| (walls[a].0, k)), near);
    for &r in rest {
        let mut found: Vec<usize> = Vec::new();
        grid.around(walls[r].0, &mut found);
        grid.around(walls[r].1, &mut found);
        found.sort_unstable();
        found.dedup();
        for k in found.into_iter().filter(|&k| like(r, kept[k])) {
            out[k].push(r);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topo::cluster;

    #[test]
    fn the_grid_gives_the_groups_of_every_pair_in_the_same_order() {
        let mut s: u64 = 1063;
        let mut next = || {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        for (count, span, near) in [(300, 20.0, 1.0), (500, 8.0, 0.5), (200, 40.0, 2.5)] {
            let mut walls: Vec<(V, V)> = Vec::new();
            for _ in 0..count {
                let p = [span * next(), span * next(), 2.0 * next()];
                let across = [p[0], p[1], p[2] - 3.0 * next()];
                walls.push((p, across));
            }
            // Equal points and points exactly `near` apart.
            walls.push(walls[0]);
            walls.push((
                [walls[1].0[0] + near, walls[1].0[1], walls[1].0[2]],
                walls[1].1,
            ));
            let thick: Vec<f64> = (0..walls.len()).map(|_| 1.0 + next()).collect();
            let joined = |a: usize, b: usize| {
                let ((p, across), q) = (walls[a], walls[b].0);
                dist(p, q).min(dist(across, q)) <= near && (thick[a] - thick[b]).abs() <= 0.3
            };
            assert_eq!(
                cluster_near(&walls, near, joined),
                cluster(walls.len(), joined)
            );
            // The left-out items beside each kept one: the same as by trying every pair.
            let (rest, kept): (Vec<usize>, Vec<usize>) = (0..walls.len()).partition(|k| k % 3 == 0);
            let every: Vec<Vec<usize>> = (kept.iter())
                .map(|&k| rest.iter().copied().filter(|&r| joined(r, k)).collect())
                .collect();
            assert!(every.iter().any(|x| !x.is_empty()));
            assert_eq!(beside(&walls, (&kept, &rest), near, joined), every);
        }
    }
}
