//! Random parts with holes, and the least wall of each from its numbers alone: no code of the check
//! is used here. A hole and what is beside it are two outlines in one plane through the axis of the
//! hole; the wall is the least distance between them, or the way square to a leaning side that ends
//! at the same flat face as the hole.
//! Provenance: our own tests; plane geometry; splitmix64 (public domain) for the random numbers.

pub mod bars;
pub mod blocks;
pub mod crossings;
pub mod floors;
pub mod lands;
pub mod mouths;

use crate::holepart::{Bore, Cut, End};

/// The limit of the default settings (mm).
pub const LIMIT: f64 = 1.0;
/// The largest edge break: no more than this along the hole and across it (mm).
const BREAK: f64 = 2.5;
/// An edge break leans at least this much from the hole (degrees; a chamfer of 30 does).
const LEANS: f64 = 29.0;

pub struct Random(pub u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn one_in(&mut self, n: u64) -> bool {
        self.next().is_multiple_of(n)
    }

    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() % of.len() as u64) as usize]
    }

    /// A wall to make: most of them near the limit or under it.
    pub fn wall(&mut self) -> f64 {
        match self.next() % 4 {
            0 => self.within(0.12, 0.6),
            1 => self.within(0.5, 0.98),
            2 => self.within(1.02, 1.6),
            _ => self.within(1.2, 3.0),
        }
    }
}

/// One random part.
pub struct Sample {
    pub name: String,
    pub text: String,
    /// Its least wall.
    pub wall: f64,
    /// Every thin wall that a finding has to tell, the thinnest first, when they are all known.
    pub all: Option<Vec<f64>>,
}

impl Sample {
    fn of(name: String, text: String, wall: f64) -> Sample {
        let all = None;
        Sample {
            name,
            text,
            wall,
            all,
        }
    }
}

/// A straight piece of an outline between two points (height, distance from the axis of the hole).
#[derive(Clone, Copy, Debug)]
pub struct Line(pub [f64; 2], pub [f64; 2]);

impl Line {
    fn deep(&self) -> f64 {
        (self.1[0] - self.0[0]).abs()
    }

    fn wide(&self) -> f64 {
        (self.1[1] - self.0[1]).abs()
    }

    /// Degrees from the hole: 0 along it, 90 for a flat top.
    fn lean(&self) -> f64 {
        self.wide().atan2(self.deep()).to_degrees()
    }

    fn at(&self, z: f64) -> f64 {
        let k = (z - self.0[0]) / (self.1[0] - self.0[0]);
        self.0[1] + k * (self.1[1] - self.0[1])
    }

    fn heights(&self) -> [f64; 2] {
        let (a, b) = (self.0[0], self.1[0]);
        [a.min(b), a.max(b)]
    }

    fn from(&self, p: [f64; 2]) -> f64 {
        let d = [self.1[0] - self.0[0], self.1[1] - self.0[1]];
        let e = [p[0] - self.0[0], p[1] - self.0[1]];
        let k = (e[0] * d[0] + e[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-18);
        let k = k.clamp(0.0, 1.0);
        (e[0] - k * d[0]).hypot(e[1] - k * d[1])
    }

    /// The least distance of two pieces that do not cross.
    fn apart(&self, o: &Line) -> f64 {
        let one = self.from(o.0).min(self.from(o.1));
        one.min(o.from(self.0)).min(o.from(self.1))
    }
}

/// A piece of what is beside the hole: a line, or a round given by short lines. The material is on
/// its side of the hole, and the pieces follow each other upwards.
#[derive(Clone, Debug)]
pub struct Beside {
    pub lines: Vec<Line>,
    /// It is measured. The top and the bottom of the part are not: a hole ends there.
    pub counts: bool,
}

impl Beside {
    pub fn line(a: [f64; 2], b: [f64; 2]) -> Beside {
        Beside {
            lines: vec![Line(a, b)],
            counts: true,
        }
    }

    pub fn end(a: [f64; 2], b: [f64; 2]) -> Beside {
        Beside {
            counts: false,
            ..Beside::line(a, b)
        }
    }

    fn whole(&self) -> Line {
        Line(self.lines[0].0, self.lines[self.lines.len() - 1].1)
    }
}

/// The outline of a bore, as (height, radius) lines from its tip to its mouth.
pub fn outline(bore: &Bore, from_top: bool) -> Vec<Line> {
    let z = |t: f64| if from_top { t } else { -t };
    let mut points: Vec<[f64; 2]> = Vec::new();
    let ([t, r], tip) = (bore.wall[0], bore.tip());
    let turned = |from: f64, q: f64| {
        (0..32).map(move |i| {
            let a = f64::from(i) / 32.0 * std::f64::consts::FRAC_PI_2;
            [t - q * a.cos(), from + q * a.sin()]
        })
    };
    match bore.end {
        End::Through => {}
        End::Flat | End::Point(_) => points.push([tip, 0.0]),
        End::Ball => points.extend(turned(0.0, r)),
        End::Round(q) => {
            points.push([tip, 0.0]);
            points.extend(turned(r - q, q));
        }
    }
    points.extend(&bore.wall);
    let line = |w: &[[f64; 2]]| Line([z(w[0][0]), w[0][1]], [z(w[1][0]), w[1][1]]);
    points.windows(2).map(line).collect()
}

/// The piece `i` takes the edge off between a flat face and the side next to it: it is small, it
/// leans as a chamfer does, both edges bulge out, and beside the hole the side goes on for at least
/// as much again. It gives the height of that flat face.
fn breaks_edge(all: &[Beside], i: usize, hole: [f64; 2]) -> Option<f64> {
    let me = all[i].whole();
    let small = me.deep() <= BREAK + 1e-6 && me.wide() <= BREAK + 1e-6 && me.deep() > 1e-6;
    if !small || me.lean() < LEANS || me.lean() > 89.0 || i == 0 || i + 1 == all.len() {
        return None;
    }
    let (below, above) = (all[i - 1].whole(), all[i + 1].whole());
    // Upwards along the outline the material is on the right: an edge bulges out on a right turn.
    let turn = |a: &Line, b: &Line| {
        let (p, q) = (
            [a.1[0] - a.0[0], a.1[1] - a.0[1]],
            [b.1[0] - b.0[0], b.1[1] - b.0[1]],
        );
        p[0] * q[1] - p[1] * q[0]
    };
    // Outlines hold (height, distance to the side), which grows away from the material.
    if turn(&below, &me) > 0.0 || turn(&me, &above) > 0.0 {
        return None;
    }
    let ways = [(below, above, me.1[0]), (above, below, me.0[0])];
    let found = ways.iter().find(|(side, flat, _)| {
        let [a, b] = side.heights();
        let shared = b.min(hole[1]) - a.max(hole[0]);
        flat.lean() > 70.0
            && side.lean() < me.lean()
            && side.lean() < 44.0
            && shared >= me.deep() - 1e-6
    });
    found.map(|w| w.2)
}

/// The pieces of the hole that end at the height `z`, and those that are wider than these: they lie
/// behind that mouth. The second list has all pieces when none ends there.
fn split_at(hole: &[Line], z: f64) -> (Vec<Line>, Vec<Line>) {
    let ends = |l: &&Line| l.lean() < 89.0 && [l.0, l.1].iter().any(|p| (p[0] - z).abs() < 1e-6);
    let mouth: Vec<Line> = hole.iter().filter(ends).copied().collect();
    let narrow = mouth.iter().flat_map(|l| [l.0[1], l.1[1]]);
    let narrow = narrow.fold(f64::MAX, f64::min);
    let wider = |l: &&Line| mouth.is_empty() || !ends(l) && l.0[1].max(l.1[1]) > narrow + 0.01;
    let behind = hole.iter().filter(wider).copied().collect();
    (mouth, behind)
}

/// The least way from the pieces that do not come out at a face to those places of it that are no
/// nearer to the pieces that do.
pub fn behind_mouth(free: &[Line], mouth: &[Line], places: &[[f64; 2]]) -> f64 {
    let far = |of: &[Line], p: [f64; 2]| of.iter().map(|l| l.from(p)).fold(f64::MAX, f64::min);
    let walls = places.iter().map(|p| (far(free, *p), far(mouth, *p)));
    walls
        .filter(|w| w.0 <= w.1)
        .map(|w| w.0)
        .fold(f64::MAX, f64::min)
}

/// The least wall between a hole and what is beside it, and the least distance to any of it, an edge
/// break too.
pub fn least(hole: &[Line], beside: &[Beside]) -> (f64, f64) {
    let heights = hole.iter().flat_map(|l| [l.0[0], l.1[0]]);
    let span = heights.fold([f64::MAX, f64::MIN], |s, z| [s[0].min(z), s[1].max(z)]);
    let (mut wall, mut any) = (f64::MAX, f64::MAX);
    // The top and the bottom count for a part of the hole that does not come out there. The way from
    // a flat step or a flat end to them is MACH-THIN-WALL's.
    for z in beside.iter().filter(|b| !b.counts).map(|b| b.whole().0[0]) {
        let (mouth, behind) = split_at(hole, z);
        if !mouth.is_empty() {
            let rim = mouth.iter().flat_map(|l| [l.0, l.1]).filter(|p| p[0] == z);
            let rim = rim.map(|p| p[1]).fold(0.0, f64::max);
            let places: Vec<[f64; 2]> = (0..800).map(|i| [z, rim + 0.01 * f64::from(i)]).collect();
            wall = wall.min(behind_mouth(&behind, &mouth, &places));
        }
    }
    for (i, b) in beside.iter().enumerate().filter(|b| b.1.counts) {
        let near = |hole: &[Line]| {
            let pairs = b.lines.iter().flat_map(|l| hole.iter().map(|h| h.apart(l)));
            pairs.fold(f64::MAX, f64::min)
        };
        any = any.min(near(hole));
        let part = match breaks_edge(beside, i, span) {
            Some(z) => split_at(hole, z).1,
            None => hole.to_vec(),
        };
        wall = wall.min(near(&part)).min(square(&part, beside, i));
    }
    (wall, any)
}

/// The way square to a leaning side that ends at the flat face where the hole ends too.
fn square(hole: &[Line], beside: &[Beside], i: usize) -> f64 {
    let me = &beside[i];
    let lean = me.whole().lean();
    if me.lines.len() > 1 || !(0.6..75.0).contains(&lean) {
        return f64::MAX;
    }
    let line = me.whole();
    let mut out = f64::MAX;
    for (flat, z) in [(i.wrapping_sub(1), line.0[0]), (i + 1, line.1[0])] {
        let level = beside.get(flat).is_some_and(|f| f.whole().lean() > 89.0);
        for h in hole.iter().filter(|h| h.lean() < 89.0) {
            let ends = h.0[0] == z || h.1[0] == z;
            let ([a, b], [c, d]) = (h.heights(), line.heights());
            let (lo, hi) = (a.max(c), b.min(d));
            if level && ends && lo < hi {
                for t in [lo, hi] {
                    out = out.min((line.at(t) - h.at(t)) * lean.to_radians().cos());
                }
            }
        }
    }
    out
}

/// What a drill point or a ball leaves of the part ahead of it. A flat end over a flat face is
/// MACH-THIN-WALL's.
pub fn ahead(bore: &Bore, high: f64, from_top: bool) -> f64 {
    match bore.end {
        End::Point(_) | End::Ball if from_top => bore.tip(),
        End::Point(_) | End::Ball => high + bore.tip(),
        _ => f64::MAX,
    }
}

/// The hole does not reach what is beside it at any height.
pub fn clear(hole: &[Line], beside: &[Beside]) -> bool {
    let along = |l: &&Line| l.deep() > 1e-9;
    let mut sides = beside.iter().flat_map(|b| &b.lines).filter(along);
    sides.all(|l| {
        hole.iter().filter(along).all(|h| {
            let ([a, b], [c, d]) = (h.heights(), l.heights());
            let (lo, hi) = (a.max(c), b.min(d));
            lo > hi || [lo, hi].iter().all(|z| l.at(*z) > h.at(*z))
        })
    })
}

/// The number between `lo` and `hi` at which a value that grows reaches `want`.
pub fn solve(mut lo: f64, mut hi: f64, want: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..60 {
        let x = (lo + hi) / 2.0;
        if f(x) < want {
            lo = x;
        } else {
            hi = x;
        }
    }
    hi
}

/// A bore into a part `high` high, from its top or its bottom: through or blind, plain, stepped or
/// sunk.
pub fn bore(n: &mut Random, high: f64, from_top: bool) -> Bore {
    let r = n.pick(&[1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0]);
    let [low, up] = if from_top { [0.0, high] } else { [-high, 0.0] };
    let through = n.one_in(2);
    let end = if through { End::Through } else { ending(n, r) };
    let from = if through {
        low
    } else {
        let pointed = matches!(end, End::Point(_) | End::Ball);
        let tip = if pointed && n.one_in(8) {
            low + n.within(0.2, 2.0)
        } else {
            low + n.within(2.5, (high - 3.0).max(2.6))
        };
        let flat = Bore {
            wall: vec![[0.0, r]],
            end,
        };
        (tip - flat.tip()).min(up - 1.0)
    };
    let mut wall = vec![[from, r]];
    let room = up - from;
    match n.next() % 4 {
        0 if room > 2.0 => {
            // A counterbore, with a flat step or a cone.
            let (at, wide) = (up - n.within(0.2, 0.7) * room, r * n.within(1.2, 1.9));
            let cone = if n.one_in(3) {
                n.within(0.1, 0.25) * room
            } else {
                0.0
            };
            wall.extend([[at - cone, r], [at, wide], [up, wide]]);
        }
        1 if room > 2.0 => {
            let half = n.pick(&[30.0_f64, 41.0, 45.0, 60.0, 70.0, 75.0, 80.0]);
            let half = half.to_radians();
            // A blunt one is no wider than four times the bore.
            let deep = (n.within(0.1, 0.4) * room).min(3.0 * r / half.tan());
            wall.extend([[up - deep, r], [up, r + deep * half.tan()]]);
        }
        _ => wall.push([up, r]),
    }
    Bore { wall, end }
}

pub fn ending(n: &mut Random, r: f64) -> End {
    match n.next() % 6 {
        0 | 1 => End::Point(118.0),
        2 => End::Point(n.pick(&[90.0, 135.0, 140.0])),
        3 => End::Ball,
        4 => End::Round(r * n.within(0.1, 0.48)),
        _ => End::Flat,
    }
}

pub fn upright(at: [f64; 2], bore: Bore, from_top: bool) -> Cut {
    Cut::Bore { at, bore, from_top }
}
