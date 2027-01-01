//! Random blocks and bars with a drilling square to a counterbored, stepped or blind bore: it comes
//! out in the wall of the bore, goes on through it, or passes under its end or beside it. Where the
//! two meet there is no wall; what the bore has on the way from there to its mouth (a step, a cone, a
//! wider part) hangs over the drilling, with a wall between them. What lies the other way has the
//! open of the bore in front of it. Provenance: our own tests on our own parts.

use super::{LIMIT, Line, Random, Sample, ahead, ending, outline, solve};
use crate::holepart::{Bore, Crossed, End, crossed};

/// Every other wall of the part is thicker than this: one finding, or none.
const CLEAR: f64 = 1.3 * LIMIT;

/// The way from the drilling, its axis at the height `z` and `off` beside that of the bore, to a piece
/// of the bore.
fn way(l: &Line, z: f64, off: f64, r: f64) -> f64 {
    let far = (0..=400).map(|i| {
        let k = f64::from(i) / 400.0;
        let at = |j: usize| l.0[j] + k * (l.1[j] - l.0[j]);
        (at(0) - z).hypot((off.abs() - at(1)).max(0.0))
    });
    far.fold(f64::MAX, f64::min) - r
}

/// A bore in depths from its far end (0 is the other face of the part) to its mouth at `h`.
fn stepped(n: &mut Random, h: f64) -> Bore {
    let r = n.pick(&[2.5, 3.0, 4.0, 5.0, 6.0]);
    let blind = n.one_in(2);
    let end = if blind { ending(n, r) } else { End::Through };
    let from = if blind { n.within(9.0, 12.0) } else { 0.0 };
    let mut wall = vec![[from, r]];
    // Without a step the bore has to be blind: else it is a plain hole.
    if !blind || !n.one_in(3) {
        let (at, wide) = (n.within(0.6, 0.75) * h, r * n.within(1.15, 2.2));
        let cone = if n.one_in(2) { n.within(0.3, 3.0) } else { 0.0 };
        wall.extend([[at, r], [at + cone, wide]]);
        wall.push([h, wide]);
    } else {
        wall.push([h, r]);
    }
    Bore { wall, end }
}

/// The piece of the wall that the drilling is to meet.
fn piece(n: &mut Random, bore: &Bore) -> Option<usize> {
    let last = bore.wall.len() - 2;
    let blind = bore.end != End::Through;
    match n.next() % 5 {
        0 | 1 => Some(0),
        2 => Some(last),
        _ if blind => None,
        _ => Some(0),
    }
}

pub fn drilled_across(n: &mut Random) -> Option<Sample> {
    let h = n.within(26.0, 36.0);
    let bore = stepped(n, h);
    let k = piece(n, &bore);
    let r = n.pick(&[1.0, 1.5, 2.0, 2.5, 3.0, 4.0]);
    let sign = if n.one_in(2) { 1.0 } else { -1.0 };
    let want = n.wall();
    // Depths count from the far face; heights follow from the way that the bore looks.
    let lines = outline(&bore, true);
    let ends = lines.len() - (bore.wall.len() - 1);
    let (off, t) = if let Some(k) = k {
        let room = bore.wall[k][1] - r - 0.15;
        if room < 0.0 {
            return None;
        }
        let off = sign * n.within(0.0, room);
        // Under the end of this piece, or anywhere along it.
        let top = bore.wall[k + 1][0];
        let t = if n.one_in(5) {
            n.within(bore.wall[k][0], top)
        } else {
            top - want - r
        };
        if t - r < bore.wall[k][0] + 0.2 || t + r > top - 0.1 {
            return None;
        }
        (off, t)
    } else if n.one_in(3) {
        // Beside the bore, somewhere along it.
        let wide = bore.wall[n.pick(&[0, bore.wall.len() - 1])][1];
        (sign * (wide + r + want), n.within(r + 2.0, h - r - 2.0))
    } else {
        // Under its end.
        let off = sign * n.within(0.0, bore.wall[0][1] + r + 0.5);
        let near = |t: f64| lines.iter().map(|l| way(l, t, off, r)).fold(50.0, f64::min);
        (off, -solve(-bore.wall[0][0], 20.0, want, |t| near(-t)))
    };
    let over = k.map_or(0, |k| ends + k + 1);
    let to_bore = lines[over..].iter().map(|l| way(l, t, off, r));
    let to_bore = to_bore.fold(f64::MAX, f64::min);
    let bar = n.one_in(2).then(|| n.within(16.0, 32.0));
    let at = bar.map_or([30.0, 24.0], |b| [0.0, sign * n.within(0.0, 0.2) * b]);
    let widest = bore.wall.iter().map(|p| p[1]).fold(0.0, f64::max);
    let mut walls = vec![to_bore, t - r, h - t - r, ahead(&bore, h, true)];
    if bore.end != End::Through {
        walls.push(bore.tip());
    }
    if let Some(bar) = bar {
        // Where the skin leans less than that from the drilling it is a side.
        if (at[1] + off).abs() + r > 0.6 * bar {
            return None;
        }
        walls.push(bar - at[1].abs() - widest);
    } else {
        walls.push(24.0 - off.abs() - r);
    }
    walls.sort_by(f64::total_cmp);
    if walls[0] < 0.06 || walls[1] < CLEAR && walls[0] < LIMIT + 0.05 {
        return None;
    }
    let from_top = !n.one_in(3);
    let z = if from_top { t } else { h - t };
    let bore = if from_top {
        bore
    } else {
        // From the bottom the depths are heights times -1, with the mouth at 0.
        let wall = bore.wall.iter().map(|p| [p[0] - h, p[1]]).collect();
        Bore { wall, ..bore }
    };
    let part = Crossed {
        size: [60.0, 48.0, h],
        bar,
        at,
        bore,
        from_top,
        r,
        z,
        off,
        piece: k,
        through: k.is_some() && n.one_in(2),
    };
    let (name, text) = (format!("{part:?}"), crossed(&part));
    let wall = walls[0];
    Some(Sample::of(name, text, wall))
}
