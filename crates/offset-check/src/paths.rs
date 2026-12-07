//! One-sided checks of an open or partial CamCraft path against reference
//! loops: the path lies on the reference (`on`), the path stays inside the
//! reference region (`inside`), and the path reaches the reference boundary
//! (`reach`). A contour with tabs, an adaptive pass and a trochoidal slot are
//! not one closed loop, so the loop comparison does not fit them. Source: the
//! distance from a point to a segment and the even-odd rule, as in any text
//! on computational geometry; the rest is our own design (CamCraftLabs#24).

use crate::compare::dist_seg;
use crate::geom::{Loop, P2};

/// Points along a polyline, at most `density` apart, end points included.
pub fn sample(pts: &[P2], density: f64) -> Vec<P2> {
    let mut out = Vec::new();
    for w in pts.windows(2) {
        let (p, q) = (w[0], w[1]);
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        let steps = (len / density).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f64 / steps as f64;
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    out.extend(pts.last().copied());
    out
}

/// Distance from `p` to the nearest segment of the closed loops.
pub fn dist_loops(p: P2, loops: &[Loop]) -> f64 {
    loops
        .iter()
        .flat_map(|l| (0..l.len()).map(move |i| dist_seg(p, l[i], l[(i + 1) % l.len()])))
        .fold(f64::INFINITY, f64::min)
}

/// Even-odd rule over all loops: outer loops and islands together.
pub fn inside(p: P2, loops: &[Loop]) -> bool {
    let mut odd = false;
    for l in loops {
        let n = l.len();
        for i in 0..n {
            let (a, b) = (l[i], l[(i + 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
            {
                odd = !odd;
            }
        }
    }
    odd
}

/// The air beyond the model on an open side: a move that has a point there
/// is not cut from a wall that the model has, so it is not compared.
#[derive(Debug, Clone, Copy)]
pub struct Air {
    pub axis: usize,
    pub sign: f64,
    pub limit: f64,
}

impl Air {
    pub fn has(&self, m: &[P2]) -> bool {
        m.iter()
            .any(|p| p[self.axis] * self.sign > self.limit + 1e-6)
    }
}

/// A worst value and where it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Worst {
    pub dist: f64,
    pub at: P2,
}

fn worst_of(it: impl Iterator<Item = (f64, P2)>) -> Worst {
    it.fold(
        Worst {
            dist: 0.0,
            at: [0.0, 0.0],
        },
        |w, (d, p)| {
            if d > w.dist {
                Worst { dist: d, at: p }
            } else {
                w
            }
        },
    )
}

/// Largest distance of a point of the polylines from the reference loops.
pub fn off_reference(polys: &[&[P2]], reference: &[Loop], density: f64) -> Worst {
    worst_of(
        polys
            .iter()
            .flat_map(|p| sample(p, density))
            .map(|s| (dist_loops(s, reference), s)),
    )
}

/// Largest distance by which a point of the polylines lies outside the
/// region that the reference loops bound (0 when all lie inside or on it).
pub fn outside_region(polys: &[&[P2]], reference: &[Loop], density: f64) -> Worst {
    worst_of(polys.iter().flat_map(|p| sample(p, density)).map(|s| {
        let d = if inside(s, reference) {
            0.0
        } else {
            dist_loops(s, reference)
        };
        (d, s)
    }))
}

/// The moves of a chain that lie on the reference once the lead-in and the
/// lead-out are cut off: at most `max_lead` moves from each end, and only a
/// move that is itself off the reference. Returns the kept moves.
pub fn cut_leads<'a>(
    moves: &'a [Vec<P2>],
    reference: &[Loop],
    tol: f64,
    density: f64,
    max_lead: usize,
) -> &'a [Vec<P2>] {
    let on = |m: &Vec<P2>| off_reference(&[m], reference, density).dist <= tol;
    let (mut a, mut b) = (0, moves.len());
    while a < b && a < max_lead && !on(&moves[a]) {
        a += 1;
    }
    while b > a && moves.len() - b < max_lead && !on(&moves[b - 1]) {
        b -= 1;
    }
    &moves[a..b]
}

/// The moves that are left when the links between two reference loops are
/// taken out, and the number of links. A link starts and ends on the
/// reference, is no longer than `link_max` (0: no links), and is itself off
/// the reference: the move from one ring to the next.
pub fn without_links<'a>(
    moves: &'a [Vec<P2>],
    reference: &[Loop],
    tol: f64,
    density: f64,
    link_max: f64,
) -> (Vec<&'a [P2]>, usize) {
    let (mut keep, mut links) = (Vec::new(), 0);
    for m in moves {
        let (a, b) = (m[0], m[m.len() - 1]);
        let chord = (b[0] - a[0]).hypot(b[1] - a[1]);
        let link = link_max > 0.0
            && chord <= link_max
            && dist_loops(a, reference) <= tol
            && dist_loops(b, reference) <= tol
            && off_reference(&[m], reference, density).dist > tol;
        if link {
            links += 1;
        } else {
            keep.push(m.as_slice());
        }
    }
    (keep, links)
}

/// The share (0 to 1) of the reference length that lies within `tol` of one
/// of the paths, measured every `density` mm of the reference.
pub fn coverage(reference: &[Loop], paths: &[&[P2]], tol: f64, density: f64) -> f64 {
    let (mut all, mut hit) = (0usize, 0usize);
    for l in reference {
        let mut c = l.clone();
        c.extend(l.first().copied());
        for s in sample(&c, density) {
            all += 1;
            let near = paths
                .iter()
                .any(|p| p.windows(2).any(|w| dist_seg(s, w[0], w[1]) <= tol));
            hit += usize::from(near);
        }
    }
    if all == 0 {
        0.0
    } else {
        hit as f64 / all as f64
    }
}

/// How far the reference boundary is from the nearest point of the paths
/// (the largest such distance, measured every `density` mm of the boundary).
pub fn reach(reference: &[Loop], paths: &[&[P2]], density: f64) -> Worst {
    worst_of(
        reference
            .iter()
            .flat_map(|l| {
                let mut c = l.clone();
                c.extend(l.first().copied());
                sample(&c, density)
            })
            .map(|s| {
                let d = paths
                    .iter()
                    .flat_map(|p| p.windows(2).map(move |w| dist_seg(s, w[0], w[1])))
                    .fold(f64::INFINITY, f64::min);
                (d, s)
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camproj::Chain;

    fn sq(s: f64) -> Loop {
        vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]]
    }

    #[test]
    fn even_odd_counts_an_island_as_outside() {
        let loops = [
            sq(10.0),
            vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]],
        ];
        assert!(inside([1.0, 1.0], &loops));
        assert!(!inside([5.0, 5.0], &loops));
        assert!(!inside([11.0, 5.0], &loops));
    }

    #[test]
    fn a_path_on_the_loop_is_on_and_a_path_inside_is_not() {
        let on: Vec<P2> = vec![[0.0, 0.0], [10.0, 0.0]];
        let off: Vec<P2> = vec![[0.0, 0.5], [10.0, 0.5]];
        assert!(off_reference(&[&on], &[sq(10.0)], 0.1).dist < 1e-9);
        assert!((off_reference(&[&off], &[sq(10.0)], 0.1).dist - 0.5).abs() < 1e-9);
        assert_eq!(outside_region(&[&off], &[sq(10.0)], 0.1).dist, 0.0);
    }

    #[test]
    fn a_path_that_leaves_the_region_is_measured() {
        let out: Vec<P2> = vec![[5.0, 5.0], [5.0, 10.7]];
        let w = outside_region(&[&out], &[sq(10.0)], 0.1);
        assert!((w.dist - 0.7).abs() < 1e-9);
    }

    #[test]
    fn reach_finds_the_wall_that_no_pass_comes_near() {
        let near: Vec<P2> = vec![[0.0, 1.0], [10.0, 1.0]];
        let r = reach(&[sq(10.0)], &[&near], 0.5);
        assert!(r.dist > 8.0);
        let all: Vec<P2> = vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 10.0],
            [0.0, 10.0],
            [0.0, 0.0],
        ];
        assert!(reach(&[sq(10.0)], &[&all], 0.5).dist < 1e-9);
    }

    #[test]
    fn a_short_move_from_one_loop_to_the_next_is_a_link() {
        let rings = [
            sq(10.0),
            vec![[2.0, 2.0], [8.0, 2.0], [8.0, 8.0], [2.0, 8.0]],
        ];
        let moves = vec![
            vec![[0.0, 0.0], [10.0, 0.0]],
            vec![[10.0, 0.0], [8.0, 2.0]],
            vec![[8.0, 2.0], [5.0, 9.0]],
        ];
        let (keep, links) = without_links(&moves, &rings, 0.01, 0.1, 3.0);
        assert_eq!(links, 1);
        assert_eq!(keep.len(), 2);
        // Too long, or no links allowed: nothing is a link.
        assert_eq!(without_links(&moves, &rings, 0.01, 0.1, 1.0).1, 0);
        assert_eq!(without_links(&moves, &rings, 0.01, 0.1, 0.0).1, 0);
    }

    #[test]
    fn coverage_is_the_share_of_the_loop_that_a_path_runs_on() {
        let half: Vec<P2> = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let c = coverage(&[sq(10.0)], &[&half], 0.01, 0.1);
        assert!((c - 0.5).abs() < 0.03, "{c}");
    }

    #[test]
    fn a_move_beyond_the_limit_is_in_the_air() {
        let air = Air {
            axis: 0,
            sign: 1.0,
            limit: 30.0,
        };
        assert!(air.has(&[[29.0, 0.0], [31.0, 0.0]]));
        assert!(!air.has(&[[0.0, 0.0], [30.0, 0.0]]));
        let left = Air {
            axis: 0,
            sign: -1.0,
            limit: 0.0,
        };
        assert!(left.has(&[[-1.0, 0.0]]) && !left.has(&[[1.0, 0.0]]));
    }

    #[test]
    fn leads_are_cut_from_both_ends_and_the_cut_must_be_on() {
        let chain = Chain {
            z: 0.0,
            moves: vec![
                vec![[0.0, -3.0], [0.0, 0.0]],
                vec![[0.0, 0.0], [10.0, 0.0]],
                vec![[10.0, 0.0], [13.0, 3.0]],
            ],
        };
        let kept = cut_leads(&chain.moves, &[sq(10.0)], 0.01, 0.1, 2);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0][1], [10.0, 0.0]);
    }
}
