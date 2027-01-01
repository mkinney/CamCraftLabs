//! What a round tool leaves in an inside corner (CamCraftLabs#1636): its middle is put as near to
//! the corner as it gets while the whole tool is clear of all the walls round it. So the room of the
//! tool decides, not the bends of the walls: small flats, bends to the outside, rounded points and
//! split walls need no cases of their own.
//! Provenance: our own plane geometry. The nearest free place is one where the tool touches two
//! walls, or the nearest one on its path along a single wall.

use crate::brep::{Brep, Edge};
use crate::cornergeo::Wall;
use crate::cornerpath::{P, Shape, TINY, apart, dot2, plus, size};
use crate::cornersearch::Search;
use crate::cornersection::{Piece, Plane, Section};
use std::cell::Cell;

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
    /// How many walls and pairs of paths were looked at, for the tests.
    pub work: Cell<usize>,
}

/// The walls round one corner, which is the origin.
pub struct Room<'a> {
    pieces: Vec<Piece>,
    /// The ways that the walls at the corner look to; not that of one that stands out, since the
    /// tool can go round it.
    front: Vec<P>,
    r: f64,
    /// The tool has no place where it leaves less than this, in mm.
    least: f64,
    work: &'a Cell<usize>,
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
            work: Cell::new(0),
        }
    }

    /// The room at the edge `e` between `walls` for a tool of radius `r` that leaves from `least` up
    /// to `most`.
    pub fn at(&self, e: &Edge, walls: &[Wall; 2], r: f64, [least, most]: [f64; 2]) -> Room<'_> {
        let plane = Plane::new(e, walls[0].normal);
        let own = e.faces.first().copied().unwrap_or(0);
        let front = walls.iter().filter(|w| w.bend >= 0.0);
        Room {
            pieces: self.section.walls(&plane, own, 2.0 * r + most),
            front: front.map(|w| plane.way(w.normal)).collect(),
            r: r - FIT,
            least,
            work: &self.work,
        }
    }

    /// The nearest place of a tool that has none where it leaves less than `near`: looked for
    /// further and further away, up to `far`, while a way is open from the corner.
    pub fn beyond(
        &self,
        e: &Edge,
        walls: &[Wall; 2],
        r: f64,
        [near, far]: [f64; 2],
    ) -> Option<Place> {
        let mut least = near;
        while least < far {
            let most = (2.0 * least + r).min(far);
            let room = self.at(e, walls, r, [least, most]);
            if room.closed() {
                return None;
            }
            if let Some(place) = room.nearest(most) {
                return Some(place);
            }
            least = most;
        }
        None
    }
}

impl Room<'_> {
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

    /// True when the tool leaves at most `most` once each flat of a round is the round itself. The
    /// tool may have no place between the flats as they are drawn.
    pub fn fits_round(&self, most: f64) -> bool {
        !self.closed()
            && self
                .free(&rounds(&self.pieces, RIGHT * self.r), most)
                .is_some()
    }

    /// The free place for the middle of the tool that is nearest to the corner.
    fn free(&self, pieces: &[Piece], most: f64) -> Option<P> {
        let from = self.r + self.least - TINY;
        self.search(pieces).nearest(from, self.r + most)
    }

    /// True when walls close off every way out of the corner before the tool has a place.
    fn closed(&self) -> bool {
        self.search(&self.pieces).closed(self.r + self.least - TINY)
    }

    fn search<'b>(&'b self, pieces: &'b [Piece]) -> Search<'b> {
        Search {
            walls: pieces.iter().map(|p| &p.shape).collect(),
            front: &self.front,
            r: self.r,
            work: self.work,
        }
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
