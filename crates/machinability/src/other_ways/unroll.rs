//! One skin of a bent sheet laid flat (CamCraftLabs#1296): each flat leg keeps its size, and each
//! bend counts as its angle times the radius of the neutral axis. A skin that comes back to its
//! start is a frame or a tube: no flat piece can be bent to it without a joined seam.
//! Provenance: our own geometry. The bend allowance is plain arc length, angle x (R + k x t).

use super::flat_piece::{joins_across, laps, left_over};
use super::laid::{Laying, from_leg, from_roll, inside, lay, round_pieces, touches};
use super::rings::{is_loop, is_tube};
use crate::brep::{Brep, Face};
use crate::checks::waste::{hull, rect_sides};
use crate::sheet::{Sheet, neighbours, wall_pieces};

/// Two surfaces touch within this, in mm.
pub(super) const ON: f64 = 0.02;
/// The unrolled skin is at least this share of the whole surface, or a leg was missed: one of the
/// two skins of a sheet is nearly half of it. Our own number.
const SKIN: f64 = 0.35;
/// A plate with no flat leg is rolled when its tightest inside radius is at least this many
/// thicknesses, and else bent like a strip (CamCraftLabs#1335). Our own number.
const ROLLED: f64 = 20.0;

/// What the skin of a bent sheet is. Only [`Skin::Curved`] and [`Skin::Flat`] come from one flat piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// It comes back to its start (a frame, a tube, or walls that meet at a corner without a cut), or
    /// it would lie on itself in the flat.
    Closed,
    /// Wide bends only, with no flat leg: a plate to be rolled.
    Curved,
    /// The flat piece: thickness, width and length in mm.
    Flat([f64; 3]),
    /// The unrolling does not reach the whole sheet.
    Unclear,
}

impl Skin {
    /// Whether the part can be bent or rolled from one flat piece.
    pub fn is_one_piece(self) -> bool {
        matches!(self, Skin::Curved | Skin::Flat(_))
    }
}

/// One skin of the sheet unrolled, with the neutral axis `k` thicknesses from the inside of each
/// bend, and the least rectangle round it.
pub fn skin(brep: &Brep, sh: &Sheet, k: f64) -> Skin {
    let bent = |f: &Face| inside(brep, sh, f).is_some();
    let mut rolls: Vec<Vec<usize>> = Vec::new();
    for f in brep.faces.iter().filter(|f| bent(f)) {
        if !rolls.iter().any(|p| p.contains(&f.id)) {
            rolls.push(round_pieces(brep, f));
        }
    }
    if rolls.iter().any(|p| is_tube(brep, p)) {
        return Skin::Closed;
    }
    let mut legs: Vec<&Face> = Vec::new();
    for p in &rolls {
        let near = neighbours(brep, p);
        let on = |g: &&Face| {
            let mut f = p.iter().filter_map(|&i| brep.faces.get(i));
            f.any(|f| touches(f, g))
        };
        legs.extend(near.iter().filter_map(|&i| brep.faces.get(i)).filter(on));
    }
    let first = legs.into_iter().max_by(|a, b| a.area.total_cmp(&b.area));
    // The other skin of the same leg: a corner may be round on one side only.
    let behind = first.and_then(|f| {
        let backs = |g: &&Face| crate::sheet_skins::is_behind(f, g, sh.thickness);
        let back = brep.faces.iter().filter(backs);
        let back = back.max_by(|a, b| a.area.total_cmp(&b.area))?;
        Some((from_leg(back)?, wall_pieces(brep, back)))
    });
    let start = if let Some(first) = first {
        from_leg(first).map(|l| (l, wall_pieces(brep, first)))
    } else {
        if is_loop(brep, &rolls) {
            return Skin::Closed;
        }
        let inside = sh.bends.iter().filter_map(|b| brep.faces.get(b.0)?.radius);
        if inside.fold(f64::MAX, f64::min) >= ROLLED * sh.thickness {
            return Skin::Curved;
        }
        // From the largest bend: the narrow inside skin of a short strip is too small a share.
        let area = |p: &Vec<usize>| -> f64 {
            let faces = p.iter().filter_map(|&i| brep.faces.get(i));
            faces.map(|f| f.area).sum()
        };
        let largest = rolls.into_iter().max_by(|a, b| area(a).total_cmp(&area(b)));
        let pieces = largest.unwrap_or_default();
        from_roll(brep, sh, k, &pieces).map(|l| (l, pieces))
    };
    let Some(start) = start else {
        return Skin::Unclear;
    };
    let part = (brep, sh, k);
    let Some(front) = lay(part, start) else {
        return Skin::Closed;
    };
    let whole = |l: &Laying| !joins_across(part, l) && !laps(brep, l, sh.thickness);
    let back = behind.map(|b| lay(part, b));
    let mut both = vec![front];
    match back {
        Some(None) => return Skin::Closed,
        Some(Some(back)) => both.push(back),
        None => {}
    }
    if !both.iter().all(whole) {
        return Skin::Closed;
    }
    let total: f64 = brep.faces.iter().map(|f| f.area).sum();
    // The size is that of the skin that reaches more of the sheet: only one of them runs on into a hem.
    let area = |l: &Laying| -> f64 {
        let faces = l.pieces.iter().flat_map(|(_, p)| p);
        faces
            .filter_map(|&i| brep.faces.get(i))
            .map(|f| f.area)
            .sum()
    };
    let more = both.iter().max_by(|a, b| area(a).total_cmp(&area(b)));
    let Some(more) = more else {
        return Skin::Unclear;
    };
    let mut points: Vec<(f64, f64)> = Vec::new();
    for (from, faces) in &more.pieces {
        for f in faces.iter().filter_map(|&i| brep.faces.get(i)) {
            let flat = f.vertices.iter().map(|q| from.flat(*q));
            points.extend(flat.map(|q| (q[0], q[1])));
        }
    }
    match rect_sides(&hull(&points)) {
        Some([w, l]) if area(more) >= SKIN * total && !left_over(part, &both, total) => {
            Skin::Flat([sh.thickness, w, l])
        }
        _ => Skin::Unclear,
    }
}
