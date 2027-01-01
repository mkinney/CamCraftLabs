//! Small holes that open on the flat floor or on a flat step of a wider bore, or on the floor of a
//! blind slot. Provenance: our own code on `stepgen`.

use super::bore::{Frame, back};
use super::{Bore, Cut, DOWN, Loop, Piece, Work};
use crate::stepgen::{P, X, Z};

/// A small hole in the floor or in a step of the wide bore.
#[derive(Clone, Debug)]
pub struct Small {
    pub at: [f64; 2],
    /// The step it opens on, as the piece of the wall of the wide bore; `None`: its floor.
    pub step: Option<usize>,
    /// Its depths count as those of the wide bore; its mouth is as deep as that floor.
    pub bore: Bore,
    /// The radius of a round at its mouth, 0 for none: the floor lies that much past the end of `bore`.
    pub round: f64,
}

/// A block with a wide bore and the small holes in it.
#[derive(Clone)]
pub struct Floored {
    pub size: P,
    /// The side near x = 0, as for `sided`: where it starts, and its pieces.
    pub side: (f64, Vec<Piece>),
    pub at: [f64; 2],
    pub wide: Bore,
    pub from_top: bool,
    pub small: Vec<Small>,
    /// The other holes.
    pub more: Vec<Cut>,
}

/// The STEP text of the part.
pub fn floored(c: &Floored) -> String {
    let mut w = Work::new(0.0);
    for cut in &c.more {
        w.cut(cut, c.size);
    }
    let out = if c.from_top { Z } else { DOWN };
    let mut opens = Vec::new();
    for s in &c.small {
        let o = [s.at[0], s.at[1], 0.0];
        let (mouth, through) = w.small(Frame { o, out, x: X }, &s.bore, s.round);
        opens.push((s.step, mouth));
        let far = if c.from_top {
            &mut w.bottom
        } else {
            &mut w.top
        };
        far.extend(through);
    }
    w.in_floors = opens;
    w.upright(c.at, &c.wide, c.from_top);
    w.outlined(c.size, c.side.0, &c.side.1);
    w.s.text(&w.faces)
}

/// A block with a blind slot along x from its top down to `floor`, the middles of its ends at `x`
/// (the same y), its radius `r`, and small holes in its floor.
pub fn slotted(
    size: P,
    (x, y, r): ([f64; 2], f64, f64),
    floor: f64,
    small: &[([f64; 2], Bore)],
) -> String {
    let mut w = Work::new(0.0);
    let mut opens = Vec::new();
    for (at, bore) in small {
        let o = [at[0], at[1], 0.0];
        let (mouth, through) = w.small(Frame { o, out: Z, x: X }, bore, 0.0);
        opens.push(mouth);
        w.bottom.extend(through);
    }
    // The walls are those of a slot right through; its lower mouth is the edge of the floor.
    w.slot_from(x, y, r, [floor, size[2]]);
    let edge = w.bottom.pop().unwrap_or_default();
    let plane = w.s.plane([x[0], y, floor], Z, X);
    w.side(plane, edge, &opens);
    w.outlined(size, 0.0, &[Piece::Line([0.0, size[2]])]);
    w.s.text(&w.faces)
}

impl Work {
    /// The faces of a small hole: the loop of its mouth in the face that it opens on, and that of its
    /// other end when it goes right through.
    fn small(&mut self, f: Frame, bore: &Bore, round: f64) -> (Loop, Option<Loop>) {
        let (mouth, through) = self.round_mouth(f, bore, round);
        (back(&mouth), through)
    }
}
