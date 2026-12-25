//! The movement, calculated before anything is drawn: how far the hinge opens before a finger of one
//! leaf comes nearer to the other leaf than the gap. Both leaves have the same section, so one
//! layer stands for both: the finger of leaf A against leaf B between B's fingers.
//! Provenance: our own geometry. The drawn bodies are measured as well (`check.rs`).

use super::bends::{as_leaf_b, bare_leaf, section};
use super::sizes::{OPENING, Sizes};
use crate::svg::Point;

/// What the outlines' straight steps may take from the true distance, mm.
const TOLERANCE: f64 = 0.005;

/// The distance from `p` to the segment `a`-`b`.
fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Which side of `a`-`b` the point `p` is on.
fn side(a: Point, b: Point, p: Point) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn edges(o: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    o.iter()
        .enumerate()
        .map(|(k, p)| (*p, o[(k + 1) % o.len()]))
}

fn inside(p: Point, o: &[Point]) -> bool {
    edges(o)
        .filter(|(a, b)| (a.1 > p.1) != (b.1 > p.1))
        .filter(|(a, b)| p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0)
        .count()
        % 2
        == 1
}

/// The distance between two outlines; 0 when they meet or one is in the other.
pub fn distance(p: &[Point], q: &[Point]) -> f64 {
    let first_in = |a: &[Point], b: &[Point]| a.first().is_some_and(|x| inside(*x, b));
    if first_in(p, q) || first_in(q, p) {
        return 0.0;
    }
    let mut least = f64::INFINITY;
    for (a, b) in edges(p) {
        for (c, d) in edges(q) {
            if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 {
                return 0.0;
            }
            let ends = [
                to_segment(a, c, d),
                to_segment(b, c, d),
                to_segment(c, a, b),
                to_segment(d, a, b),
            ];
            least = ends.into_iter().fold(least, f64::min);
        }
    }
    least
}

/// The gap between a finger of leaf A and leaf B when the hinge is open by `opening` degrees, mm.
pub fn gap_at(s: &Sizes, opening: f64) -> f64 {
    distance(&section(s), &as_leaf_b(&bare_leaf(s), opening))
}

/// The largest opening, in whole degrees, that the hinge reaches from closed with at least the gap
/// everywhere on the way.
pub fn opens_to(s: &Sizes) -> f64 {
    let (finger, leaf) = (section(s), bare_leaf(s));
    let mut reached = 0.0;
    for a in 0..=OPENING.1 as u32 {
        let a = f64::from(a);
        if distance(&finger, &as_leaf_b(&leaf, a)) < s.gap.mm - TOLERANCE {
            break;
        }
        reached = a;
    }
    reached
}
