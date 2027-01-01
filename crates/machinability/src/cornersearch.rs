//! The search for the free place of a round tool that is nearest to a corner (CamCraftLabs#1636),
//! with work that does not grow with the other features of the part: only the ways that are open
//! seen from the corner count, and they are cut into fields until a few walls are left in each.
//! Provenance: our own plane geometry: a field whose middle lies nearer to a wall than the radius of
//! the tool less the size of the field has no free place, and a wall that is further off than the
//! radius and the size together does not matter in it.

use crate::cornerpath::{P, Path, Shape, TINY, apart, both, dot2, plus, size};
use std::cell::Cell;
use std::f64::consts::{PI, TAU};

/// So few walls are compared in pairs.
const FEW: usize = 4;
/// A field below this size, in mm, is not cut again.
const SMALL: f64 = 1e-5;
/// How much further off the end of a ring lies than its start.
const RING: f64 = 1.25;
/// Walls that leave less than this between them, in mm where the look starts, leave no way open: more
/// than the rounding beside the two walls at the corner.
const GAP: f64 = 4.0 * TINY;

/// The walls round a corner, which is the origin, and a tool of radius `r`.
pub struct Search<'a> {
    pub walls: Vec<&'a Shape>,
    /// The ways that the walls at the corner look to.
    pub front: &'a [P],
    pub r: f64,
    /// How many walls and pairs of paths were looked at, for the tests.
    pub work: &'a Cell<usize>,
}

/// The places between two directions, in radians, and two distances from the corner; `walls` are
/// those that can matter there.
struct Field {
    way: [f64; 2],
    off: [f64; 2],
    walls: Vec<usize>,
}

/// A free place: its distance, and its number among the pairs, which decides between equal ones.
type Found = (f64, [usize; 3], P);

impl Search<'_> {
    /// The free place for the middle of the tool that is nearest to the corner, from `from` to `to`
    /// away from it, in the open in front of the corner with no wall between.
    pub fn nearest(&self, from: f64, to: f64) -> Option<P> {
        // Ring by ring: a wall that ends a way ends the look there.
        let mut at = from;
        while at < to {
            let next = (RING * at).min(to);
            let open = self.open(at);
            if open.is_empty() {
                return None;
            }
            if let Some(c) = self.ring(open, [at, next]) {
                return Some(c);
            }
            at = next;
        }
        None
    }

    /// The nearest free place in the open ways between two distances from the corner.
    fn ring(&self, open: Vec<[f64; 2]>, off: [f64; 2]) -> Option<P> {
        let all: Vec<usize> = (0..self.walls.len()).collect();
        let field = |way| Field {
            way,
            off,
            walls: all.clone(),
        };
        let mut fields: Vec<Field> = open.into_iter().map(field).collect();
        let (to, mut best) = (off[1], None::<Found>);
        while let Some(f) = fields.pop() {
            if best.is_some_and(|b| f.off[0] > b.0 + TINY) {
                continue;
            }
            let (way, off) = ((f.way[0] + f.way[1]) / 2.0, (f.off[0] + f.off[1]) / 2.0);
            let (deep, wide) = (f.off[1] - f.off[0], off * (f.way[1] - f.way[0]));
            let half = (deep + wide) / 2.0 + 4.0 * TINY;
            let middle = [off * way.cos(), off * way.sin()];
            let Some(walls) = self.near(&f.walls, middle, half) else {
                continue;
            };
            if walls.len() <= FEW || half < SMALL {
                self.compare(&walls, (middle, half), to, &mut best);
                continue;
            }
            // The nearer half is looked at first.
            let (ways, offs) = if deep > wide {
                ([f.way; 2], [[off, f.off[1]], [f.off[0], off]])
            } else {
                ([[f.way[0], way], [way, f.way[1]]], [f.off; 2])
            };
            for (way, off) in ways.into_iter().zip(offs) {
                let walls = walls.clone();
                fields.push(Field { way, off, walls });
            }
        }
        best.map(|b| b.2)
    }

    /// True when no place that is `from` or more away from the corner can be seen from it.
    pub fn closed(&self, from: f64) -> bool {
        self.open(from).is_empty()
    }

    fn count(&self, n: usize) {
        self.work.set(self.work.get() + n);
    }

    /// The walls that a tool can touch with its middle within `half` of `c`; none when one of them
    /// is in its way everywhere there.
    fn near(&self, walls: &[usize], c: P, half: f64) -> Option<Vec<usize>> {
        let mut out = Vec::new();
        for i in walls {
            self.count(1);
            let d = apart(self.walls[*i].nearest(c), c);
            if d < self.r - half {
                return None;
            }
            if d <= self.r + half {
                out.push(*i);
            }
        }
        Some(out)
    }

    /// Puts the nearest free place within `half` of `middle` where the tool touches two of `walls`,
    /// or the nearest one along a single wall, in `best`.
    fn compare(
        &self,
        walls: &[usize],
        (middle, half): (P, f64),
        to: f64,
        best: &mut Option<Found>,
    ) {
        let (r, n) = (self.r, self.walls.len());
        let mut ends: Vec<(usize, P)> = Vec::new();
        for i in walls {
            for (k, p) in self.walls[*i].ends().into_iter().enumerate() {
                if !ends.iter().any(|(_, q)| apart(p, *q) < TINY) {
                    ends.push((n + 2 * i + k, p));
                }
            }
        }
        let round = |(i, centre): (usize, P)| (i, Path::Circle { centre, radius: r });
        let paths: Vec<(usize, Path)> = walls
            .iter()
            .filter_map(|i| Some((*i, self.walls[*i].path(r)?)))
            .chain(ends.into_iter().map(round))
            .collect();
        let clear = |c: P| {
            let free = |i: &usize| apart(self.walls[*i].nearest(c), c) >= r - TINY;
            walls.iter().all(free)
        };
        let mut add = |c: Option<P>, number: [usize; 3]| {
            let Some(c) = c.filter(|c| apart(*c, middle) <= half) else {
                return;
            };
            let l = size(c);
            let nearer = best.is_none_or(|b| l.total_cmp(&b.0).then(number.cmp(&b.1)).is_lt());
            if nearer && (r - TINY..=to).contains(&l) && clear(c) && self.seen(c) {
                *best = Some((l, number, c));
            }
        };
        for (k, (i, a)) in paths.iter().enumerate() {
            add(a.foot(), [*i, 0, 0]);
            self.count(paths.len() - k);
            for (j, b) in &paths[k + 1..] {
                let [c, d] = both(a, b);
                add(c, [*i, *j, 0]);
                add(d, [*i, *j, 1]);
            }
        }
    }

    /// In the open in front of the corner, with no wall between.
    fn seen(&self, c: P) -> bool {
        self.count(self.walls.len());
        self.front.iter().all(|n| dot2(*n, c) >= -TINY) && !self.walls.iter().any(|s| s.hides(c))
    }

    /// The directions from the corner, in radians, in which no flat wall is nearer than `from` and
    /// that lie in front of the walls at the corner.
    fn open(&self, from: f64) -> Vec<[f64; 2]> {
        self.count(self.walls.len());
        let mut shut: Vec<[f64; 2]> = Vec::new();
        let mut add = |start: f64, sweep: f64| {
            let start = (start + PI).rem_euclid(TAU) - PI;
            shut.push([start, start + sweep]);
            shut.push([start - TAU, start + sweep - TAU]);
        };
        for n in self.front {
            let half = PI / 2.0 - 2.0 * TINY / from;
            add((-n[1]).atan2(-n[0]) - half, 2.0 * half);
        }
        let hiding = self.walls.iter().filter_map(|s| within(s, from - SMALL));
        for [a, b] in hiding {
            let turn = (a[0] * b[1] - a[1] * b[0]).atan2(dot2(a, b));
            // A wall that runs towards the corner hides next to nothing.
            if turn.abs() < PI - 1e-6 {
                let first = if turn > 0.0 { a } else { b };
                add(first[1].atan2(first[0]), turn.abs());
            }
        }
        shut.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (mut at, mut out) = (-PI, Vec::new());
        for [a, b] in shut {
            if a > at + GAP / from {
                out.push([at, a.min(PI)]);
            }
            at = at.max(b);
            if at >= PI {
                return out;
            }
        }
        out.push([at, PI]);
        out
    }
}

/// The part of a flat wall that lies within `far` of the corner, when the wall can hide a place
/// (as [`Shape::hides`] has it).
fn within(s: &Shape, far: f64) -> Option<[P; 2]> {
    let Shape::Line { a, b, .. } = *s else {
        return None;
    };
    if size(a) < TINY || size(b) < TINY {
        return None;
    }
    let d = plus(b, -1.0, a);
    let l = size(d);
    let (foot, off) = (-dot2(a, d) / l, (a[0] * d[1] - a[1] * d[0]) / l);
    let half = (far * far - off * off).max(0.0).sqrt();
    let (from, to) = ((foot - half).max(0.0), (foot + half).min(l));
    (from < to).then(|| [plus(a, from / l, d), plus(a, to / l, d)])
}
