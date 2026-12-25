//! Which of two pairs of faces the jaws of a vise belong on: each pair with its contact, weighed
//! against the others (CamCraftLabs#1084, CamCraftLabs#1202, CamCraftLabs#1262).
//! Provenance: our own rules (docs/decisions/1084-hold-ways.md, docs/decisions/1262-firm-grip-fill.md).

use crate::pair::{Pair, SOLID, TOL};

/// A pair that holds all of the part gives way only to one with more than this many times its contact,
/// and so does a firm pair (see `Weighed`) to one that is not firm.
const WHOLE: f64 = 2.0;
/// A pair low on the part that touches `SOME` of it gives way to one that this vise cannot take now
/// (it is too far apart, or a later setup cuts it) only when that one has more than this many times
/// its contact.
const AWAY: f64 = 4.0;
/// Any other pair gives way to one that a later setup cuts only for more than this many times its
/// contact: the stock is still on that one.
const STOCK: f64 = 2.0;

/// When jaws can close on a pair: in this vise, only in a larger one, or not in this setup, because
/// a later one cuts it.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub(crate) enum When {
    Now,
    Larger,
    Later,
}

/// A pair with its contact, to compare with the others.
pub(crate) struct Weighed<'a> {
    pub pair: &'a Pair,
    pub when: When,
    /// The contact that has material behind it.
    pub area: f64,
    /// The height that the jaws touch.
    pub high: f64,
    /// The stretch the lands that count together reach over, the gaps included.
    pub stretch: f64,
    /// No higher above the end that the part stands on than the jaws are apart, they touch `SOME` of
    /// the part along them.
    pub low: bool,
    /// There they touch `SPAN` of the part, and `SMALL` of its height, and the contact is solid.
    pub whole: bool,
    pub hollow: bool,
    /// This vise takes it, it is low, over `SMALL` of the height, and not hollow.
    pub firm: bool,
    /// How much of the box round the lands that count they fill (CamCraftLabs#1262).
    pub fill: f64,
}

impl Weighed<'_> {
    /// `other` has so much more contact that the jaws do not belong on this pair. With `fills`, a firm
    /// pair that is mostly air has to fill its box as well as the other to count more.
    pub fn gives_way(&self, other: &Weighed, fills: bool) -> bool {
        // Of two pairs of the same class, one firm and one not, the contact of the firm one counts
        // `WHOLE` times: it stays, or wins, unless the other has more than that (CamCraftLabs#1202).
        // A firm pair that fills less than `SOLID` of its box, and less than the other fills of its
        // own, is the emptier rim of the two: its contact counts once (CamCraftLabs#1262).
        if self.when == other.when && self.firm != other.firm {
            let worth = |p: &Weighed, against: &Weighed| {
                let full = !fills || p.fill + TOL >= against.fill.min(SOLID);
                p.area * if p.firm && full { WHOLE } else { 1.0 }
            };
            return worth(other, self) > worth(self, other) + TOL;
        }
        let times = match (other.when > self.when, self.whole, self.low) {
            (true, true, _) => return false,
            (true, _, true) => AWAY,
            (true, _, false) if other.when == When::Later => STOCK,
            (false, true, _) => WHOLE,
            _ => 1.0,
        };
        other.area > times * self.area + TOL
    }
}

/// The first of `left`, all of one class, that gives way to no other. The fill is compared between two
/// pairs at a time, so three pairs can each give way to the next in a circle. Then the count of
/// CamCraftLabs#1202 alone decides, which always leaves one: a part with pairs to grip has a grip.
pub(crate) fn best<'a, 'b>(left: &[&'a Weighed<'b>]) -> Option<&'a Weighed<'b>> {
    [true, false].into_iter().find_map(|fills| {
        let stays = |p: &&&Weighed| !left.iter().any(|q| p.gives_way(q, fills));
        left.iter().find(stays).copied()
    })
}

#[cfg(test)]
#[path = "weighed_tests.rs"]
mod tests;
