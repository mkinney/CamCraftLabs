//! Random blocks with a hole beside a side of any outline, bosses and pockets with drafted walls and
//! round corners, and two holes beside each other. Provenance: our own tests on our own parts.

use super::{Beside, Line, Random, Sample, ahead, bore, clear, least, outline, solve, upright};
use crate::holepart::{Bore, Drafted, Outside, Piece, drafted, part, sided};

const SIZES: [f64; 10] = [0.3, 0.5, 1.0, 1.6, 2.0, 2.5, 3.0, 4.0, 6.0, 8.0];

fn tan(degrees: f64) -> f64 {
    degrees.to_radians().tan()
}

/// The side of a block `h` high, from the bottom up: where it starts, and its pieces.
fn side(n: &mut Random, h: f64) -> (f64, Vec<Piece>, String) {
    let mut line: Vec<[f64; 2]> = vec![[10.0, 0.0]];
    let kind = n.next() % 6;
    let mut name = match kind {
        0 => {
            line.push([10.0, h]);
            "upright".to_string()
        }
        1 => {
            // The whole side leans, over the hole or away from it.
            let lean = n.within(3.0, if h < 12.0 { 73.0 } else { 45.0 });
            let over = if n.one_in(3) { -1.0 } else { 1.0 } * h * tan(lean);
            line.push([10.0 + over, h]);
            format!("lean {lean:.1} {}", if over > 0.0 { "in" } else { "out" })
        }
        2 | 3 => {
            // The upper part leans: draft, or a large or small chamfer.
            let lean = n.pick(&[3.0, 5.0, 8.0, 10.0, 15.0, 20.0, 30.0, 45.0, 60.0]);
            let deep = n.pick(&SIZES).min(0.8 * h);
            line.extend([[10.0, h - deep], [10.0 + deep * tan(lean), h]]);
            format!("upper {deep:.1} leans {lean}")
        }
        4 => {
            // A step in or out.
            let (at, by) = (h * n.within(0.2, 0.8), n.within(0.3, 6.0));
            let by = if n.one_in(3) { -by } else { by };
            line.extend([[10.0, at], [10.0 + by, at], [10.0 + by, h]]);
            format!("step {by:.2} at {at:.2}")
        }
        _ => {
            let (lean, deep) = (n.within(2.0, 12.0), h * n.within(0.3, 0.7));
            line.extend([[10.0, h - deep], [10.0 + deep * tan(lean), h]]);
            format!("draft {lean:.1} upper {deep:.2}")
        }
    };
    let mut pieces: Vec<Piece> = line[1..].iter().map(|p| Piece::Line(*p)).collect();
    let up = |line: &[[f64; 2]]| {
        let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
        (b[1] - a[1], (b[0] - a[0]).abs())
    };
    // The top edge of an upright last piece gets a round or a chamfer.
    let (deep, wide) = up(&line);
    if kind != 2 && kind != 3 && n.one_in(2) {
        let c = n.pick(&SIZES);
        let last = line[line.len() - 1];
        if c < 0.8 * deep && wide < 1e-9 {
            pieces.pop();
            if n.one_in(2) {
                pieces.push(Piece::Line([last[0], h - c]));
                pieces.push(Piece::Round {
                    to: [last[0] + c, h],
                    middle: [last[0] + c, h - c],
                });
                name += &format!(", round {c}");
            } else {
                let lean = n.pick(&[30.0, 45.0, 60.0]);
                pieces.push(Piece::Line([last[0], h - c]));
                pieces.push(Piece::Line([last[0] + c * tan(lean), h]));
                name += &format!(", chamfer {c} at {lean}");
            }
        }
    }
    (10.0, pieces, name)
}

/// The side as seen from an axis at `x`, with the top and the bottom of the part at its ends.
pub fn seen(start: f64, pieces: &[Piece], h: f64, x: f64) -> Vec<Beside> {
    let mut at = [start, 0.0];
    let turn = |p: [f64; 2]| [p[1], x - p[0]];
    let mut out = vec![Beside::end([0.0, x - start - 200.0], turn(at))];
    for p in pieces {
        let to = p.to();
        out.push(match p {
            Piece::Line(_) => Beside::line(turn(at), turn(to)),
            Piece::Round { middle: m, .. } => {
                let r = (at[0] - m[0]).hypot(at[1] - m[1]);
                let [a, b] = [at, to].map(|p| (p[1] - m[1]).atan2(m[0] - p[0]));
                let point = |i: usize| {
                    let w = a + (b - a) * i as f64 / 200.0;
                    turn([m[0] - r * w.cos(), m[1] + r * w.sin()])
                };
                let lines = (0..200).map(|i| Line(point(i), point(i + 1)));
                Beside {
                    lines: lines.collect(),
                    counts: true,
                }
            }
        });
        at = to;
    }
    out.push(Beside::end([h, x - at[0]], [h, x - at[0] - 200.0]));
    out
}

pub fn beside_a_side(n: &mut Random) -> Option<Sample> {
    let h = n.within(6.0, 24.0);
    let (start, pieces, name) = side(n, h);
    let from_top = !n.one_in(3);
    let hole = bore(n, h, from_top);
    let lines = outline(&hole, from_top);
    let want = n.wall();
    let widest = pieces.iter().map(|p| p.to()[0]).fold(start, f64::max);
    let x = solve(widest - 100.0, widest + 60.0, want, |x| {
        let all = seen(start, &pieces, h, x);
        if clear(&lines, &all) {
            least(&lines, &all).0
        } else {
            0.0
        }
    });
    let (wall, any) = least(&lines, &seen(start, &pieces, h, x));
    // The block is 40 mm wide: a larger mouth comes near its other sides.
    let mouth = hole.wall.iter().map(|p| p[1]).fold(0.0, f64::max);
    if (wall - want).abs() > 0.01 || any < 0.06 || mouth > 17.0 {
        return None;
    }
    let wall = wall.min(ahead(&hole, h, from_top));
    let name = format!("side {name}, h {h:.2}, x {x:.4}, top {from_top}, {hole:?}");
    let size = [x + 30.0, 40.0, h];
    let cut = upright([x, 20.0], hole, from_top);
    let text = sided(size, start, &pieces, &[cut]);
    Some(Sample::of(name, text, wall))
}

pub fn drafted_shape(n: &mut Random) -> Option<Sample> {
    let boss = n.one_in(2);
    let (draft, deep) = (
        n.pick(&[0.0, 2.0, 3.0, 5.0, 7.0, 10.0, 15.0, 20.0, 25.0]),
        n.within(1.5, 14.0),
    );
    let corner = n.within(1.5, 8.0);
    let more = deep * tan(draft);
    let h = if boss { 8.0 + deep } else { deep + 6.0 };
    let from = h - deep;
    let chamfer = if n.one_in(3) { n.pick(&SIZES) } else { 0.0 };
    let chamfer = if chamfer < 0.6 * deep && (!boss || chamfer < corner - 0.5) {
        chamfer
    } else {
        0.0
    };
    // How much wider the shape is at each height, from the bottom up.
    let mut levels = if boss {
        vec![[from, more], [h, 0.0]]
    } else {
        vec![[from, 0.0], [h, more]]
    };
    if chamfer > 0.0 {
        let z = h - chamfer;
        let level = levels[0][1] + (levels[1][1] - levels[0][1]) * (z - from) / deep;
        let last = if boss {
            level - chamfer
        } else {
            level + chamfer
        };
        levels = vec![levels[0], [z, level], [h, last]];
    }
    let hole = bore(n, h, true);
    let lines = outline(&hole, true);
    let half = [22.0, 18.0];
    let round = n.one_in(2);
    // The corner at +x +y of a boss, or of a pocket seen from outside: `far` from its middle.
    let turn = n.within(0.1, 1.45);
    let seen = |far: f64| {
        let side = |l: &[f64; 2]| {
            let r = corner + l[1];
            [l[0], if boss { r - far } else { far - r }]
        };
        let p: Vec<[f64; 2]> = levels.iter().map(side).collect();
        let last = p[p.len() - 1];
        let mut all = vec![Beside::line([p[0][0], p[0][1] + 100.0], p[0])];
        all.extend(p.windows(2).map(|w| Beside::line(w[0], w[1])));
        all.push(Beside::end(last, [h, last[1] - 100.0]));
        all
    };
    let want = n.wall();
    let sign = if boss { -1.0 } else { 1.0 };
    let found = solve(-60.0, 60.0, want, |x| {
        let all = seen(sign * x);
        if clear(&lines, &all) {
            least(&lines, &all).0
        } else {
            0.0
        }
    });
    let far = sign * found;
    let (wall, any) = least(&lines, &seen(far));
    // In a round corner the hole lies on the ray from its middle; beside a side anywhere.
    let inside = if boss {
        !round || far > 0.05
    } else {
        far > 0.0
    };
    let clear_of_others = !boss || far > -12.0;
    if (wall - want).abs() > 0.01 || any < 0.06 || !inside || !clear_of_others {
        return None;
    }
    let wall = wall.min(ahead(&hole, h, true));
    let middle = [60.0, 50.0];
    let c = [middle[0] + half[0] - corner, middle[1] + half[1] - corner];
    let at = if round {
        [c[0] + far * turn.cos(), c[1] + far * turn.sin()]
    } else {
        [c[0] + far, middle[1]]
    };
    let shape = Drafted {
        middle,
        half,
        corner,
        levels,
        boss,
    };
    let name = format!("{shape:?}, round {round}, at {at:.4?}, {hole:?}");
    let size = [150.0, 130.0, if boss { from } else { h }];
    let text = drafted(size, &shape, &[upright(at, hole, true)]);
    Some(Sample::of(name, text, wall))
}

/// Both sides of a hole in the plane of two axes, `x` along it.
pub fn both(lines: &[Line], x: f64) -> Vec<Line> {
    let one = |s: f64| {
        let at = move |p: [f64; 2]| [p[0], x + s * p[1]];
        lines.iter().map(move |l| Line(at(l.0), at(l.1)))
    };
    one(1.0).chain(one(-1.0)).collect()
}

pub fn two_holes(n: &mut Random) -> Option<Sample> {
    let h = n.within(8.0, 24.0);
    let tops = [true, n.one_in(2)];
    let bores: [Bore; 2] = tops.map(|top| bore(n, h, top));
    let lines = [0, 1].map(|i| outline(&bores[i], tops[i]));
    let gap = |e: f64| {
        let (a, b) = (both(&lines[0], 0.0), both(&lines[1], e));
        let meets = lines[0].iter().any(|p| {
            lines[1].iter().any(|q| {
                let ([a, b], [c, d]) = (p.heights(), q.heights());
                let (lo, hi) = (a.max(c), b.min(d));
                let deep = p.deep() > 1e-9 && q.deep() > 1e-9;
                deep && lo <= hi && [lo, hi].iter().any(|z| p.at(*z) + q.at(*z) >= e)
            })
        });
        if meets {
            return 0.0;
        }
        let all = a.iter().flat_map(|p| b.iter().map(move |q| p.apart(q)));
        all.fold(f64::MAX, f64::min)
    };
    let want = n.wall();
    let e = solve(0.6, 40.0, want, gap);
    let wall = gap(e);
    if (wall - want).abs() > 0.01 {
        return None;
    }
    let tips = [0, 1].map(|i| ahead(&bores[i], h, tops[i]));
    let wall = wall.min(tips[0]).min(tips[1]);
    let name = format!("pair {e:.4} apart, h {h:.2}, tops {tops:?}, {bores:?}");
    let size = [e + 50.0, 50.0, h];
    let [a, b] = bores;
    let cuts = [
        upright([25.0, 25.0], a, tops[0]),
        upright([25.0 + e, 25.0], b, tops[1]),
    ];
    let text = part(Outside::Block { size, lean: 0.0 }, &cuts);
    Some(Sample::of(name, text, wall))
}
