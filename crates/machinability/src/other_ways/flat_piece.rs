//! Whether a skin that is laid flat is one flat piece (CamCraftLabs#1629): no wall runs on into
//! another one round a corner that has no cut, no part of the sheet stays behind, and no leg lies on
//! another one.
//! Provenance: our own geometry; the limits are our own.

use super::laid::{Laid, Laying, inside, touches};
use crate::brep::{Brep, Face};
use crate::geom::V;
use crate::sheet::{Sheet, cylinder, neighbours};
use crate::sheet_skins::is_behind;

/// At most this share of the surface may be sheet that the unrolling does not reach: a dimple or a
/// bead is less. Our own number.
const LEFT: f64 = 0.05;
/// The points of one triangle that are looked at, along each of its sides. Our own number.
const STEPS: usize = 12;

type Flat = [f64; 2];

/// The faces that the laying has, with the piece of each.
fn piece_of(l: &Laying, face: usize) -> Option<usize> {
    l.pieces.iter().position(|(_, p)| p.contains(&face))
}

/// The faces of the sheet that no piece has: not laid, no bend, and not behind a leg that is laid.
fn loose<'a>((brep, sh, _): (&'a Brep, &Sheet, f64), l: &Laying) -> Vec<&'a Face> {
    let legs = l.pieces.iter().filter(|(x, _)| x.round.is_none());
    let legs: Vec<&Face> = legs
        .flat_map(|(_, p)| p.iter().filter_map(|&i| brep.faces.get(i)))
        .collect();
    let free = |f: &&Face| {
        piece_of(l, f.id).is_none()
            && inside(brep, sh, f).is_none()
            && !legs.iter().any(|g| is_behind(g, f, sh.thickness))
    };
    let faces = sh.skins.iter().filter_map(|&i| brep.faces.get(i));
    faces.filter(free).collect()
}

/// Whether too much of the sheet stays behind both of its skins.
pub(super) fn left_over(part: (&Brep, &Sheet, f64), both: &[Laying], total: f64) -> bool {
    let left: Vec<Vec<usize>> = both
        .iter()
        .map(|l| loose(part, l).iter().map(|f| f.id).collect())
        .collect();
    let in_all = |f: &&Face| left.iter().all(|l| l.contains(&f.id));
    let area: f64 = part.0.faces.iter().filter(in_all).map(|f| f.area).sum();
    area > LEFT * total
}

/// Whether two legs run on into each other without a bend that the laying follows: the drawn corner
/// of a tray, or an inside round whose outside is not round about the same axis.
pub(super) fn joins_across(part: (&Brep, &Sheet, f64), l: &Laying) -> bool {
    let (brep, sh, _) = part;
    let is_leg = |i: &usize| l.pieces.get(*i).is_some_and(|(x, _)| x.round.is_none());
    let next = |i: usize| {
        let pairs = l.joined.iter().copied();
        pairs.filter_map(move |(a, b)| (a == i).then_some(b).or((b == i).then_some(a)))
    };
    let linked =
        |i: usize, j: usize| next(i).any(|n| n == j || !is_leg(&n) && next(n).any(|m| m == j));
    let apart = |legs: &[usize]| {
        let mut pairs = legs.iter().flat_map(|&i| legs.iter().map(move |&j| (i, j)));
        pairs.any(|(i, j)| i < j && !linked(i, j))
    };
    let legs_at = |faces: &[usize], on: &dyn Fn(&Face) -> bool| -> Vec<usize> {
        let near = neighbours(brep, faces);
        let near = near.iter().filter_map(|&i| brep.faces.get(i));
        let near = near.filter(|f| f.kind == "plane" && on(f));
        near.filter_map(|f| piece_of(l, f.id))
            .filter(is_leg)
            .collect()
    };
    let mut left: Vec<usize> = loose(part, l).iter().map(|f| f.id).collect();
    while let Some(first) = left.pop() {
        // The loose faces that hang together.
        let mut group = vec![first];
        loop {
            let near = neighbours(brep, &group);
            let (more, rest): (Vec<usize>, Vec<usize>) =
                left.iter().partition(|i| near.contains(*i));
            left = rest;
            if more.is_empty() {
                break;
            }
            group.extend(more);
        }
        if apart(&legs_at(&group, &|_| true)) {
            return true;
        }
    }
    // The wall of a round relief at a corner is hollow too, but no leg runs on into it.
    let hollow = |f: &&Face| cylinder(f).is_some_and(|c| c.3) && inside(brep, sh, f).is_none();
    let mut rounds = brep.faces.iter().filter(hollow);
    rounds.any(|f| apart(&legs_at(&[f.id], &|g| touches(f, g))))
}

/// The triangles of the piece in the flat.
fn triangles(brep: &Brep, (laid, faces): &(Laid, Vec<usize>)) -> Vec<[Flat; 3]> {
    let faces = faces.iter().filter_map(|&i| brep.faces.get(i));
    let all = faces.flat_map(|f| {
        let at = |i: usize| f.vertices.get(i).map(|q: &V| laid.flat(*q));
        f.triangles
            .iter()
            .filter_map(move |t| Some([at(t[0])?, at(t[1])?, at(t[2])?]))
    });
    all.collect()
}

fn holds(t: &[Flat; 3], q: Flat) -> bool {
    let side = |a: Flat, b: Flat| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
    s.iter().all(|x| *x > 0.0) || s.iter().all(|x| *x < 0.0)
}

/// The corners of the box round the points.
fn frame(points: impl Iterator<Item = Flat>) -> (Flat, Flat) {
    points.fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), q| {
        (
            [0, 1].map(|k| lo[k].min(q[k])),
            [0, 1].map(|k| hi[k].max(q[k])),
        )
    })
}

fn apart((lo, hi): (Flat, Flat), (low, high): (Flat, Flat)) -> bool {
    (0..2).any(|k| hi[k] < low[k] || high[k] < lo[k])
}

/// The most cells of a [`Leg`] along each of its sides.
const CELLS: usize = 128;

/// A leg in the flat, with its triangles sorted into the cells of a grid: a sheet with many holes has
/// thousands of them, and a point is looked for in one cell only.
struct Leg {
    triangles: Vec<[Flat; 3]>,
    frame: (Flat, Flat),
    n: usize,
    /// The triangles that touch each cell.
    cells: Vec<Vec<usize>>,
}

impl Leg {
    fn new(triangles: Vec<[Flat; 3]>) -> Self {
        let n = (triangles.len() as f64).sqrt().ceil() as usize;
        let n = n.clamp(1, CELLS);
        let mut leg = Leg {
            frame: frame(triangles.iter().flatten().copied()),
            triangles,
            n,
            cells: vec![Vec::new(); n * n],
        };
        for (i, t) in leg.triangles.iter().enumerate() {
            let (lo, hi) = frame(t.iter().copied());
            let (lo, hi) = (leg.cell(lo), leg.cell(hi));
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    if let Some(c) = leg.cells.get_mut(x * n + y) {
                        c.push(i);
                    }
                }
            }
        }
        leg
    }

    /// The cell of a point; one outside the leg has the nearest cell.
    fn cell(&self, q: Flat) -> [usize; 2] {
        let (lo, hi) = self.frame;
        [0, 1].map(|k| {
            let at = (q[k] - lo[k]) / (hi[k] - lo[k]).max(f64::MIN_POSITIVE);
            ((at * self.n as f64).max(0.0) as usize).min(self.n - 1)
        })
    }

    fn holds(&self, q: Flat) -> bool {
        let [x, y] = self.cell(q);
        let near = self.cells.get(x * self.n + y);
        let mut near = near.into_iter().flatten();
        near.any(|&i| self.triangles.get(i).is_some_and(|t| holds(t, q)))
    }
}

/// Whether two legs lie on each other in the flat by more than the thickness `t`.
pub(super) fn laps(brep: &Brep, l: &Laying, t: f64) -> bool {
    let legs = l.pieces.iter().filter(|(x, _)| x.round.is_none());
    let legs: Vec<Leg> = legs.map(|p| Leg::new(triangles(brep, p))).collect();
    // Well inside the leg: the point and four points round it.
    let within = |leg: &Leg, q: Flat| {
        let round = [[0.0, 0.0], [t, 0.0], [-t, 0.0], [0.0, t], [0.0, -t]];
        let mut round = round.iter().map(|r| [q[0] + r[0], q[1] + r[1]]);
        round.all(|q| leg.holds(q))
    };
    let points = |x: &[Flat; 3]| -> Vec<Flat> {
        let n = STEPS as f64;
        let at = |i: usize, j: usize| {
            // A little off the lines of the mesh, where a point is in no triangle.
            let (u, v) = ((i as f64 + 0.31) / n, (j as f64 + 0.37) / n);
            [0, 1].map(|k| x[0][k] + u * (x[1][k] - x[0][k]) + v * (x[2][k] - x[0][k]))
        };
        let all = (0..STEPS).flat_map(|i| (0..STEPS - i).map(move |j| (i, j)));
        all.map(|(i, j)| at(i, j)).collect()
    };
    legs.iter().enumerate().any(|(i, a)| {
        let others = legs.iter().skip(i + 1);
        others
            .into_iter()
            .filter(|b| !apart(a.frame, b.frame))
            .any(|b| {
                let (small, large) = if a.triangles.len() < b.triangles.len() {
                    (a, b)
                } else {
                    (b, a)
                };
                let near = |x: &&[Flat; 3]| !apart(frame(x.iter().copied()), large.frame);
                let mut all = small.triangles.iter().filter(near).flat_map(points);
                all.any(|q| within(large, q) && within(small, q))
            })
    })
}
