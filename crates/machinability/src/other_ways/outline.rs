//! The outline of a flat leg, and whether two of them lie on each other (CamCraftLabs#1629). The
//! search halves the common box and leaves out each half that is nowhere deep enough in both legs, so
//! what it finds does not depend on the size of the legs or of their triangles.
//! Provenance: our own geometry (distances to line pieces, the even-odd rule); the limits are our own.

use std::collections::BTreeMap;

pub(super) type Flat = [f64; 2];
type Side = [Flat; 2];
type Frame = (Flat, Flat);

/// Corners this near to each other are one, in 1/mm.
const FINE: f64 = 1e4;
/// The disc of [`share_a_disc`] is found when its radius is over the first of these, in thicknesses,
/// and surely found when it is over the second. Between them the answer may be either.
const DISC: [f64; 2] = [1.02, 1.07];
/// The most rows of a [`Shape`].
const ROWS: usize = 1024;

/// The end of a leg at a square bend: `deep` to both sides of the bend line, which goes through `at`
/// along the unit vector `along`, `long` to each side of `at`.
pub(super) struct End {
    pub at: Flat,
    pub along: Flat,
    pub long: f64,
    pub deep: f64,
}

impl End {
    /// How far `q` is from this end; less than 0 inside it.
    fn off(&self, q: Flat) -> f64 {
        let ([x, y], [u, v]) = ([q[0] - self.at[0], q[1] - self.at[1]], self.along);
        let along = (x * u + y * v).abs() - self.long;
        let away = (x * v - y * u).abs() - self.deep;
        along.max(0.0).hypot(away.max(0.0)) + along.max(away).min(0.0)
    }
}

/// A closed line of an outline.
struct Ring {
    sides: Vec<Side>,
    frame: Frame,
    hole: bool,
}

/// A leg in the flat: its closed lines and its ends at square bends.
pub(super) struct Outline {
    rings: Vec<Ring>,
    ends: Vec<End>,
    frame: Frame,
}

/// The corners of the box round the sides.
fn frame<'a>(sides: impl Iterator<Item = &'a Side>) -> Frame {
    sides
        .flatten()
        .fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), q| {
            (
                [0, 1].map(|k| lo[k].min(q[k])),
                [0, 1].map(|k| hi[k].max(q[k])),
            )
        })
}

/// How far `q` is from the side.
fn off([a, b]: &Side, q: Flat) -> f64 {
    let (d, v) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
    let long = (d[0] * d[0] + d[1] * d[1]).max(f64::MIN_POSITIVE);
    let at = ((v[0] * d[0] + v[1] * d[1]) / long).clamp(0.0, 1.0);
    (v[0] - at * d[0]).hypot(v[1] - at * d[1])
}

/// Whether the ray from `q` along X meets the side.
fn meets([a, b]: &Side, q: Flat) -> bool {
    (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
}

/// Whether `q` lies inside the closed lines of these sides.
fn within<'a>(sides: impl Iterator<Item = &'a Side>, q: Flat) -> bool {
    sides.filter(|s| meets(s, q)).count() % 2 == 1
}

impl Outline {
    /// The outline of the triangles: the sides that no second triangle has.
    pub fn new(triangles: &[[Flat; 3]], ends: Vec<End>) -> Self {
        type Key = [i64; 2];
        // Off the round numbers, where two readings of one corner could fall apart.
        let key = |q: Flat| q.map(|x| (x * FINE + 0.137).round() as i64);
        let mut open: BTreeMap<(Key, Key), Side> = BTreeMap::new();
        for t in triangles {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (i, j) = (key(a).min(key(b)), key(a).max(key(b)));
                if i != j && open.remove(&(i, j)).is_none() {
                    open.insert((i, j), [a, b]);
                }
            }
        }
        let mut at: BTreeMap<Key, Vec<(Key, Key)>> = BTreeMap::new();
        for &(i, j) in open.keys() {
            at.entry(i).or_default().push((i, j));
            at.entry(j).or_default().push((i, j));
        }
        let mut rings = Vec::new();
        while let Some((first, side)) = open.pop_first() {
            // The sides that hang together.
            let (mut sides, mut next) = (vec![side], vec![first.0, first.1]);
            while let Some(corner) = next.pop() {
                for id in at.remove(&corner).unwrap_or_default() {
                    if let Some(s) = open.remove(&id) {
                        sides.push(s);
                        next.extend([id.0, id.1]);
                    }
                }
            }
            rings.push(Ring {
                frame: frame(sides.iter()),
                sides,
                hole: false,
            });
        }
        let is_hole = |i: usize, r: &Ring| {
            let Some(&[q, _]) = r.sides.first() else {
                return false;
            };
            let others = rings.iter().enumerate();
            let others = others.filter(|(j, o)| *j != i && holds(o.frame, q, 0.0));
            others.filter(|(_, o)| within(o.sides.iter(), q)).count() % 2 == 1
        };
        let holes: Vec<bool> = rings
            .iter()
            .enumerate()
            .map(|(i, r)| is_hole(i, r))
            .collect();
        for (r, hole) in rings.iter_mut().zip(holes) {
            r.hole = hole;
        }
        Outline {
            frame: frame(rings.iter().flat_map(|r| &r.sides)),
            rings,
            ends,
        }
    }

    /// The sides that count against the leg `on`. A hole that lies whole in `on`, `t` or more from
    /// its outer line, does not: the sheet round it lies on `on` all the same. A window with a leg
    /// in it does.
    fn against(&self, on: &Outline, t: f64) -> Shape<'_> {
        let outer: Vec<&Side> = on
            .rings
            .iter()
            .filter(|r| !r.hole)
            .flat_map(|r| &r.sides)
            .collect();
        let covered = |r: &Ring| {
            holds(on.frame, r.frame.0, t)
                && holds(on.frame, r.frame.1, t)
                && r.sides.iter().all(|[q, _]| {
                    outer.iter().all(|s| off(s, *q) >= t) && within(outer.iter().copied(), *q)
                })
                && outer
                    .iter()
                    .all(|[q, _]| r.sides.iter().all(|s| off(s, *q) >= t))
        };
        let rings = self.rings.iter().filter(|r| !(r.hole && covered(r)));
        Shape::new(rings.flat_map(|r| r.sides.iter().copied()).collect(), self)
    }
}

/// Whether `q` lies in the box, `t` or more from its sides.
fn holds((lo, hi): Frame, q: Flat, t: f64) -> bool {
    (0..2).all(|k| q[k] >= lo[k] + t && q[k] <= hi[k] - t)
}

/// The sides of an outline, sorted into rows for the even-odd rule.
struct Shape<'a> {
    sides: Vec<Side>,
    rows: Vec<Vec<usize>>,
    of: &'a Outline,
}

impl<'a> Shape<'a> {
    fn new(sides: Vec<Side>, of: &'a Outline) -> Self {
        let mut shape = Shape {
            rows: vec![Vec::new(); sides.len().clamp(1, ROWS)],
            sides,
            of,
        };
        for (i, [a, b]) in shape.sides.iter().enumerate() {
            let (lo, hi) = (shape.row(a[1].min(b[1])), shape.row(a[1].max(b[1])));
            for row in shape.rows.iter_mut().take(hi + 1).skip(lo) {
                row.push(i);
            }
        }
        shape
    }

    /// The row of the height `y`; one outside the outline has the nearest row.
    fn row(&self, y: f64) -> usize {
        let (lo, hi) = self.of.frame;
        let at = (y - lo[1]) / (hi[1] - lo[1]).max(f64::MIN_POSITIVE);
        ((at * self.rows.len() as f64).max(0.0) as usize).min(self.rows.len() - 1)
    }

    fn holds(&self, q: Flat) -> bool {
        let row = self.rows.get(self.row(q[1])).into_iter().flatten();
        within(row.filter_map(|&i| self.sides.get(i)), q)
    }

    /// How far `q` is from the nearest of the sides `near`, and those of them that can be the
    /// nearest one for a point at most `r` from `q`.
    fn nearest(&self, near: &[usize], q: Flat, r: f64) -> (f64, Vec<usize>) {
        let all = near
            .iter()
            .filter_map(|&i| Some((i, off(self.sides.get(i)?, q))));
        let all: Vec<(usize, f64)> = all.collect();
        let least = all.iter().map(|x| x.1).fold(f64::MAX, f64::min);
        let kept = all.iter().filter(|x| x.1 <= least + 2.0 * r);
        (least, kept.map(|x| x.0).collect())
    }
}

/// Whether a disc of the radius `t` fits into what two legs share, their ends at square bends left
/// out. No point of a box is deeper in a leg than its middle by more than half the diagonal.
pub(super) fn share_a_disc(a: &Outline, b: &Outline, t: f64) -> bool {
    let [enough, sure] = DISC.map(|x| x * t);
    let lo = [0, 1].map(|k| a.frame.0[k].max(b.frame.0[k]));
    let hi = [0, 1].map(|k| a.frame.1[k].min(b.frame.1[k]));
    if (0..2).any(|k| hi[k] - lo[k] <= 2.0 * enough) {
        return false;
    }
    let shapes = [a.against(b, t), b.against(a, t)];
    let ends = || a.ends.iter().chain(&b.ends);
    let all = [0, 1].map(|i: usize| (0..shapes[i].sides.len()).collect::<Vec<_>>());
    let mut boxes = vec![(lo, hi, all)];
    while let Some((lo, hi, near)) = boxes.pop() {
        let q = [0, 1].map(|k| (lo[k] + hi[k]) / 2.0);
        let r = (hi[0] - lo[0]).hypot(hi[1] - lo[1]) / 2.0;
        // The ends of a leg are not in it.
        let mut deep = ends().map(|e| e.off(q)).fold(f64::MAX, f64::min);
        let mut kept = [Vec::new(), Vec::new()];
        for ((shape, near), kept) in shapes.iter().zip(&near).zip(&mut kept) {
            if deep + r <= sure {
                break;
            }
            let (off, list) = shape.nearest(near, q, r);
            // On which side of the line it lies is asked only where it matters.
            let is_in = off + r > sure && shape.holds(q);
            deep = deep.min(if is_in { off } else { -off });
            *kept = list;
        }
        if deep > enough {
            return true;
        }
        if deep + r <= sure {
            continue;
        }
        let k = usize::from(hi[1] - lo[1] > hi[0] - lo[0]);
        let (mut end, mut start) = (hi, lo);
        end[k] = q[k];
        start[k] = q[k];
        boxes.push((lo, end, kept.clone()));
        boxes.push((start, hi, kept));
    }
    false
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
