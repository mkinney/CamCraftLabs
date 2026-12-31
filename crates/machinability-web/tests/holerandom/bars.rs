//! Random round bars with a blind bore square to their axis: the wall between the bore and the skin.
//! At the mouth each such bore is thin; the wall is where the bore is square to the skin, at y = 0,
//! or at its end when it stops before that, and what is left ahead of its end.
//! Provenance: our own tests on our own parts.

use super::{Random, Sample, ending};
use crate::holepart::{Bore, Cut, End, part};
use crate::holerate::bar;

/// A face that leans more than this from the bore (sine) is where it comes in, no wall.
const MOUTH: f64 = 0.70;

/// The outline of the bore as points (t, radius) from its tip outwards; t is -y.
fn points(bore: &Bore) -> Vec<[f64; 2]> {
    let ([t, r], tip) = (bore.wall[0], bore.tip());
    let turned = |from: f64, q: f64| {
        (0..32).map(move |i| {
            let a = f64::from(i) / 32.0 * std::f64::consts::FRAC_PI_2;
            [t - q * a.cos(), from + q * a.sin()]
        })
    };
    let mut out: Vec<[f64; 2]> = Vec::new();
    match bore.end {
        End::Ball => out.extend(turned(0.0, r)),
        End::Round(q) => {
            out.push([tip, 0.0]);
            out.extend(turned(r - q, q));
        }
        _ => out.push([tip, 0.0]),
    }
    out.extend(&bore.wall);
    out
}

/// The least wall; `None` when a wall is so near to the edge of what counts that rounding decides.
fn least(bar: f64, off: f64, bore: &Bore) -> Option<f64> {
    let all = points(bore);
    let web = |p: [f64; 2]| bar - (off + p[1]).hypot(p[0]);
    let slope = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]).atan2(b[0] - a[0]);
    let mut wall = f64::MAX;
    let mut count = |p: [f64; 2]| -> Option<()> {
        let lean = p[0] / (off + p[1]).hypot(p[0]);
        if (lean - MOUTH).abs() < 0.03 && web(p) < 1.6 {
            return None;
        }
        if lean < MOUTH {
            wall = wall.min(web(p));
        }
        Some(())
    };
    for (i, w) in all.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        // The end of a piece counts when the bore gets narrower there: its end, a step.
        if i == 0 || slope(all[i - 1], a) > slope(a, b) + 1e-6 {
            count(a)?;
        }
        // The thickest place inside the piece, by thirds.
        let at = |k: f64| [a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])];
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..80 {
            let (x, y) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if web(at(x)) < web(at(y)) {
                lo = x;
            } else {
                hi = y;
            }
        }
        if lo > 1e-6 && lo < 1.0 - 1e-6 {
            count(at(lo))?;
        }
    }
    Some(wall)
}

pub fn cross_bore(n: &mut Random) -> Option<Sample> {
    let r = n.pick(&[8.0, 12.0, 15.0, 20.0, 30.0]);
    let hole = n.pick(&[1.0, 1.5, 2.0, 3.0, 4.0]);
    let end = ending(n, hole);
    let off = if n.one_in(5) {
        n.within(0.0, r - hole)
    } else {
        r - hole - n.wall()
    };
    if off < 0.0 {
        return None;
    }
    // Where the far side of the bore comes out of the bar.
    let out = (r * r - (off + hole) * (off + hole)).sqrt();
    let from = n.within(-0.95 * out, 0.95 * out);
    let room = out - from;
    let mut wall = vec![[from, hole]];
    match n.within(0.0, 4.0) as u8 {
        0 => {
            let wide = hole * n.within(1.05, 1.5);
            let at = from + n.within(0.2, 0.7) * room;
            let cone = if n.one_in(2) {
                n.within(0.05, 0.15) * room
            } else {
                0.0
            };
            wall.extend([[at - cone, hole], [at, wide], [r, wide]]);
        }
        1 => {
            let at = from + n.within(0.6, 0.97) * room;
            wall.extend([[at, hole], [r, hole + (r - at)]]);
        }
        _ => wall.push([r, hole]),
    }
    let bore = Bore { wall, end };
    // The bore stays in the bar as far as its wall counts at all.
    let steps = points(&bore);
    let last = steps.len() - 1;
    let inside = |p: &[f64; 2]| (off + p[1]).hypot(p[0]) < r - 0.06;
    if !steps[..last].iter().all(inside) {
        return None;
    }
    let wall = least(r, off, &bore)?;
    if wall < 0.06 {
        return None;
    }
    let name = format!("bar R{r}, off {off:.4}, {bore:?}");
    let cut = Cut::CrossBore { off, z: 40.0, bore };
    let text = part(bar(r, 80.0), &[cut]);
    Some(Sample::of(name, text, wall))
}
