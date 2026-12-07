//! Coverage of reference loops by cutting moves, and the gouge guard for a
//! lead. Source: our own design (CamCraftLabs#24); the distance to a segment
//! and the even-odd rule are from `paths`.

use crate::compare::dist_seg;
use crate::geom::{Loop, P2};
use crate::paths::{Air, dist_loops, inside, sample};

/// The wrong side of the model for a tool centre: a point that is closer to
/// the model boundary than the tool reach, or on the model's side of it, is
/// a gouge. A lead that has such a point is not a lead; it stays in the
/// compared moves and fails there.
#[derive(Debug, Clone)]
pub struct Gouge {
    /// The boundary of the model region (outer loop and islands).
    pub boundary: Vec<Loop>,
    /// `true`: the tool centre belongs inside the region (a pocket).
    /// `false`: it belongs outside (a contour around the part).
    pub inside: bool,
    /// Tool radius plus stock to leave, less the tolerance.
    pub min_dist: f64,
}

impl Gouge {
    pub fn hits(&self, m: &[P2], density: f64) -> bool {
        sample(m, density).into_iter().any(|p| {
            inside(p, &self.boundary) != self.inside
                || dist_loops(p, &self.boundary) < self.min_dist
        })
    }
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

/// The coverage of each reference loop on its own, in the order of the
/// loops. A sample point in the air is left out; a loop that is wholly in the
/// air has nothing to cover and counts as 1.
pub fn coverage_each(
    reference: &[Loop],
    paths: &[&[P2]],
    tol: f64,
    density: f64,
    air: Option<Air>,
) -> Vec<f64> {
    reference
        .iter()
        .map(|l| {
            let mut c = l.clone();
            c.extend(l.first().copied());
            let (mut all, mut hit) = (0usize, 0usize);
            for s in sample(&c, density) {
                if air.is_some_and(|a| a.has(&[s])) {
                    continue;
                }
                all += 1;
                let near = paths
                    .iter()
                    .any(|p| p.windows(2).any(|w| dist_seg(s, w[0], w[1]) <= tol));
                hit += usize::from(near);
            }
            if all == 0 {
                1.0
            } else {
                hit as f64 / all as f64
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::cut_leads;

    fn sq(s: f64) -> Loop {
        vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]]
    }

    #[test]
    fn coverage_is_the_share_of_the_loop_that_a_path_runs_on() {
        let half: Vec<P2> = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let c = coverage(&[sq(10.0)], &[&half], 0.01, 0.1);
        assert!((c - 0.5).abs() < 0.03, "{c}");
    }

    #[test]
    fn a_lead_that_gouges_is_not_cut_off() {
        // Contour of a 10 x 10 part, 2 mm out. The first move runs inside
        // the offset loop, 0.5 mm into the part.
        let reference = [vec![[-2.0, -2.0], [12.0, -2.0], [12.0, 12.0], [-2.0, 12.0]]];
        let g = Gouge {
            boundary: vec![sq(10.0)],
            inside: false,
            min_dist: 1.99,
        };
        let moves = vec![
            vec![[0.0, -1.5], [10.0, -1.5]],
            vec![[10.0, -1.5], [10.0, -2.0]],
            vec![[10.0, -2.0], [0.0, -2.0]],
        ];
        let blind = cut_leads(&moves, &reference, 0.01, 0.1, 2, None);
        assert_eq!(blind.len(), 1, "without the check the gouge is a lead");
        let kept = cut_leads(&moves, &reference, 0.01, 0.1, 2, Some(&g));
        assert_eq!(kept.len(), 3, "the gouge stays and fails the comparison");
        // A lead from far out is still a lead.
        let ok = vec![
            vec![[-5.0, -5.0], [0.0, -2.0]],
            vec![[0.0, -2.0], [10.0, -2.0]],
        ];
        assert_eq!(cut_leads(&ok, &reference, 0.01, 0.1, 2, Some(&g)).len(), 1);
    }

    #[test]
    fn each_ring_has_its_own_coverage_and_air_is_left_out() {
        let rings = [
            sq(10.0),
            vec![[2.0, 2.0], [8.0, 2.0], [8.0, 8.0], [2.0, 8.0]],
        ];
        let outer: Vec<P2> = vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, 10.0],
            [0.0, 10.0],
            [0.0, 0.0],
        ];
        let c = coverage_each(&rings, &[&outer], 0.01, 0.1, None);
        assert!(c[0] > 0.99 && c[1] < 0.01, "{c:?}");
        let air = Air {
            axis: 0,
            sign: 1.0,
            limit: 5.0,
        };
        let half: Vec<P2> = vec![[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0], [0.0, 0.0]];
        let c = coverage_each(&rings[..1], &[&half], 0.01, 0.1, Some(air));
        assert!(c[0] > 0.97, "{c:?}");
    }
}
