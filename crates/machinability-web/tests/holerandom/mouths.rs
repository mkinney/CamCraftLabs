//! Random parts whose holes have a part that does not come out where another part of them does: a
//! counterbore or a cone from the far side under a sloping top, blind holes beside a chamfer, and
//! holes near the round edge of a bar. Provenance: our own tests on our own parts.

use super::blocks::{both, seen};
use super::{
    Line, Random, Sample, ahead, behind_mouth, clear, ending, least, outline, solve, upright,
};
use crate::holepart::{Bore, End, Piece, Slope, round_edged, sided, sloped};

const SIZES: [f64; 7] = [0.5, 1.0, 1.6, 2.0, 2.5, 3.0, 4.0];

/// The least wall between the bore and the sloping top, in the plane through its axis along the
/// slope. The last piece of the bore comes out at the top when `opens`.
fn under_slope(block: Slope, x: f64, bore: &Bore, opens: bool) -> f64 {
    let lines = both(&outline(bore, true), 0.0);
    let top = |u: f64| [block.top(x + u), u];
    let half = lines.len() / 2;
    // What comes out ends at the top: found by halving along it.
    let cut = |l: &Line| {
        let at = |k: f64| [0, 1].map(|i| l.0[i] + k * (l.1[i] - l.0[i]));
        let k = solve(0.0, 1.0, 0.0, |k| at(k)[0] - top(at(k)[1])[0]);
        Line(l.0, at(k))
    };
    let is_mouth = |i: usize| opens && i % half == half - 1;
    let all = lines.iter().enumerate();
    let mouth: Vec<Line> = all
        .clone()
        .filter(|x| is_mouth(x.0))
        .map(|x| cut(x.1))
        .collect();
    // A piece that is no wider than the narrowest one that comes out is part of the same mouth.
    let far = |u: f64| u.abs();
    let narrow = mouth.iter().flat_map(|l| [far(l.0[1]), far(l.1[1])]);
    let narrow = narrow.fold(if opens { f64::MAX } else { -1.0 }, f64::min);
    let wider = |l: &Line| far(l.0[1]).max(far(l.1[1])) > narrow + 0.01;
    let free = all.filter(|x| !is_mouth(x.0) && wider(x.1)).map(|x| *x.1);
    let free: Vec<Line> = free.collect();
    let rim = [1, 0].map(|i| mouth.get(i).map_or(0.0, |l| l.1[1]));
    let far = (0..=8000).map(|i| -40.0 + 0.01 * f64::from(i));
    let places: Vec<[f64; 2]> = far
        .chain(rim)
        .filter(|u| !opens || *u <= rim[0] || *u >= rim[1])
        .map(top)
        .collect();
    let mut wall = behind_mouth(&free, &mouth, &places);
    // Less than 45 degrees from the hole the top is a side: the end of the part that comes out there
    // has a wall too, where the hole does not go on from it.
    if block.degrees > 45.0 && (half == 1 || lines[half - 2].lean() > 89.0) {
        for l in &mouth {
            let near = places.iter().map(|p| (p[0] - l.0[0]).hypot(p[1] - l.0[1]));
            wall = near.fold(wall, f64::min);
        }
    }
    wall
}

/// The bore stays under the top, all of it but the part that comes out.
fn is_under(block: Slope, x: f64, bore: &Bore, opens: bool) -> bool {
    let lines = both(&outline(bore, true), 0.0);
    let half = lines.len() / 2;
    let mut points = lines.iter().enumerate().flat_map(|(i, l)| {
        let mouth = opens && i % half == half - 1;
        [Some(l.0), (!mouth).then_some(l.1)]
    });
    points.all(|p| p.is_none_or(|p| p[0] < block.top(x + p[1]) - 0.05))
}

pub fn under_a_slope(n: &mut Random) -> Option<Sample> {
    let degrees = if n.one_in(3) {
        n.within(46.5, 58.0)
    } else {
        n.within(3.0, 44.5)
    };
    let (size, x) = ([70.0, 60.0], 35.0);
    let low = n.within(14.0, 20.0);
    let block = Slope { size, low, degrees };
    let r = n.pick(&[1.25, 1.5, 2.0, 2.5, 3.0]);
    let far = 200.0;
    let want = n.wall();
    let wide = r * n.within(1.15, 2.8);
    let cone = if n.one_in(2) { n.within(0.2, 4.0) } else { 0.0 };
    // A countersink at the top with a small angle, so that it comes out in a steep top too.
    let sunk = n.one_in(4).then(|| n.within(0.3, 3.0));
    let end = ending(n, r);
    let kind = n.next() % 5;
    let make = |s: f64| -> Bore {
        let mut wall = match kind {
            // From the bottom: a wider part, then the narrow one through the top.
            0..=2 => vec![[0.0, wide], [s, wide], [s + cone, r]],
            // Blind from the top.
            3 => vec![[8.0, r]],
            // A countersink at the bottom, or nothing.
            _ => vec![[0.0, wide], [cone.max(0.2), r]],
        };
        let over = sunk.map(|deep| block.top(x - r) - deep);
        if let Some(z) = over.filter(|z| *z > wall[wall.len() - 1][0] + 0.1) {
            wall.extend([[z, r], [far, r + (far - z) * 0.25]]);
        } else {
            wall.push([far, r]);
        }
        let end = if kind == 3 { end } else { End::Through };
        Bore { wall, end }
    };
    let mut at = 0.0;
    if kind < 3 {
        at = solve(-50.0, 150.0, -want, |s| {
            let bore = make(s);
            if is_under(block, x, &bore, true) {
                -under_slope(block, x, &bore, true).min(50.0)
            } else {
                0.0
            }
        });
    }
    let hole = make(at);
    let wall = under_slope(block, x, &hole, true);
    if at < 0.0 || !is_under(block, x, &hole, true) || wall < 0.06 {
        return None;
    }
    if kind < 3 && ((wall - want).abs() > 0.02 || at < 1.5) {
        return None;
    }
    let name = format!("{block:?}, {hole:?}");
    let text = sloped(block, [x, 30.0], &hole);
    Some(Sample::of(name, text, wall))
}

/// A bore from the top that ends near the bottom of a part `h` high, or goes on through it with a
/// narrower part.
fn low_bore(n: &mut Random, h: f64) -> Bore {
    let r = n.pick(&[1.25, 1.5, 2.0, 2.5, 3.0, 4.0]);
    if n.one_in(3) {
        let (from, cone) = (
            n.within(1.25, 4.0),
            if n.one_in(2) { n.within(0.2, 2.0) } else { 0.0 },
        );
        let narrow = r * n.within(0.3, 0.85);
        let wall = vec![[0.0, narrow], [from, narrow], [from + cone, r], [h, r]];
        let end = End::Through;
        return Bore { wall, end };
    }
    let end = ending(n, r);
    let tip = n.within(1.25, 4.0);
    let flat = Bore {
        wall: vec![[0.0, r]],
        end,
    };
    let wall = vec![[tip - flat.tip(), r], [h, r]];
    Bore { wall, end }
}

pub fn beside_a_chamfer(n: &mut Random) -> Option<Sample> {
    let h = n.within(12.0, 20.0);
    let hole = low_bore(n, h);
    let (c, lean) = (n.pick(&SIZES), n.pick(&[30.0_f64, 45.0, 60.0]));
    let start = c * lean.to_radians().tan();
    let round = n.one_in(3);
    let start = if round { c } else { start };
    let first = if round {
        Piece::Round {
            to: [0.0, c],
            middle: [c, c],
        }
    } else {
        Piece::Line([0.0, c])
    };
    let pieces = [first, Piece::Line([0.0, h])];
    let name = format!("bottom edge {c} at {lean}, round {round}");
    near_the_edge(n, h, hole, (start, &pieces), &name, |x, hole| {
        let cut = upright([x, 30.0], hole, true);
        sided([x + 30.0, 60.0, h], start, &pieces, &[cut])
    })
}

pub fn near_a_round_edge(n: &mut Random) -> Option<Sample> {
    let (h, r) = (n.within(12.0, 24.0), n.pick(&[20.0, 30.0, 45.0]));
    let from_top = !n.one_in(3);
    let hole = super::bore(n, h, from_top);
    let edge = n.pick(&[1.0, 1.6, 2.5, 3.0, 4.0, 6.0]);
    let pieces = [
        Piece::Line([0.0, h - edge]),
        Piece::Round {
            to: [edge, h],
            middle: [edge, h - edge],
        },
    ];
    let lines = outline(&hole, from_top);
    let want = n.wall();
    let all = |x: f64| seen(0.0, &pieces, h, x);
    let x = solve(0.0, 40.0, want, |x| {
        if clear(&lines, &all(x)) {
            least(&lines, &all(x)).0
        } else {
            0.0
        }
    });
    let (wall, any) = least(&lines, &all(x));
    let mouth = hole.wall.iter().map(|p| p[1]).fold(0.0, f64::max);
    if (wall - want).abs() > 0.01 || any < 0.06 || x + mouth > r {
        return None;
    }
    let wall = wall.min(ahead(&hole, h, from_top));
    let name = format!("bar R{r}, {h:.2} high, edge R{edge}, x {x:.4}, top {from_top}, {hole:?}");
    let text = round_edged(r, h, edge, &[upright([r - x, 0.0], hole, from_top)]);
    Some(Sample::of(name, text, wall))
}

/// Puts the bore from the top beside the outline so that its wall is a random one.
fn near_the_edge(
    n: &mut Random,
    h: f64,
    hole: Bore,
    (start, pieces): (f64, &[Piece]),
    name: &str,
    write: impl Fn(f64, Bore) -> String,
) -> Option<Sample> {
    let lines = outline(&hole, true);
    let want = n.wall();
    let all = |x: f64| seen(start, pieces, h, x);
    let x = solve(0.0, 40.0, want, |x| {
        if clear(&lines, &all(x)) {
            least(&lines, &all(x)).0
        } else {
            0.0
        }
    });
    let (wall, any) = least(&lines, &all(x));
    if (wall - want).abs() > 0.01 || any < 0.06 {
        return None;
    }
    let wall = wall.min(ahead(&hole, h, true));
    let name = format!("{name}, {h:.2} high, x {x:.4}, {hole:?}");
    let text = write(x, hole);
    Some(Sample::of(name, text, wall))
}
