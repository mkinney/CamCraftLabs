//! The two walls of an upright inside corner right at its edge, flat or round (CamCraftLabs#1635):
//! which way each one looks there, how it bends, what a round tool leaves between them and what a
//! fillet adds.
//! Provenance: our own plane geometry; a tool that touches a line keeps its middle its radius from
//! it, and one that touches a circle keeps its middle the sum or the difference of the radii from
//! the middle of the circle.

use crate::brep::{Brep, Edge, edge_dir};
use crate::geom::{V, dot, len, scale, sub, unit};

/// How far a wall may lean from the edge that lies in it: about 1 degree, as in access.rs.
const LEAN: f64 = 0.02;
/// Directions closer than this cosine are the same (as the tool axis in corners.rs).
const ALONG: f64 = 0.9999;

/// A wall at the corner edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    /// Its outward normal at the middle of the edge.
    pub normal: V,
    /// One over its radius across the edge: above 0 for a hollow wall (its axis lies in the open),
    /// below 0 for one that stands out, 0 for a flat one and for a surface without a radius.
    pub bend: f64,
}

/// The two walls of the straight edge `e`, in the order of its faces; none when one of them has no
/// known direction there.
pub fn walls(brep: &Brep, e: &Edge) -> Option<[Wall; 2]> {
    match e.faces.as_slice() {
        [_, _] => Some([wall(brep, e, 0)?, wall(brep, e, 1)?]),
        _ => None,
    }
}

/// The wall of the edge `e` on its face number `k`.
pub(crate) fn wall(brep: &Brep, e: &Edge, k: usize) -> Option<Wall> {
    let f = brep.faces.get(*e.faces.get(k)?)?;
    let along = edge_dir(e);
    match f.kind.as_str() {
        "plane" => Some(Wall {
            normal: f.normal,
            bend: 0.0,
        }),
        "cylinder" => {
            let (axis, r, hollow) = (unit(f.axis?), f.radius?, f.concave?);
            // The straight lines of a cylinder run along its axis.
            if r <= 0.0 || dot(axis, along).abs() < ALONG {
                return None;
            }
            let from = sub(e.mid, f.origin?);
            let out = unit(sub(from, scale(axis, dot(from, axis))));
            let side = if hollow { -1.0 } else { 1.0 };
            Some(Wall {
                normal: scale(out, side),
                bend: -side / r,
            })
        }
        // Another surface (a gear flank, for example): its exact normal, when the reader gave it.
        _ => {
            let n = e.normals?[k];
            let sound = n.iter().all(|x| x.is_finite()) && len(n) > 0.5;
            (sound && dot(unit(n), along).abs() <= LEAN).then(|| Wall {
                normal: unit(n),
                bend: 0.0,
            })
        }
    }
}

/// The turn between the two walls, in radians: 0 where one runs on smoothly into the other.
pub fn turn([a, b]: &[Wall; 2]) -> f64 {
    dot(a.normal, b.normal).clamp(-1.0, 1.0).acos()
}

/// The middle of a round of radius `r` that touches both walls, seen from the corner, as its parts
/// along the two normals. None when no such round has room between the walls.
fn middle([a, b]: &[Wall; 2], r: f64) -> Option<[f64; 2]> {
    if a.bend * r >= 1.0 || b.bend * r >= 1.0 {
        return None;
    }
    let g = dot(a.normal, b.normal);
    let d = 1.0 - g * g;
    if d < 1e-9 {
        return None;
    }
    // With c the middle and m = c.c, touching a wall is c.n = r - bend r^2 / 2 + bend m / 2, for a
    // flat wall and for both kinds of round ones. c is then linear in m, and c.c = m gives m.
    let line = |w: &Wall| [r - w.bend * r * r / 2.0, w.bend / 2.0];
    let (p, q) = (line(a), line(b));
    let square = |i: usize, j: usize| {
        let mixed = (p[i] * q[j] + p[j] * q[i]) / 2.0;
        (p[i] * p[j] - 2.0 * g * mixed + q[i] * q[j]) / d
    };
    let (c0, c1, c2) = (square(0, 0), 2.0 * square(0, 1) - 1.0, square(1, 1));
    let root = c1 * c1 - 4.0 * c2 * c0;
    if root < 0.0 || c1 >= 0.0 {
        return None;
    }
    // The root nearest to the corner, in the form that also holds for two flat walls (c2 = 0).
    let m = 2.0 * c0 / (root.sqrt() - c1);
    let (p, q) = (p[0] + p[1] * m, q[0] + q[1] * m);
    Some([(p - g * q) / d, (q - g * p) / d])
}

/// The distance in mm from the corner to the round that a tool of radius `r` leaves in it. Where no
/// such tool has room between the walls it is that between the two flats that touch them.
pub fn left(walls: &[Wall; 2], r: f64) -> f64 {
    let g = dot(walls[0].normal, walls[1].normal);
    if let Some([a, b]) = middle(walls, r) {
        return ((a * a + b * b + 2.0 * a * b * g).sqrt() - r).max(0.0);
    }
    // The tool touches both walls; half the turn between them sets how far it stays away.
    let half = ((1.0 + g) / 2.0).max(1e-9).sqrt();
    r * (1.0 / half - 1.0)
}

/// The area in mm^2 between the two walls and a fillet of radius `r`. None when it has no room.
pub fn fillet_area(walls: &[Wall; 2], r: f64) -> Option<f64> {
    let [x, y] = middle(walls, r)?;
    let g = dot(walls[0].normal, walls[1].normal);
    let d = (1.0 - g * g).sqrt();
    // In the plane across the edge: the first normal is [1, 0].
    let normals = [[1.0, 0.0], [g, d]];
    let c = [x + y * g, y * d];
    let area = |a: [f64; 2], b: [f64; 2]| (a[0] * b[1] - a[1] * b[0]).abs() / 2.0;
    let (mut sum, mut ways) = (0.0, [[0.0; 2]; 2]);
    for ((w, n), way) in walls.iter().zip(normals).zip(&mut ways) {
        // From the middle of the fillet to where it touches the wall.
        let to = if w.bend == 0.0 {
            [-r * n[0], -r * n[1]]
        } else {
            let k = 1.0 / w.bend;
            let away = [c[0] - k * n[0], c[1] - k * n[1]];
            let l = away[0].hypot(away[1]) * w.bend.signum();
            [r * away[0] / l, r * away[1] / l]
        };
        let touch = [c[0] + to[0], c[1] + to[1]];
        sum += area(c, touch);
        // The piece between the wall and the straight line from the corner to that point.
        if w.bend != 0.0 {
            let k = 1.0 / w.bend.abs();
            let angle = 2.0 * (touch[0].hypot(touch[1]) / (2.0 * k)).min(1.0).asin();
            sum += w.bend.signum() * k * k * (angle - angle.sin()) / 2.0;
        }
        *way = to;
    }
    let [a, b] = ways;
    let angle = (a[0] * b[0] + a[1] * b[1]) / (r * r);
    Some(sum - r * r * angle.clamp(-1.0, 1.0).acos() / 2.0)
}

#[cfg(test)]
#[path = "cornergeo_tests.rs"]
mod tests;
