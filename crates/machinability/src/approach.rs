//! Minimum approach angle of the reach model (CamCraftLabs#336): a face counts as reached from a
//! direction only where the tool can cut it properly from there, not where it touches it edge-on.
//! Provenance: our own geometry rule on the surface samples; the angle is our own choice, not a
//! number from a source (docs/machinability.md, Tool directions).

use crate::geom::{Sample, V, add, dot, scale, unit};

/// Smallest angle between a face and the tool axis, as its sine, at which a facing cut counts on
/// a face that turns away from that direction elsewhere (about 10 degrees). Below it the tool only
/// grazes the face along its outline.
pub const MIN_APPROACH: f64 = 0.17;

/// A face is one plane when at least this share of its area has its normal within about 1 degree
/// of the face's mean normal, and it turns away from a direction when at least `AWAY_SHARE` of its
/// area does. Shares, not single samples: a mesher can leave a few odd triangles on a face (the
/// page's mesh of the deep_hole bore had some with normal -Z), and one of them must not change
/// the reach of the whole face.
const PLANE_SHARE: f64 = 0.98;
const AWAY_SHARE: f64 = 0.02;

/// A plane face whose normal is within about 1 degree of +Z or -Z is a floor of the top or the
/// bottom. Only Z: the part's Z is its orientation in the vise as modelled, and a wall square to
/// X or Y is still cut by the flank from the top (a side setup is not needed for it).
const FLOOR: f64 = 0.9998;

/// A floor goes to its own direction when that direction reaches at least this share of it.
const FLOOR_SHARE: f64 = 0.5;

/// Per face: its samples, the plane normal if all its samples share one, and the weight of the
/// samples that each direction reaches.
struct FaceInfo {
    samples: Vec<usize>,
    plane: Option<V>,
    total: f64,
    reached: Vec<f64>,
}

fn faces(samples: &[Sample], mask: &[u32], ndir: usize) -> Vec<FaceInfo> {
    let nf = samples.iter().map(|s| s.face + 1).max().unwrap_or(0);
    let mut out: Vec<FaceInfo> = (0..nf)
        .map(|_| FaceInfo {
            samples: Vec::new(),
            plane: None,
            total: 0.0,
            reached: vec![0.0; ndir],
        })
        .collect();
    let mut mean = vec![[0.0; 3]; nf];
    for (i, (sm, m)) in samples.iter().zip(mask).enumerate() {
        let f = &mut out[sm.face];
        f.samples.push(i);
        f.total += sm.w;
        mean[sm.face] = add(mean[sm.face], scale(sm.n, sm.w));
        for (k, r) in f.reached.iter_mut().enumerate() {
            if m >> k & 1 == 1 {
                *r += sm.w;
            }
        }
    }
    for (f, m) in out.iter_mut().zip(mean) {
        let n = unit(m);
        let on: f64 = f
            .samples
            .iter()
            .filter(|&&i| dot(samples[i].n, n) >= FLOOR)
            .map(|&i| samples[i].w)
            .sum();
        if f.total > 0.0 && on / f.total >= PLANE_SHARE {
            f.plane = Some(n);
        }
    }
    out
}

/// Share of the face's area whose normal points away from `d` by `MIN_APPROACH` or more.
fn away_share(f: &FaceInfo, samples: &[Sample], d: V) -> f64 {
    if f.total <= 0.0 {
        return 0.0;
    }
    let w: f64 = f
        .samples
        .iter()
        .filter(|&&i| dot(samples[i].n, d) < -MIN_APPROACH)
        .map(|&i| samples[i].w)
        .sum();
    w / f.total
}

/// The faces of a part as some directions touch them: worked out once, then used for each choice of these
/// directions (CamCraftLabs#1642).
pub struct Touched {
    faces: Vec<FaceInfo>,
    /// Per face, one bit for each direction that the face turns away from somewhere.
    away: Vec<u32>,
    dirs: Vec<V>,
}

impl Touched {
    /// `touch` has one bit for each of `dirs`.
    pub fn new(samples: &[Sample], touch: &[u32], dirs: &[V]) -> Touched {
        let faces = faces(samples, touch, dirs.len());
        let away_of = |f: &FaceInfo| {
            let away = |k: &usize| away_share(f, samples, dirs[*k]) >= AWAY_SHARE;
            (0..dirs.len()).filter(away).fold(0, |all, k| all | 1 << k)
        };
        let away = faces.iter().map(away_of).collect();
        let dirs = dirs.to_vec();
        Touched { faces, away, dirs }
    }

    /// [`apply`] for the directions with the indexes `own`: the bit `k` of `mask` is for the `k`th of them.
    pub fn clear(&self, samples: &[Sample], mask: &mut [u32], own: &[usize]) {
        for (f, away) in self.faces.iter().zip(&self.away) {
            let floor = f.plane.and_then(|n| {
                own.iter().position(|&j| {
                    self.dirs[j][2].abs() >= FLOOR
                        && dot(n, self.dirs[j]) >= FLOOR
                        && f.total > 0.0
                        && f.reached[j] / f.total >= FLOOR_SHARE
                })
            });
            for (k, &j) in own.iter().enumerate() {
                let other_floor = floor.is_some_and(|k0| k0 != k);
                if !other_floor && away >> j & 1 == 0 {
                    continue;
                }
                for &i in &f.samples {
                    if dot(samples[i].n, self.dirs[j]) < MIN_APPROACH {
                        mask[i] &= !(1 << k);
                    }
                }
            }
        }
    }
}

/// Clears the reach bits that are only an edge-on touch:
/// - a plane face normal to +Z (or -Z) that the top (or the bottom) reaches over most of its area
///   is a floor, cut from that side; the other directions, which would only run along it, do not
///   count for it;
/// - a face that turns away from a direction somewhere (a rounded or freeform wall seen from the
///   side) counts for that direction only where it faces the tool by `MIN_APPROACH` or more, not
///   along the outline where the tool grazes it.
pub fn apply(samples: &[Sample], mask: &mut [u32], dirs: &[V]) {
    let all: Vec<usize> = (0..dirs.len()).collect();
    Touched::new(samples, mask, dirs).clear(samples, mask, &all);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(n: V, face: usize) -> Sample {
        Sample {
            p: [0.0; 3],
            n,
            face,
            w: 1.0,
        }
    }

    const TOP: V = [0.0, 0.0, 1.0];
    const RIGHT: V = [1.0, 0.0, 0.0];

    #[test]
    fn a_floor_is_cut_from_the_top_not_along_it_from_the_side() {
        let s = vec![sample(TOP, 0), sample(TOP, 0)];
        let mut mask = vec![0b11, 0b11];
        apply(&s, &mut mask, &[TOP, RIGHT]);
        assert_eq!(mask, [0b01, 0b01]);
    }

    #[test]
    fn a_floor_the_top_cannot_reach_keeps_its_side_reach() {
        let s = vec![sample(TOP, 0), sample(TOP, 0)];
        let mut mask = vec![0b10, 0b10];
        apply(&s, &mut mask, &[TOP, RIGHT]);
        assert_eq!(mask, [0b10, 0b10]);
    }

    #[test]
    fn a_plane_wall_keeps_its_flank_reach_from_the_top() {
        let s = vec![sample(RIGHT, 0), sample(RIGHT, 0)];
        let mut mask = vec![0b01, 0b01];
        apply(&s, &mut mask, &[TOP]);
        assert_eq!(mask, [0b01, 0b01]);
    }

    #[test]
    fn a_side_wall_facing_an_allowed_side_is_still_cut_by_the_flank_from_the_top() {
        let s = vec![sample(RIGHT, 0), sample(RIGHT, 0)];
        let mut mask = vec![0b11, 0b11];
        apply(&s, &mut mask, &[TOP, RIGHT]);
        assert_eq!(mask, [0b11, 0b11]);
    }

    #[test]
    fn a_rounded_face_seen_edge_on_from_the_side_is_not_reached_where_it_grazes() {
        // a boss wall wrapping round: from the right, one sample faces it, one is edge-on
        // (normal along Y), one faces away
        let s = vec![
            sample(RIGHT, 0),
            sample([0.0, 1.0, 0.0], 0),
            sample([-1.0, 0.0, 0.0], 0),
        ];
        let mut mask = vec![0b1, 0b1, 0b0];
        apply(&s, &mut mask, &[RIGHT]);
        assert_eq!(mask, [0b1, 0b0, 0b0]);
    }

    #[test]
    fn a_stray_triangle_does_not_change_the_reach_of_a_bore() {
        // a bore wall along the tool (normals square to it) with one odd sample pointing down,
        // as the page's mesher left on the deep_hole bore: the flank reach stays
        let mut s: Vec<Sample> = (0..100).map(|_| sample(RIGHT, 0)).collect();
        s.push(sample([0.0, 0.0, -1.0], 0));
        let mut mask = vec![0b1; 101];
        apply(&s, &mut mask, &[TOP]);
        assert!(mask[..100].iter().all(|m| *m == 0b1));
    }

    #[test]
    fn a_floor_with_a_stray_triangle_is_still_a_floor() {
        let mut s: Vec<Sample> = (0..100).map(|_| sample(TOP, 0)).collect();
        s.push(sample(RIGHT, 0));
        let mut mask = vec![0b11; 101];
        apply(&s, &mut mask, &[TOP, RIGHT]);
        assert!(mask[..100].iter().all(|m| *m == 0b01));
    }

    #[test]
    fn a_fillet_from_the_top_keeps_its_steep_end() {
        // a round from the top face down to a wall: normals from +Z to +X, none faces away
        let s = vec![
            sample(TOP, 0),
            sample([0.99, 0.0, 0.1], 0),
            sample(RIGHT, 0),
        ];
        let mut mask = vec![0b1, 0b1, 0b1];
        apply(&s, &mut mask, &[TOP]);
        assert_eq!(mask, [0b1, 0b1, 0b1]);
    }
}
