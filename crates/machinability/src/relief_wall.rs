//! What stands beside a corner relief, over its whole height (CamCraftLabs#1285): the shortest
//! distance from the axis of the round to the faces behind the two walls, with no sampling. The
//! rays of relief_room.rs look at a few heights only, and a hole across the part fits between two.
//! Provenance: our own plane geometry: each triangle is cut to the pocket's height and to the side
//! of the round that lies in a wall, and measured as it is seen along the axis.

use super::{Corner, LAND, NUDGE, land};
use crate::geom::{Mesh, Tri, V, cross, dot, sub};
use crate::settings::Settings;
use crate::text::{f2, tr};

/// The part of the depth at each end where a face that looks out of that end does not count: the
/// top of a part may slope a little away from the corner. The rays stop at the same places.
const ENDS: f64 = 0.02;

/// A point seen along the axis from the centre of the round: two coordinates and the height.
type P = [f64; 3];
/// The points with `f[0] * x + f[1] * y + f[2] * height + f[3] >= 0`.
type Half = [f64; 4];

fn value(f: &Half, p: &P) -> f64 {
    f[0] * p[0] + f[1] * p[1] + f[2] * p[2] + f[3]
}

/// The part of a convex polygon in all the half-spaces.
fn clip(poly: &[P], halves: &[Half]) -> Vec<P> {
    let mut now = poly.to_vec();
    for f in halves {
        let mut next = Vec::with_capacity(now.len() + 1);
        for (a, b) in now.iter().zip(now.iter().cycle().skip(1)) {
            let (va, vb) = (value(f, a), value(f, b));
            if va >= 0.0 {
                next.push(*a);
            }
            if (va >= 0.0) != (vb >= 0.0) {
                let t = va / (va - vb);
                next.push([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t));
            }
        }
        now = next;
    }
    now
}

/// The distance from the axis to a convex polygon, seen along the axis; `None` for no polygon.
fn nearest(poly: &[P]) -> Option<f64> {
    let mut least: Option<f64> = None;
    let (mut left, mut right) = (false, false);
    for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let long = d[0] * d[0] + d[1] * d[1];
        let t = if long < 1e-24 {
            0.0
        } else {
            (-(a[0] * d[0] + a[1] * d[1]) / long).clamp(0.0, 1.0)
        };
        let gap = (a[0] + t * d[0]).hypot(a[1] + t * d[1]);
        least = Some(least.map_or(gap, |x| x.min(gap)));
        let side = a[0] * b[1] - a[1] * b[0];
        left |= side > 1e-12;
        right |= side < -1e-12;
    }
    // The axis goes through the polygon when it lies on the same side of every edge.
    if left != right { Some(0.0) } else { least }
}

impl Corner<'_> {
    /// The thinnest wall that the round leaves anywhere between the corner's two ends (`low` and
    /// `high`, along `axis`), `f64::MAX` when nothing stands near; also the tongue of the cut wall
    /// before an opening in it, when that is narrower than [`land`]. An error when the round cuts
    /// into an opening behind a wall or into something in the pocket.
    pub fn beside(
        &self,
        mesh: &Mesh,
        s: &Settings,
        low: V,
        high: V,
        axis: V,
    ) -> Result<f64, String> {
        let (n, r) = (self.number, self.radius);
        let u = self.normals[0];
        let v = cross(axis, u);
        let flat = |d: V| [dot(d, u), dot(d, v)];
        let (off, walls) = (flat(self.off), self.normals.map(flat));
        let top = dot(sub(high, low), axis);
        // How far the centre lies before a wall.
        let deep = |m: &[f64; 2]| off[0] * m[0] + off[1] * m[1];
        // Behind a wall, and there only in the directions in which the round itself lies in the
        // wall: two half-spaces through the axis. With it the end of the cut in the wall, as far
        // from the middle of the cut as the corner point.
        let mut behind: Vec<([Half; 3], [f64; 2])> = Vec::with_capacity(2);
        for m in &walls {
            let c = ((deep(m) + 2.0 * NUDGE) / r).max(0.0);
            if c < 1.0 {
                let k = (1.0 - c * c).sqrt();
                let edge = |q: [f64; 2]| [c * q[0] - k * m[0], c * q[1] - k * m[1], 0.0, 0.0];
                let halves = [
                    [-m[0], -m[1], 0.0, -deep(m) - 2.0 * NUDGE],
                    edge([-m[1], m[0]]),
                    edge([m[1], -m[0]]),
                ];
                let end = [0, 1].map(|i| off[i] - 2.0 * deep(m) * m[i]);
                behind.push((halves, end));
            }
        }
        // In the pocket: before both walls.
        let before = walls.map(|m| [m[0], m[1], 0.0, deep(&m) - 2.0 * NUDGE]);
        let mut least = f64::MAX;
        for t in &mesh.tris {
            let up = dot(t.n, axis);
            let from = if up < -0.5 { ENDS * top } else { NUDGE };
            let to = top - if up > 0.5 { ENDS * top } else { NUDGE };
            let seen = self.seen(t, low, axis, [u, v]);
            if seen.iter().all(|p| p[2] < from) || seen.iter().all(|p| p[2] > to) {
                continue;
            }
            let poly = clip(&seen, &[[0.0, 0.0, 1.0, -from], [0.0, 0.0, -1.0, to]]);
            if nearest(&clip(&poly, &before)).is_some_and(|d| d < r - 2.0 * NUDGE) {
                return Err(tr!("fix.relief.opposite", n = n, r = f2(r)));
            }
            // A face that looks away from the axis is the far side of a wall. The others are the
            // far side of an opening, but none may lie inside the round.
            let m = flat(t.n);
            let away = [m[0], m[1], 0.0, 0.0];
            for (halves, end) in &behind {
                let part = clip(&poly, halves);
                let far = nearest(&clip(&part, &[away])).unwrap_or(f64::MAX);
                if far < r + LAND || nearest(&part).is_some_and(|d| d < r) {
                    return Err(tr!("fix.relief.opens", n = n, r = f2(r)));
                }
                least = least.min(far - r);
                let k = -(m[0] * end[0] + m[1] * end[1]);
                let mut tongue = clip(&poly, &[halves[0], [m[0], m[1], 0.0, k]]);
                for p in &mut tongue {
                    *p = [p[0] - end[0], p[1] - end[1], p[2]];
                }
                if let Some(left) = nearest(&tongue).filter(|d| *d < land(s) - 3.0 * NUDGE) {
                    least = least.min(left);
                }
            }
        }
        Ok(least)
    }

    /// A triangle as seen along the axis from the centre of the round.
    fn seen(&self, t: &Tri, low: V, axis: V, [u, v]: [V; 2]) -> [P; 3] {
        [t.a, t.b, t.c].map(|p| {
            let d = sub(p, low);
            let q = sub(d, self.off);
            [dot(q, u), dot(q, v), dot(d, axis)]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_is_to_the_nearest_point_and_nothing_when_the_axis_goes_through() {
        let square = |x: f64| -> [P; 4] {
            [
                [x, -1.0, 0.0],
                [x + 2.0, -1.0, 0.0],
                [x + 2.0, 1.0, 5.0],
                [x, 1.0, 5.0],
            ]
        };
        // The nearest point lies in the middle of a side.
        assert_eq!(nearest(&square(3.0)), Some(3.0));
        assert_eq!(nearest(&square(-1.0)), Some(0.0));
        assert_eq!(nearest(&[]), None);
        // Upright: seen along the axis it is a line.
        let upright = [[2.0, -1.0, 0.0], [2.0, 1.0, 0.0], [2.0, 1.0, 9.0]];
        assert_eq!(nearest(&upright), Some(2.0));
    }

    #[test]
    fn clipping_keeps_the_part_between_two_heights() {
        let t = [[1.0, 0.0, 0.0], [1.0, 0.0, 10.0], [5.0, 0.0, 10.0]];
        let part = clip(&t, &[[0.0, 0.0, 1.0, -4.0], [0.0, 0.0, -1.0, 6.0]]);
        assert_eq!(part.len(), 4, "{part:?}");
        assert!(part.iter().all(|p| (4.0..=6.0).contains(&p[2])), "{part:?}");
        assert_eq!(nearest(&part), Some(1.0));
        assert!(clip(&t, &[[0.0, 0.0, 1.0, -11.0]]).is_empty());
    }
}
