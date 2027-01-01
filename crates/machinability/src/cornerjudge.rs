//! Whether an upright inside edge is a corner that the smallest tool cannot make, by what the tool
//! leaves in it (CamCraftLabs#1635, CamCraftLabs#1636).
//! Provenance: our own code and our own limits (docs/decisions/1635-corners.md).

use crate::brep::Edge;
use crate::cornergeo::{self, Wall};
use crate::cornerroom::Rooms;

/// A corner counts when the smallest tool leaves at least this much material in it, in mm: a wall
/// that bends by a few degrees is milled within any usual tolerance. Our own number
/// (docs/decisions/1356-open-corner.md, docs/decisions/1635-corners.md).
pub const LEFT: f64 = 0.1;
/// A closed corner that turns by more than this counts however little the tool leaves, in degrees:
/// 60 is the corner of a hexagon, which something has to fit into; 45, that of an octagon, can be a
/// round wall drawn with flats. Our own number (docs/decisions/1635-corners.md).
pub const REAL_CORNER: f64 = 50.0;
/// A corner of that turn between flat walls that is drawn in small flats counts in the same way when
/// the tool leaves at least this share of what it leaves without the flats. In a round of radius r
/// it leaves the share 1 - r/R, so one of more than a quarter of the radius of the tool is none. Our
/// own number (docs/decisions/1635-corners.md).
const SHARE: f64 = 0.75;
/// The walls after a short flat make the corner another one when the tool leaves more than this many
/// times what the two walls beside it make it leave.
const MORE: f64 = 1.1;
/// A round that is drawn in flats is right when a tool in the round itself leaves at most this much,
/// in mm: the drawing in flats of unequal length does not give the round better. Our own number
/// (docs/decisions/1635-corners.md).
const RIGHT: f64 = 0.02;
/// Two walls that turn by more than this are those of a slot, not of one corner, in degrees.
const HELD: f64 = 175.0;
/// The share above 1 that is still rounding.
const FIT: f64 = 1e-3;
/// How far the tool is looked for in a corner that it does not get near to, in radii: two walls that
/// turn by [`HELD`] leave less than this, 1 / cos(87.5 degrees) - 1 = 21.93.
const FAR: f64 = 22.0;

/// A corner that counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend {
    /// The tool leaves less than [`LEFT`] in it.
    pub little: bool,
    /// The two walls that hold the tool off, when a wall beside the corner is too short for it.
    pub short: Option<[usize; 2]>,
}

/// What the edge `e` between `walls` is for a tool of radius `r`; none when it is no corner for it.
/// `reached`: whether a tool along the edge reaches both walls; no others are then looked for.
pub fn judge(
    rooms: &Rooms,
    e: &Edge,
    walls: &[Wall; 2],
    r: f64,
    reached: impl Fn() -> bool,
) -> Option<Bend> {
    let alone = cornergeo::left(walls, r);
    let turn = cornergeo::turn(walls);
    let near = LEFT.max(MORE * alone);
    let room = rooms.at(e, walls, r, [0.0, near]);
    // The usual corner: both walls go on past the place where the tool touches them.
    if alone >= LEFT && room.wide(r * (turn / 2.0).tan()) {
        return Some(Bend {
            little: false,
            short: None,
        });
    }
    let place = room.nearest(near);
    let left = place.map_or(f64::MAX, |p| p.left);
    let whole = turn.to_degrees() >= REAL_CORNER;
    let flat = walls.iter().all(|w| w.bend == 0.0);
    if alone < LEFT && left < LEFT {
        let drawn = flat && place.is_some_and(|p| p.turn >= REAL_CORNER && p.share(r) >= SHARE);
        if !whole && !drawn {
            return None;
        }
    } else if alone < LEFT && !whole && room.fits_round(RIGHT) {
        // The flats of a right round, not a corner, hold the tool off, also when it has no place
        // between them: a hole of the size of the tool.
        return None;
    }
    // A tool that has no place near by is looked for further away: the walls that hold it there may
    // still be those of this corner.
    let far = || rooms.beyond(e, walls, r, [near, FAR * r]);
    let short = (left > MORE * alone).then(|| {
        let own = [e.faces[0], e.faces[1]];
        if reached() {
            return own;
        }
        let held = place.or_else(far).filter(|p| p.turn < HELD);
        // Two walls that meet leave no more than their own corner does; any others are not of it.
        let held = held.filter(|p| p.share(r) <= 1.0 + FIT);
        held.map_or(own, |p| p.faces)
    });
    Some(Bend {
        little: alone.max(left) < LEFT,
        short,
    })
}

#[cfg(test)]
#[path = "cornerjudge_tests.rs"]
mod tests;
