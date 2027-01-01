//! Random blocks with small holes that open on the floor or on a step of a wide hole, anywhere on it,
//! also right beside its wall. Below that floor only the small holes and the narrower parts of the
//! wide one go on; so the walls of a small hole are those to what is there at its own heights: the
//! narrow part, another small hole, a hole beside the wide one that is as deep, the side of the part.
//! The way along the floor to the wall that stands on it is none. Provenance: our own tests on our own
//! parts; plane geometry.

use super::blocks::both;
use super::lands::{cone, with_round};
use super::{LIMIT, Line, Random, Sample, ending, outline, upright};
use crate::holepart::{Bore, Cut, End, Floored, Piece, Small, floored};

/// The middle of the wide hole.
const AT: [f64; 2] = [40.0, 30.0];
/// No wall is this near the limit: whether it is told would hang on rounding.
const NEAR: f64 = 5e-3;

/// Two edges of a face are this far apart: nearer ones can cross in the mesh.
const LEAST: f64 = 0.14;

/// A round part, turned about an upright axis at `at`.
pub struct Turned {
    pub at: [f64; 2],
    pub lines: Vec<Line>,
}

impl Turned {
    /// The least way to another one, in the plane of the two axes.
    pub fn from(&self, o: &Turned) -> f64 {
        let e = (self.at[0] - o.at[0]).hypot(self.at[1] - o.at[1]);
        let (a, b) = (both(&self.lines, 0.0), both(&o.lines, e));
        let all = a.iter().flat_map(|p| b.iter().map(move |q| p.apart(q)));
        all.fold(f64::MAX, f64::min)
    }

    /// The two meet at some height.
    pub fn meets(&self, o: &Turned) -> bool {
        let e = (self.at[0] - o.at[0]).hypot(self.at[1] - o.at[1]);
        self.lines.iter().any(|p| {
            o.lines.iter().any(|q| {
                let ([a, b], [c, d]) = (p.heights(), q.heights());
                let (lo, hi) = (a.max(c), b.min(d));
                let deep = p.deep() > 1e-9 && q.deep() > 1e-9;
                deep && lo <= hi && [lo, hi].iter().any(|z| p.at(*z) + q.at(*z) > e - 0.05)
            })
        })
    }

    /// The part of it up to the height `top`: the lines that end there or below.
    fn below(&self, top: f64) -> Turned {
        let low = |l: &&Line| l.0[0].max(l.1[0]) <= top + 1e-9 && l.deep() > 1e-9;
        let lines = self.lines.iter().filter(low).copied().collect();
        Turned { at: self.at, lines }
    }

    fn widest(&self) -> f64 {
        self.widest_under(f64::MAX)
    }

    /// The widest of what reaches below the height `z`.
    fn widest_under(&self, z: f64) -> f64 {
        let low = self.lines.iter().filter(|l| l.heights()[0] < z);
        let all = low.flat_map(|l| [l.0[1], l.1[1]]);
        all.fold(0.0, f64::max)
    }
}

/// The wide hole from the top, with its flat places: the piece of its wall (`None`: the floor), the
/// height, and the radii where it starts and ends.
type Flat = (Option<usize>, f64, [f64; 2]);

fn wide(n: &mut Random, h: f64) -> (Bore, Vec<Flat>) {
    let steps = n.pick(&[0, 0, 1, 1, 2]);
    let blind = steps == 0 || n.one_in(2);
    let mut r = if steps == 0 {
        n.within(5.0, 13.0)
    } else {
        n.within(2.0, 5.0)
    };
    let mut z = if blind { n.within(9.0, 13.0) } else { 0.0 };
    let mut wall = vec![[z, r]];
    let mut flats: Vec<Flat> = Vec::new();
    let end = match blind {
        false => End::Through,
        true if steps == 0 && n.one_in(3) => End::Round(r * n.within(0.05, 0.2)),
        true if steps == 0 => End::Flat,
        true => ending(n, r),
    };
    match end {
        End::Flat => flats.push((None, z, [0.0, r])),
        End::Round(q) => flats.push((None, z - q, [0.0, r - q])),
        _ => {}
    }
    for _ in 0..steps {
        z = if z == 0.0 { 11.0 } else { z } + n.within(2.5, 5.0);
        let wider = r + n.within(3.0, 7.0);
        flats.push((Some(wall.len()), z, [r, wider]));
        wall.extend([[z, r], [z, wider]]);
        r = wider;
    }
    wall.push([h, r]);
    (Bore { wall, end }, flats)
}

/// A small hole down from the height `top`: through or blind, plain or sunk, or with a round at its
/// mouth, whose radius is the second number.
fn small(n: &mut Random, top: f64) -> (Bore, f64) {
    let r = n.pick(&[0.75, 1.0, 1.25, 1.5, 2.0]);
    let (from, end) = if n.one_in(3) {
        // Its deepest point stays 3 mm and more over the bottom.
        (top - n.within(1.5, 4.0), ending(n, r))
    } else {
        (0.0, End::Through)
    };
    let mut wall = vec![[from, r]];
    if n.one_in(4) {
        let wide = n.within(0.3, 0.9);
        let deep = wide / (cone(n) / 2.0).to_radians().tan();
        wall.extend([[top - deep, r], [top, r + wide]]);
    } else if n.one_in(4) {
        let q = n.within(0.3, 1.2);
        wall.push([top - q, r]);
        return (Bore { wall, end }, q);
    } else {
        wall.push([top, r]);
    }
    (Bore { wall, end }, 0.0)
}

/// How far from its wall a small hole starts on the floor.
fn gap(n: &mut Random) -> f64 {
    if n.one_in(3) {
        n.within(1.0, 3.0)
    } else {
        n.within(0.15, 1.0)
    }
}

pub fn in_a_floor(n: &mut Random) -> Option<Sample> {
    let h = n.within(26.0, 34.0);
    let (bore, flats) = wide(n, h);
    let whole = Turned {
        at: AT,
        lines: outline(&bore, true),
    };
    let mut holes: Vec<Small> = Vec::new();
    let mut all: Vec<(Turned, f64)> = Vec::new();
    let mut lands = Vec::new();
    let turn = n.within(0.0, std::f64::consts::TAU);
    let mut angle = turn;
    for _ in 0..n.pick(&[1, 1, 2, 3, 4]) {
        let (step, z, [low, up]) = n.pick(&flats);
        let (bore, round) = small(n, z);
        let mouth = bore.wall[bore.wall.len() - 1][1] + round;
        // Beside the wall on the floor; or, on a step, beside the narrow part.
        let far = if step.is_some() && n.one_in(3) {
            low + mouth + n.wall()
        } else {
            let land = gap(n);
            up - mouth - land
        };
        if far < 0.0 || step.is_some() && far - mouth < low + LEAST || far + mouth > up - LEAST {
            return None;
        }
        lands.push(up - mouth - far);
        let at = [AT[0] + far * angle.cos(), AT[1] + far * angle.sin()];
        let lines = with_round(&bore, round, true);
        all.push((Turned { at, lines }, z));
        holes.push(Small {
            at,
            step,
            bore,
            round,
        });
        // The next one beside it, or anywhere.
        angle += if n.one_in(2) && far > 3.0 {
            (2.0 * mouth + n.wall()) / far
        } else {
            n.within(0.8, 5.4)
        };
    }
    let meet = |(i, a): (usize, &(Turned, f64))| all[..i].iter().any(|b| a.0.meets(&b.0));
    if all.iter().enumerate().any(meet) {
        return None;
    }
    // One that ends over the floor of another: the open of the wide hole lies between the two.
    let low = all.iter().map(|a| a.1).fold(f64::MAX, f64::min);
    if holes.iter().any(|s| s.bore.wall[0][0] > low) {
        return None;
    }
    let mut walls: Vec<f64> = Vec::new();
    for (i, (a, z)) in all.iter().enumerate() {
        walls.push(a.from(&whole.below(*z)));
        walls.extend(all[..i].iter().map(|(b, _)| a.from(b)));
    }
    let lowest = flats.iter().map(|f| f.1).fold(f64::MAX, f64::min);
    // A hole beside the wide one, near the first small hole: from the top and deeper than the floor,
    // or from the bottom and under it.
    let mut more: Vec<Cut> = Vec::new();
    let (first, z) = (&all[0].0, all[0].1);
    if n.one_in(3) {
        let r = n.pick(&[1.5, 2.0, 3.0]);
        let from_top = n.one_in(2);
        let far = first.widest() + r + n.wall() + if from_top { lands[0] } else { 0.0 };
        let at = [
            first.at[0] + far * turn.cos(),
            first.at[1] + far * turn.sin(),
        ];
        let end = ending(n, r);
        let bore = if from_top {
            let wall = vec![[z - n.within(1.0, 3.0), r], [h, r]];
            Bore { wall, end }
        } else {
            let wall = vec![[-(z - n.within(5.5, 7.0)), r], [0.0, r]];
            Bore { wall, end }
        };
        let lines = outline(&bore, from_top);
        // Its far point stays well under the floor, or over the bottom.
        let tip = bore.tip() + if from_top { 0.0 } else { lowest };
        let new = Turned { at, lines };
        let meets = new.meets(&whole) || all.iter().any(|a| new.meets(&a.0));
        // From the top it has to be deeper than each floor: else the open lies on the way.
        let other = from_top && all.iter().any(|a| a.1 != z);
        if tip < 1.5 || meets || other || (at[1] - AT[1]).abs() + r > 28.0 {
            return None;
        }
        walls.push(new.from(&whole));
        walls.extend(all.iter().map(|(a, _)| new.from(a)));
        more.push(upright(at, bore, from_top));
    }
    // The side of the part, farther in under the floors.
    let at = lowest - n.within(3.0, 5.0);
    let least = |t: &Turned| t.at[0] - t.widest();
    let left = all.iter().map(|a| least(&a.0)).fold(f64::MAX, f64::min);
    let inner = left.min(AT[0] - whole.widest_under(at + 1.0)) - n.wall();
    let side = Turned {
        at: [0.0; 2],
        lines: vec![Line([0.0, 0.0], [at, 0.0])],
    };
    for t in all.iter().map(|a| &a.0).chain([&whole]) {
        let x = t.at[0] - inner;
        let near = both(&t.lines, x)
            .into_iter()
            .map(|l| l.apart(&side.lines[0]));
        walls.push(near.fold(f64::MAX, f64::min));
    }
    if !more.is_empty() {
        let Cut::Bore { at, bore, .. } = &more[0] else {
            return None;
        };
        if at[0] - bore.wall[0][1] < inner + 1.5 * LIMIT {
            return None;
        }
    }
    let unsure = |w: &f64| (w - LIMIT).abs() < NEAR || *w < LEAST;
    if walls.iter().any(unsure) {
        return None;
    }
    let part = Floored {
        size: [84.0, 60.0, h],
        side: (inner, side_of(inner, at, h).to_vec()),
        at: AT,
        wide: bore,
        from_top: true,
        small: holes,
        more,
    };
    let beside = part.more.first();
    let bores = beside.map_or(String::new(), |c| match c {
        Cut::Bore { at, bore, from_top } => format!("beside at {at:.3?}, {bore:?}, top {from_top}"),
        _ => String::new(),
    });
    let text = floored(&part);
    let name = format!(
        "lands {lands:.3?}, side {inner:.3} to {at:.2}, h {h:.2}, {:?}, {:?}, {bores}",
        part.wide, part.small
    );
    walls.sort_by(f64::total_cmp);
    let wall = walls.first().copied()?;
    walls.retain(|w| *w < LIMIT);
    Some(Sample {
        name,
        text,
        wall,
        all: Some(walls),
    })
}

/// Up to the height `at` the side stands at `x`, over it 30 mm farther out.
fn side_of(x: f64, at: f64, h: f64) -> [Piece; 3] {
    [[x, at], [x - 30.0, at], [x - 30.0, h]].map(Piece::Line)
}
