//! Random blocks with two upright holes whose mouths have a round, or a cone of 60 to 160 degrees, or
//! are plain: from the same face, where the land between the two rims is often the least wall, or from
//! both. Provenance: our own tests on our own parts; plane geometry.

use super::floors::Turned;
use super::{LIMIT, Line, Random, Sample, ending, outline, solve};
use crate::holepart::{Bore, Cut, End, Outside, part};

/// A wall this near the limit is told or not by rounding.
const NEAR: f64 = 5e-3;

/// The straight pieces of a round: they are off by q (1 - cos(90 / 64 degrees)), 0.0012 mm at R4.
const PIECES: u32 = 32;

/// The whole angle of a cone at a mouth (degrees).
pub fn cone(n: &mut Random) -> f64 {
    if n.one_in(3) {
        n.pick(&[60.0, 82.0, 90.0, 100.0, 120.0, 140.0, 150.0, 160.0])
    } else {
        n.within(60.0, 160.0)
    }
}

/// The outline of a bore with a round `q` at its mouth, or none (0).
pub fn with_round(bore: &Bore, q: f64, from_top: bool) -> Vec<Line> {
    let mut lines = outline(bore, from_top);
    if q > 0.0 {
        let [t, r] = bore.wall[bore.wall.len() - 1];
        let point = |i: u32| {
            let a = f64::from(i) / f64::from(PIECES) * std::f64::consts::FRAC_PI_2;
            let (t, r) = (t + q * a.sin(), r + q * (1.0 - a.cos()));
            [if from_top { t } else { -t }, r]
        };
        lines.extend((0..PIECES).map(|i| Line(point(i), point(i + 1))));
    }
    lines
}

/// A hole into a block `h` high, and the radius of the round at its mouth.
fn hole(n: &mut Random, h: f64, from_top: bool) -> (Bore, f64) {
    let r = n.pick(&[1.0, 1.5, 2.0, 2.5, 3.0, 4.0]);
    let [low, up] = if from_top { [0.0, h] } else { [-h, 0.0] };
    let (from, end) = if n.one_in(2) {
        (low, End::Through)
    } else {
        // Its deepest point stays 2 mm and more over the other face.
        (up - n.within(0.3, 0.55) * h, ending(n, r))
    };
    let mut wall = vec![[from, r]];
    let mut q = 0.0;
    match n.next() % 5 {
        0 | 1 => {
            q = n.within(0.3, 4.0);
            wall.push([up - q, r]);
        }
        2 | 3 => {
            let wide = n.within(0.3, 3.0);
            let deep = wide / (cone(n) / 2.0).to_radians().tan();
            wall.extend([[up - deep, r], [up, r + wide]]);
        }
        _ => wall.push([up, r]),
    }
    (Bore { wall, end }, q)
}

pub fn two_mouths(n: &mut Random) -> Option<Sample> {
    let h = n.within(18.0, 26.0);
    let tops = [true, !n.one_in(4)];
    let holes = tops.map(|top| hole(n, h, top));
    let turned = |i: usize, x: f64| Turned {
        at: [x, 30.0],
        lines: with_round(&holes[i].0, holes[i].1, tops[i]),
    };
    let gap = |e: f64| {
        let (a, b) = (turned(0, 0.0), turned(1, e));
        if a.meets(&b) { 0.0 } else { a.from(&b) }
    };
    let want = n.wall();
    let e = solve(0.6, 40.0, want, gap);
    let wall = gap(e);
    if (wall - want).abs() > 0.01 || (wall - LIMIT).abs() < NEAR {
        return None;
    }
    let cut = |i: usize, x: f64| {
        let (bore, round) = holes[i].clone();
        let (at, from_top) = ([x, 30.0], tops[i]);
        Cut::Rounded {
            at,
            bore,
            round,
            from_top,
        }
    };
    let size = [e + 60.0, 60.0, h];
    let cuts = [cut(0, 30.0), cut(1, 30.0 + e)];
    let text = part(Outside::Block { size, lean: 0.0 }, &cuts);
    let name = format!("{e:.4} apart, h {h:.2}, tops {tops:?}, {holes:?}");
    Some(Sample::of(name, text, wall))
}
