//! Writes test parts with holes as STEP text, for tests/hole_walls.rs: a block (its side x = 0 may
//! lean) or a round bar or cone, 10 to 30 mm high, with upright holes of any stepped or conical
//! outline, a slot with two round ends, and one level hole along X. Provenance: our own code on
//! `stepgen`; the entities are those of ISO 10303-42.

mod bore;
mod crossing;
mod drafted;
mod floor;
mod more;
mod round;
mod side;
mod sloped;

use crate::stepgen::{P, Step, X, Y, Z};
// Each test file takes some of these.
#[allow(unused_imports)]
pub use {
    bore::{Bore, End},
    crossing::{Crossed, crossed, slot_by_a_step},
    drafted::{Drafted, drafted},
    floor::{Floored, Small, floored, slotted},
    more::Rim,
    side::{Piece, sided},
    sloped::{Slope, on_a_cone, round_edged, sloped},
};

const DOWN: P = [0.0, 0.0, -1.0];

type Vertex = (usize, P);
type Loop = Vec<(usize, bool)>;

/// The outside of a part.
#[derive(Clone, Copy)]
pub enum Outside {
    /// x from 0 (`lean` more at the top) to `size[0]`, y from 0, z from 0.
    Block { size: P, lean: f64 },
    /// The same block; its side x = 0 is written as a B-spline surface.
    FreeSide { size: P },
    /// The block with a chamfer or a round between its top and its side x = 0.
    Rimmed { size: P, rim: Rim },
    /// The block whose side x = 0 is cut open by an upright hole at `at` with the radius `r`.
    Open { size: P, at: [f64; 2], r: f64 },
    /// The block whose upright edge at x = 0, y = 0 is round with the radius `r`.
    Cornered { size: P, r: f64 },
    /// Round about Z: the radius at the bottom and at the top, and the height.
    Round { r: [f64; 2], high: f64 },
}

/// What is cut out of it.
#[derive(Clone)]
pub enum Cut {
    /// An upright hole at (x, y): its outline (z, radius) from the bottom of the part to its top.
    Hole {
        at: [f64; 2],
        outline: Vec<[f64; 2]>,
    },
    /// An upright slot right through: the middles of its ends (the same y), and their radius.
    Slot { x: [f64; 2], y: f64, r: f64 },
    /// A level hole right through the block along X at (y, z).
    Level { y: f64, z: f64, r: f64 },
    /// A through hole of the radius `r` that leans by `lean` (radians) towards +x, at (x, y) at the
    /// bottom.
    Leaning { at: [f64; 2], r: f64, lean: f64 },
    /// A hole along Y right through a round bar, its axis at x = `off` and `z`.
    Cross { off: f64, z: f64, r: f64 },
    /// A blind hole with a flat end at `z`, from the top of the part or from its bottom.
    Blind {
        at: [f64; 2],
        r: f64,
        z: f64,
        from_top: bool,
    },
    /// The same with a drill point of 90 degrees, its tip at `z`.
    Drilled {
        at: [f64; 2],
        r: f64,
        z: f64,
        from_top: bool,
    },
    /// An upright bore with any end, from the top of the part or from its bottom.
    Bore {
        at: [f64; 2],
        bore: Bore,
        from_top: bool,
    },
    /// The same with a round of this radius between its wall and the face that it opens on, which
    /// lies that much past the end of `bore`.
    Rounded {
        at: [f64; 2],
        bore: Bore,
        round: f64,
        from_top: bool,
    },
    /// A bore along Y into a round bar, its axis at x = `off` and `z`.
    CrossBore { off: f64, z: f64, bore: Bore },
}

/// A plain hole of diameter `d` through a part `high` mm high.
pub fn plain(at: [f64; 2], d: f64, high: f64) -> Cut {
    let outline = vec![[0.0, d / 2.0], [high, d / 2.0]];
    Cut::Hole { at, outline }
}

/// A circle about `axis` as one edge from its vertex to itself.
fn ring(s: &mut Step, o: P, axis: P, x: P, r: f64) -> (usize, Vertex) {
    let v = s.vertex([0, 1, 2].map(|i| o[i] + r * x[i]));
    (s.arc(v, v, o, axis, x, r), v)
}

/// The wall between two rings about `axis`, the first one lower on it. `inside`: of a hole.
fn band(
    s: &mut Step,
    low: (P, f64),
    high: (P, f64),
    rings: [(usize, Vertex); 2],
    inside: bool,
) -> usize {
    holed_band(s, low, high, rings, inside, &[])
}

/// The same with the loops of cuts in it.
fn holed_band(
    s: &mut Step,
    low: (P, f64),
    high: (P, f64),
    rings: [(usize, Vertex); 2],
    inside: bool,
    cuts: &[Loop],
) -> usize {
    let axis = if rings[0].1.1[2] == rings[1].1.1[2] {
        X
    } else {
        Z
    };
    let x = if axis == X { Y } else { X };
    let tall: f64 = (0..3).map(|i| high.0[i] - low.0[i]).sum();
    let seam = s.line(rings[0].1, rings[1].1);
    let grows = (high.1 - low.1) / tall;
    let surface = if grows == 0.0 {
        s.cylinder(low.0, axis, x, low.1)
    } else if grows > 0.0 {
        s.cone(low.0, axis, x, low.1, grows.atan())
    } else {
        s.cone(
            high.0,
            [0, 1, 2].map(|i| -axis[i]),
            x,
            high.1,
            (-grows).atan(),
        )
    };
    let mut round = vec![
        (rings[0].0, true),
        (seam, true),
        (rings[1].0, false),
        (seam, false),
    ];
    if inside {
        round.reverse();
        round.iter_mut().for_each(|e| e.1 = !e.1);
    }
    let loops: Vec<&[(usize, bool)]> = std::iter::once(&round)
        .chain(cuts)
        .map(Vec::as_slice)
        .collect();
    s.face_with_holes(surface, !inside, &loops)
}

struct Work {
    s: Step,
    faces: Vec<usize>,
    /// The loops of the cuts in the top, the bottom, the left and the right side.
    top: Vec<Loop>,
    bottom: Vec<Loop>,
    left: Vec<Loop>,
    right: Vec<Loop>,
    /// Those in the round outside, and its radius at the bottom.
    skin: Vec<Loop>,
    bar: f64,
    /// The drillings that come out in the next bore: the piece of its wall, and their loops.
    drilled_into: (usize, Vec<Loop>),
    /// The holes that open on a step of the next bore (the piece of its wall) or on its floor.
    in_floors: Vec<(Option<usize>, Loop)>,
}

impl Work {
    fn new(bar: f64) -> Work {
        Work {
            s: Step::new(),
            faces: Vec::new(),
            top: Vec::new(),
            bottom: Vec::new(),
            left: Vec::new(),
            right: Vec::new(),
            skin: Vec::new(),
            bar,
            drilled_into: (0, Vec::new()),
            in_floors: Vec::new(),
        }
    }

    fn cut(&mut self, c: &Cut, size: P) {
        match c {
            Cut::Hole { at, outline } => self.hole(*at, outline),
            Cut::Slot { x, y, r } => self.slot_from(*x, *y, *r, [0.0, size[2]]),
            Cut::Leaning { at, r, lean } => self.leaning(*at, *r, *lean, size[2]),
            Cut::Cross { off, z, r } => self.cross(*off, *z, *r, self.bar),
            Cut::Blind { at, r, z, from_top } => {
                self.blind(*at, *r, *z, from_top.then_some(size[2]));
            }
            Cut::Drilled { at, r, z, from_top } => {
                self.drilled(*at, *r, *z, from_top.then_some(size[2]));
            }
            Cut::Bore { at, bore, from_top } => self.upright(*at, bore, *from_top),
            Cut::Rounded {
                at,
                bore,
                round,
                from_top,
            } => self.rounded(*at, bore, *round, *from_top),
            Cut::CrossBore { off, z, bore } => self.cross_bore(*off, *z, bore),
            Cut::Level { y, z, r } => {
                let ends = [[0.0, *y, *z], [size[0], *y, *z]];
                let rings = ends.map(|o| ring(&mut self.s, o, X, Y, *r));
                let wall = band(&mut self.s, (ends[0], *r), (ends[1], *r), rings, true);
                self.faces.push(wall);
                self.left.push(vec![(rings[0].0, true)]);
                self.right.push(vec![(rings[1].0, false)]);
            }
        }
    }

    fn hole(&mut self, at: [f64; 2], outline: &[[f64; 2]]) {
        let o = |z: f64| [at[0], at[1], z];
        let rings: Vec<(usize, Vertex)> = outline
            .iter()
            .map(|p| ring(&mut self.s, o(p[0]), Z, X, p[1]))
            .collect();
        for (p, r) in outline.windows(2).zip(rings.windows(2)) {
            let face = if p[0][0] == p[1][0] {
                // The step of a counterbore looks up when the hole is wider above it.
                let up = p[1][1] > p[0][1];
                let plane = self.s.plane(o(p[0][0]), if up { Z } else { DOWN }, X);
                let (wide, narrow) = if up {
                    (r[1].0, r[0].0)
                } else {
                    (r[0].0, r[1].0)
                };
                self.s
                    .face_with_holes(plane, true, &[&[(wide, up)], &[(narrow, !up)]])
            } else {
                let ends = [(o(p[0][0]), p[0][1]), (o(p[1][0]), p[1][1])];
                band(&mut self.s, ends[0], ends[1], [r[0], r[1]], true)
            };
            self.faces.push(face);
        }
        if let (Some(low), Some(high)) = (rings.first(), rings.last()) {
            self.bottom.push(vec![(low.0, true)]);
            self.top.push(vec![(high.0, false)]);
        }
    }

    fn slot_from(&mut self, x: [f64; 2], y: f64, r: f64, ends: [f64; 2]) {
        let s = &mut self.s;
        // Counter-clockwise seen from above: right end up, left end down.
        let corner = [[x[0], y - r], [x[1], y - r], [x[1], y + r], [x[0], y + r]];
        let at = |z: f64| corner.map(|c| [c[0], c[1], z]);
        let v = ends.map(|z| at(z).map(|p| s.vertex(p)));
        let level = [0, 1].map(|k| {
            let end = |x: f64| [x, y, ends[k]];
            [
                s.line(v[k][0], v[k][1]),
                s.arc(v[k][1], v[k][2], end(x[1]), Z, X, r),
                s.line(v[k][2], v[k][3]),
                s.arc(v[k][3], v[k][0], end(x[0]), Z, X, r),
            ]
        });
        let up = [0, 1, 2, 3].map(|i| s.line(v[0][i], v[1][i]));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let (surface, same) = match i {
                0 => (s.plane(v[0][0].1, Y, X), true),
                2 => (s.plane(v[0][2].1, [0.0, -1.0, 0.0], X), true),
                1 => (s.cylinder([x[1], y, 0.0], Z, X, r), false),
                _ => (s.cylinder([x[0], y, 0.0], Z, X, r), false),
            };
            let round = [
                (up[i], true),
                (level[1][i], true),
                (up[j], false),
                (level[0][i], false),
            ];
            self.faces.push(s.face(surface, same, &round));
        }
        self.bottom
            .push(level[0].iter().map(|e| (*e, true)).collect());
        self.top
            .push(level[1].iter().rev().map(|e| (*e, false)).collect());
    }

    fn side(&mut self, surface: usize, outer: Loop, inner: &[Loop]) {
        let loops: Vec<&[(usize, bool)]> = std::iter::once(&outer)
            .chain(inner)
            .map(Vec::as_slice)
            .collect();
        let face = self.s.face_with_holes(surface, true, &loops);
        self.faces.push(face);
    }

    fn block(&mut self, size: P, lean: f64, free: bool) {
        let [l, w, h] = size;
        let corner = |z: f64, x: f64| [[x, 0.0, z], [l, 0.0, z], [l, w, z], [x, w, z]];
        let s = &mut self.s;
        let b = corner(0.0, 0.0).map(|p| s.vertex(p));
        let t = corner(h, lean).map(|p| s.vertex(p));
        let round =
            |s: &mut Step, v: &[Vertex; 4]| [0, 1, 2, 3].map(|i| s.line(v[i], v[(i + 1) % 4]));
        let (eb, et) = (round(s, &b), round(s, &t));
        let ev = [0, 1, 2, 3].map(|i| s.line(b[i], t[i]));
        let long = lean.hypot(h);
        let out = [-h / long, 0.0, lean / long];
        let up = [lean / long, 0.0, h / long];
        let left = if free {
            let rows = vec![vec![b[3].1, t[3].1], vec![b[0].1, t[0].1]];
            s.bspline((1, 1), &rows, None)
        } else {
            s.plane(b[0].1, out, up)
        };
        let planes = [
            s.plane(b[0].1, [0.0, -1.0, 0.0], X),
            s.plane(b[1].1, X, Y),
            s.plane(b[2].1, Y, X),
            left,
        ];
        let (in_left, in_right) = (
            std::mem::take(&mut self.left),
            std::mem::take(&mut self.right),
        );
        for i in 0..4 {
            let j = (i + 1) % 4;
            let outer = vec![(eb[i], true), (ev[j], true), (et[i], false), (ev[i], false)];
            let inner: &[Loop] = match i {
                1 => &in_right,
                3 => &in_left,
                _ => &[],
            };
            self.side(planes[i], outer, inner);
        }
        self.ends(
            [[0.0; 3], [0.0, 0.0, h]],
            [
                eb.iter().rev().map(|e| (*e, false)).collect(),
                et.iter().map(|e| (*e, true)).collect(),
            ],
        );
    }

    fn round(&mut self, r: [f64; 2], high: f64) {
        let ends = [[0.0; 3], [0.0, 0.0, high]];
        let rings = [0, 1].map(|k| ring(&mut self.s, ends[k], Z, X, r[k]));
        let cuts = std::mem::take(&mut self.skin);
        let (low, up) = ((ends[0], r[0]), (ends[1], r[1]));
        let wall = holed_band(&mut self.s, low, up, rings, false, &cuts);
        self.faces.push(wall);
        self.ends(ends, [vec![(rings[0].0, false)], vec![(rings[1].0, true)]]);
    }

    /// The bottom and the top with the loops of the cuts.
    fn ends(&mut self, at: [P; 2], outer: [Loop; 2]) {
        let [low, high] = outer;
        let planes = [self.s.plane(at[0], DOWN, X), self.s.plane(at[1], Z, X)];
        let (bottom, top) = (
            std::mem::take(&mut self.bottom),
            std::mem::take(&mut self.top),
        );
        self.side(planes[0], low, &bottom);
        self.side(planes[1], high, &top);
    }
}

/// The STEP text of the part.
pub fn part(outside: Outside, cuts: &[Cut]) -> String {
    let mut w = Work::new(match outside {
        Outside::Round { r, .. } => r[0],
        _ => 0.0,
    });
    let size = match outside {
        Outside::Block { size, .. }
        | Outside::FreeSide { size }
        | Outside::Rimmed { size, .. }
        | Outside::Cornered { size, .. }
        | Outside::Open { size, .. } => size,
        Outside::Round { high, .. } => [0.0, 0.0, high],
    };
    for c in cuts {
        w.cut(c, size);
    }
    match outside {
        Outside::Block { size, lean } => w.block(size, lean, false),
        Outside::FreeSide { size } => w.block(size, 0.0, true),
        Outside::Rimmed { size, rim } => w.rimmed_block(size, rim),
        Outside::Cornered { size, r } => w.cornered_block(size, r),
        Outside::Open { size, at, r } => w.open_block(size, at, r),
        Outside::Round { r, high } => w.round(r, high),
    }
    let Work { s, faces, .. } = w;
    s.text(&faces)
}
