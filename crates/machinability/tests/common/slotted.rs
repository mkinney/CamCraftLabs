//! A disc with four slots in its rim, upright or drafted, for the tests of the Make it page
//! (CamCraftLabs#1357, #1395).
//! Provenance: our own geometry.
#![allow(dead_code)]

use super::shapes::{P, Shape, Z, band, down, up, walls};
use machinability::brep::Brep;

/// The points at the radius `r` from `from` to `to` degrees.
pub fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    let at = |k: usize| {
        (from + (to - from) * k as f64 / 12.0)
            .to_radians()
            .sin_cos()
    };
    (0..=12).map(at).map(|(s, c)| [r * c, r * s]).collect()
}

/// A disc of the radius `low` at the bottom and `r` at the top, 12 mm high, with four slots `wide` and `deep` with a round end at 0,
/// 90, 180 and 270 degrees; each arc of the rim is a face of its own. With `drive`, a square that
/// wide stands on it, its corners at the slots.
pub fn slotted([low_r, r]: [f64; 2], wide: f64, deep: f64, drive: f64) -> Brep {
    let (h, half) = (12.0, wide / 2.0);
    let quarter = |p: P, k: usize| (0..k % 4).fold(p, |[x, y], _| [-y, x]);
    let rim_at = |r: f64, k: usize| {
        let a = (half / r).asin().to_degrees();
        let p = arc(r, a, 90.0 - a);
        p.iter().map(|p| quarter(*p, k)).collect::<Vec<P>>()
    };
    let all = |p: &[P], k: usize| -> Vec<P> { p.iter().map(|p| quarter(*p, k)).collect() };
    let floor = r - deep;
    // The round end from +y to -y, and the square corners beside it.
    let end: Vec<P> = arc(half, 90.0, 270.0)
        .iter()
        .map(|p| [p[0] + floor + half, p[1]])
        .collect();
    let (mid, low, high) = (end[6], [floor, -half], [floor, half]);
    let corner = |k: usize| quarter([drive / 2.0_f64.sqrt(), 0.0], k);
    let mut s = Shape::default();
    let (mut flat, mut hub, mut under) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..4 {
        let (foot, rim) = (rim_at(low_r, k), rim_at(r, k));
        let (from, to) = (quarter(end[0], k), quarter(end[12], k + 1));
        s.round(r, band(&foot, &rim, 0.0, h));
        for (w, at) in [
            ([from, rim[0]], [from, foot[0]]),
            ([rim[12], to], [foot[12], to]),
        ] {
            let (x, y) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let n = [y / x.hypot(y), -x / x.hypot(y), 0.0];
            s.plane(n, band(&at, &w, 0.0, h));
        }
        let round: Vec<P> = all(&end, k).into_iter().rev().collect();
        s.round(half, band(&round, &round, 0.0, h));
        let tail = [to, quarter(low, k + 1), quarter(high, k), from];
        flat.push([&rim[..], &tail].concat());
        under.push([&foot[..], &tail].concat());
        for i in 0..12 {
            let beside = if i < 6 { high } else { low };
            let one = all(&[beside, end[i + 1], end[i]], k);
            flat.push(one.clone());
            under.push(one);
        }
        hub.extend(all(&[mid, high], k));
        hub.push(quarter(low, k + 1));
    }
    let bottom = under.iter().chain([&hub]).map(|p| down(p, 0.0));
    s.plane([0.0, 0.0, -1.0], bottom.collect());
    let mut top: Vec<_> = flat.iter().map(|p| up(p, h)).collect();
    if drive > 0.0 {
        for k in 0..4 {
            let at = |p: P| quarter(p, k);
            top.push(up(&[corner(k), at(low), at(mid), at(high)], h));
            let next = [corner(k), at(high), quarter(low, k + 1), corner(k + 1)];
            top.push(up(&next, h));
        }
        let square: Vec<P> = (0..4).map(corner).collect();
        walls(&mut s, &square, &square, h, h + 8.0);
        s.plane(Z, vec![up(&square, h + 8.0)]);
    } else {
        top.push(up(&hub, h));
    }
    s.plane(Z, top);
    let mut b = s.done();
    let ends = b.faces.iter_mut().filter(|f| f.radius == Some(half));
    for (k, f) in ends.enumerate() {
        let [x, y] = quarter([floor + half, 0.0], k);
        (f.origin, f.concave) = (Some([x, y, 0.0]), Some(true));
    }
    if low_r != r {
        // As the reader writes a cone: with no axis, no origin and no radius.
        for f in b.faces.iter_mut().filter(|f| f.radius == Some(r)) {
            f.kind = "cone".into();
            (f.axis, f.origin, f.radius, f.concave) = (None, None, None, None);
        }
    }
    b
}
