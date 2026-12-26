//! Bent strips built in the tests (CamCraftLabs#1335): flat legs and round bends one after the
//! other, as B-rep facts with a mesh. All sizes in mm; the bends run along Z.
//! Provenance: our own geometry, with the helpers of `shapes.rs`.
#![allow(dead_code)]

use crate::shapes::{P, Shape, Z, band, down, up};
use machinability::brep::Brep;

/// A piece of the strip.
#[derive(Clone, Copy)]
pub enum Part {
    /// A flat leg of this length.
    Flat(f64),
    /// A bend by this angle in degrees, to the left when it is more than 0, and its inside radius.
    Bend(f64, f64),
}
pub use Part::{Bend, Flat};

/// What a round face gets when the shape is done: its number, a point on its axis, its radius,
/// whether it is hollow, and its area.
type Round = (usize, P, f64, bool, f64);

/// The point `by` to the left of `p` for someone who looks along `turn` degrees.
fn beside(p: P, turn: f64, by: f64) -> P {
    let (s, c) = turn.to_radians().sin_cos();
    [p[0] - s * by, p[1] + c * by]
}

/// The strip `t` thick and `wide` along Z. A `closed` one ends where it starts: no end faces.
pub fn strip(parts: &[Part], t: f64, wide: f64, closed: bool) -> Brep {
    let (mut left, mut turn) = ([0.0, 0.0], 0.0_f64);
    let mut shape = Shape::default();
    let (mut count, mut rounds): (usize, Vec<Round>) = (0, Vec::new());
    // The quads between the two skins, for the two long cut edges.
    let mut cells: Vec<Vec<P>> = Vec::new();
    for part in parts {
        // The points of the left skin, each with the heading there.
        let line: Vec<(P, f64)> = match *part {
            Flat(l) => vec![(left, turn), (beside(left, turn - 90.0, l), turn)],
            Bend(angle, r) => {
                // From the left skin to the axis: over the inside radius, or over the sheet too.
                let away = if angle > 0.0 { r } else { -(r + t) };
                let axis = beside(left, turn, away);
                for (skin, radius) in [(0, away.abs()), (1, (away + t).abs())] {
                    let area = radius * angle.abs().to_radians() * wide;
                    rounds.push((count + skin, axis, radius, radius < r + t / 2.0, area));
                }
                let n = (angle.abs() / 2.5).ceil();
                let at = |i: usize| {
                    let turn = turn + angle * i as f64 / n;
                    (beside(axis, turn, -away), turn)
                };
                (0..=n as usize).map(at).collect()
            }
        };
        let skin = |by: f64| -> Vec<P> { line.iter().map(|q| beside(q.0, q.1, by)).collect() };
        let (l, r) = (skin(0.0), skin(-t));
        let back: Vec<P> = l.iter().rev().copied().collect();
        for (points, by) in [(&back, 1.0), (&r, -1.0)] {
            let quads = band(points, points, 0.0, wide);
            let n = beside([0.0, 0.0], turn, by);
            match part {
                Flat(_) => shape.plane([n[0], n[1], 0.0], quads),
                Bend(..) => shape.round(1.0, quads),
            }
            count += 1;
        }
        let pairs = l.windows(2).zip(r.windows(2));
        cells.extend(pairs.map(|(l, r)| vec![r[0], r[1], l[1], l[0]]));
        (left, turn) = line[line.len() - 1];
    }
    let below = cells.iter().map(|c| down(c, 0.0)).collect();
    shape.plane(Z, cells.iter().map(|c| up(c, wide)).collect());
    shape.plane([0.0, 0.0, -1.0], below);
    if !closed {
        let end = beside([0.0, 0.0], turn - 90.0, 1.0);
        let first = [[0.0, 0.0], [0.0, -t]];
        let last = [beside(left, turn, -t), left];
        shape.plane([-1.0, 0.0, 0.0], band(&first, &first, 0.0, wide));
        shape.plane([end[0], end[1], 0.0], band(&last, &last, 0.0, wide));
    }
    let mut b = shape.done();
    for (id, axis, radius, hollow, area) in rounds {
        let f = &mut b.faces[id];
        f.origin = Some([axis[0], axis[1], 0.0]);
        (f.radius, f.concave, f.area) = (Some(radius), Some(hollow), area);
    }
    b
}
