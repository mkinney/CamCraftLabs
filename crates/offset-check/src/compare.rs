//! Compares the loops of a candidate path with the loops of a reference
//! offset: Hausdorff distance, loops missing or extra, loops that run the
//! wrong way. Source: the Hausdorff distance as published in any text on
//! computational geometry; the matching is our own design (CamCraftLabs#24).

use crate::geom::{Loop, P2, area};

#[derive(Debug, Clone, Copy)]
pub struct Tol {
    /// Largest Hausdorff distance (mm) at which two loops agree.
    pub hausdorff: f64,
    /// Spacing (mm) of the samples along each segment.
    pub density: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Pair {
    /// Index in the reference, index in the candidate.
    pub reference: usize,
    pub candidate: usize,
    pub hausdorff: f64,
    /// Where the distance is largest, on the loop that it was found on.
    pub at: P2,
    /// The two loops have opposite signed areas.
    pub reversed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Diff {
    pub pairs: Vec<Pair>,
    /// Reference loops no candidate loop was left for.
    pub missing: Vec<usize>,
    /// Candidate loops no reference loop was left for.
    pub extra: Vec<usize>,
}

impl Diff {
    pub fn agrees(&self, tol: &Tol) -> bool {
        self.missing.is_empty()
            && self.extra.is_empty()
            && self
                .pairs
                .iter()
                .all(|p| !p.reversed && p.hausdorff <= tol.hausdorff)
    }

    /// The largest Hausdorff distance over the pairs (0 with no pairs).
    pub fn worst(&self) -> f64 {
        self.pairs.iter().map(|p| p.hausdorff).fold(0.0, f64::max)
    }
}

pub fn dist_seg(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

fn dist_loop(p: P2, l: &[P2]) -> f64 {
    let n = l.len();
    (0..n)
        .map(|i| dist_seg(p, l[i], l[(i + 1) % n]))
        .fold(f64::INFINITY, f64::min)
}

/// Directed Hausdorff distance from `a` to `b`, and the point of `a` where
/// it is reached.
fn directed(a: &[P2], b: &[P2], density: f64) -> (f64, P2) {
    let n = a.len();
    let mut worst = (0.0, a.first().copied().unwrap_or([0.0, 0.0]));
    for i in 0..n {
        let (p, q) = (a[i], a[(i + 1) % n]);
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        let steps = (len / density).ceil().max(1.0) as usize;
        for k in 0..steps {
            let t = k as f64 / steps as f64;
            let s = [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
            let d = dist_loop(s, b);
            if d > worst.0 {
                worst = (d, s);
            }
        }
    }
    worst
}

/// Symmetric Hausdorff distance between two closed polylines, and where.
pub fn hausdorff(a: &[P2], b: &[P2], density: f64) -> (f64, P2) {
    let (d1, p1) = directed(a, b, density);
    let (d2, p2) = directed(b, a, density);
    if d1 >= d2 { (d1, p1) } else { (d2, p2) }
}

/// Pairs the loops by closeness (smallest distance first, each loop once);
/// what is left on either side is missing or extra.
pub fn compare(reference: &[Loop], candidate: &[Loop], tol: &Tol) -> Diff {
    let mut all: Vec<Pair> = Vec::new();
    for (i, r) in reference.iter().enumerate() {
        for (j, c) in candidate.iter().enumerate() {
            let (h, at) = hausdorff(r, c, tol.density);
            all.push(Pair {
                reference: i,
                candidate: j,
                hausdorff: h,
                at,
                reversed: (area(r) < 0.0) != (area(c) < 0.0),
            });
        }
    }
    all.sort_by(|a, b| a.hausdorff.total_cmp(&b.hausdorff));
    let (mut used_r, mut used_c) = (vec![false; reference.len()], vec![false; candidate.len()]);
    let mut d = Diff::default();
    for p in all {
        if !used_r[p.reference] && !used_c[p.candidate] {
            used_r[p.reference] = true;
            used_c[p.candidate] = true;
            d.pairs.push(p);
        }
    }
    d.pairs.sort_by_key(|p| p.reference);
    d.missing = (0..reference.len()).filter(|&i| !used_r[i]).collect();
    d.extra = (0..candidate.len()).filter(|&j| !used_c[j]).collect();
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::reversed;

    const TOL: Tol = Tol {
        hausdorff: 0.01,
        density: 0.05,
    };

    fn sq(s: f64) -> Loop {
        vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]]
    }

    #[test]
    fn equal_loops_agree_and_a_shifted_loop_does_not() {
        assert!(compare(&[sq(10.0)], &[sq(10.0)], &TOL).agrees(&TOL));
        let d = compare(&[sq(10.0)], &[sq(10.5)], &TOL);
        assert!(!d.agrees(&TOL));
        assert!(d.worst() > 0.5);
    }

    #[test]
    fn start_point_does_not_matter() {
        let mut b = sq(10.0);
        b.rotate_left(2);
        assert!(compare(&[sq(10.0)], &[b], &TOL).agrees(&TOL));
    }

    #[test]
    fn reversed_missing_and_extra_are_told_apart() {
        let d = compare(&[sq(10.0)], &[reversed(&sq(10.0))], &TOL);
        assert!(d.pairs[0].reversed && !d.agrees(&TOL));
        let d = compare(&[sq(10.0), sq(3.0)], &[sq(10.0)], &TOL);
        assert_eq!(d.missing, vec![1]);
        let d = compare(&[sq(10.0)], &[sq(10.0), sq(3.0)], &TOL);
        assert_eq!(d.extra, vec![1]);
    }
}
