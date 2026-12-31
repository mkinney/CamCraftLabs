//! What a round tool leaves in an inside corner (CamCraftLabs#1636): its middle is put as near to
//! the corner as it gets while the whole tool is clear of all the walls round it. So the room of the
//! tool decides, not the bends of the walls: small flats, bends to the outside, rounded points and
//! split walls need no cases of their own.
//! Provenance: our own plane geometry. The nearest free place is one where the tool touches two
//! walls, or the nearest one on its path along a single wall.

use crate::brep::{Brep, Edge};
use crate::cornergeo::Wall;
use crate::cornerpath::{P, Path, Shape, TINY, apart, both, dot2, plus, size};
use crate::cornersection::{Piece, Plane, Section};

/// The tool counts as this much smaller, in mm, so that one as wide as its slot has room in it.
const FIT: f64 = 1e-4;
/// Two walls meet where their ends are nearer than this, in mm.
const MEET: f64 = 1e-5;
/// A flat can be one of a right round when that round has at most this many times the radius of the
/// tool. In a larger one the tool touches the two flats at each bend, so they say what it leaves.
const RIGHT: f64 = 1.25;

/// The walls of a part, for the room beside its corners.
pub struct Rooms<'a> {
    section: Section<'a>,
}

/// The walls round one corner, which is the origin.
pub struct Room {
    pieces: Vec<Piece>,
    /// The ways that the walls at the corner look to; not that of one that stands out, since the
    /// tool can go round it.
    front: Vec<P>,
    r: f64,
}

/// The place of the tool that is nearest to the corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// What it leaves in the corner, in mm.
    pub left: f64,
    /// The faces of the two walls that hold it off, and the turn between them in degrees.
    pub faces: [usize; 2],
    pub turn: f64,
}

impl Place {
    /// The share of what a tool of radius `r` leaves between the same two walls when nothing lies
    /// between them.
    pub fn share(&self, r: f64) -> f64 {
        let whole = 1.0 / (self.turn.to_radians() / 2.0).cos() - 1.0;
        self.left / (r * whole).max(TINY)
    }
}

impl<'a> Rooms<'a> {
    pub fn new(brep: &'a Brep) -> Rooms<'a> {
        Rooms {
            section: Section::new(brep),
        }
    }

    /// The room at the edge `e` between `walls` for a tool of radius `r` that leaves up to `most`.
    pub fn at(&self, e: &Edge, walls: &[Wall; 2], r: f64, most: f64) -> Room {
        let plane = Plane::new(e, walls[0].normal);
        let own = e.faces.first().copied().unwrap_or(0);
        let front = walls.iter().filter(|w| w.bend >= 0.0);
        Room {
            pieces: self.section.walls(&plane, own, 2.0 * r + most),
            front: front.map(|w| plane.way(w.normal)).collect(),
            r: r - FIT,
        }
    }
}

impl Room {
    /// True when both walls at the corner are flat and go on for at least `width`.
    pub fn wide(&self, width: f64) -> bool {
        let long = |p: &&Piece| {
            let [a, b] = p.shape.ends();
            let flat = matches!(p.shape, Shape::Line { .. });
            flat && size(a).min(size(b)) < MEET && apart(a, b) >= width - FIT
        };
        self.pieces.iter().filter(long).count() == 2
    }

    /// The nearest place of the tool, when it leaves at most `most` there.
    pub fn nearest(&self, most: f64) -> Option<Place> {
        let c = self.free(&self.pieces, most)?;
        // The walls that the tool touches there; the two with the widest turn hold it.
        let touched: Vec<(usize, P)> = self
            .pieces
            .iter()
            .map(|p| (p.face, plus(c, -1.0, p.shape.nearest(c))))
            .filter(|(_, to)| size(*to) < self.r + MEET)
            .collect();
        let mut out = Place {
            left: size(c) - self.r,
            faces: [touched.first()?.0; 2],
            turn: 0.0,
        };
        for (i, (f, a)) in touched.iter().enumerate() {
            for (g, b) in &touched[i + 1..] {
                let turn = dot2(*a, *b) / (size(*a) * size(*b));
                let turn = turn.clamp(-1.0, 1.0).acos().to_degrees();
                if turn > out.turn {
                    (out.turn, out.faces) = (turn, [*f, *g]);
                }
            }
        }
        Some(out)
    }

    /// True when the tool leaves at most `most` once each flat of a round is the round itself.
    pub fn fits_round(&self, most: f64) -> bool {
        self.free(&rounds(&self.pieces, RIGHT * self.r), most)
            .is_some()
    }

    /// The free place for the middle of the tool that is nearest to the corner.
    fn free(&self, pieces: &[Piece], most: f64) -> Option<P> {
        let r = self.r;
        let near: Vec<&Shape> = pieces
            .iter()
            .map(|p| &p.shape)
            .filter(|s| size(s.nearest([0.0; 2])) <= 2.0 * r + most)
            .collect();
        let mut ends: Vec<P> = Vec::new();
        for p in near.iter().flat_map(|s| s.ends()) {
            if !ends.iter().any(|q| apart(p, *q) < TINY) {
                ends.push(p);
            }
        }
        let round = |centre: &P| Path::Circle {
            centre: *centre,
            radius: r,
        };
        let paths: Vec<Path> = near
            .iter()
            .filter_map(|s| s.path(r))
            .chain(ends.iter().map(round))
            .filter(|p| p.off() <= r + most)
            .collect();
        let mut places: Vec<(f64, P)> = Vec::new();
        let mut add = |c: Option<P>| {
            if let Some(c) = c
                && (r - TINY..=r + most).contains(&size(c))
            {
                places.push((size(c), c));
            }
        };
        for (i, a) in paths.iter().enumerate() {
            add(a.foot());
            for b in &paths[i + 1..] {
                both(a, b).into_iter().for_each(&mut add);
            }
        }
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let clear = |c: P| near.iter().all(|s| apart(s.nearest(c), c) >= r - TINY);
        // In the open in front of the corner, with no wall between.
        let seen = |c: P| {
            self.front.iter().all(|n| dot2(*n, c) >= -TINY) && !near.iter().any(|s| s.hides(c))
        };
        let mut places = places.into_iter().map(|(_, c)| c);
        places.find(|c| clear(*c) && seen(*c))
    }
}

/// The pieces with each flat between two inside bends as the round that it is a chord of, up to the
/// radius `largest`. In a round drawn in equal chords each inner bend is the turn over a chord, and the first and the last bend
/// are half of it.
fn rounds(pieces: &[Piece], largest: f64) -> Vec<Piece> {
    let one = |(i, p): (usize, &Piece)| {
        let Shape::Line { a, b, normal } = p.shape else {
            return *p;
        };
        // How far the wall that meets this one at an end looks back over it.
        let bend = |at: P, other: P| {
            let away = plus(at, -1.0, other);
            let next = pieces.iter().enumerate().filter(|(j, _)| *j != i);
            next.flat_map(|(_, q)| [(q, 0), (q, 1)])
                .filter(|(q, k)| apart(q.shape.ends()[*k], at) < MEET)
                .find_map(|(q, k)| q.shape.normal_at(k))
                .map_or(0.0, |n| {
                    (-dot2(n, away) / size(away)).atan2(dot2(n, normal))
                })
        };
        let (s, t) = (bend(a, b), bend(b, a));
        let turn = (2.0 * s).min(2.0 * t).min(s.max(t));
        if !(1e-6..1.5).contains(&turn) || apart(a, b) > 2.0 * largest * (turn / 2.0).sin() {
            return *p;
        }
        Piece {
            face: p.face,
            shape: Shape::round(a, b, normal, turn),
        }
    };
    pieces.iter().enumerate().map(one).collect()
}
