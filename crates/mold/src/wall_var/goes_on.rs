//! MOLD-WALL-VAR (CamCraftLabs#1578): whether the part goes on past the end of a chord as a wall a
//! little thinner than the land, and not as the end's own face turned at a corner or a thin lap lip
//! at its foot.
//! Provenance: our own geometry; the shares are our own choices, measured on the parts of
//! CamCraftLabs#1578 and of the review of CamCraftLabs#1572 at cbd5f56b.

use super::skin::Skins;
use super::{LIKE_MOST, Part, SAME_LENGTH};
use machinability::geom::{V, add, scale};

/// The wall under the end of a chord is the part going on with its own thickness when it is between
/// these shares of the land's measure `t` (our own choice, measured on CamCraftLabs#1578): the bar
/// that goes on past a raised section in its middle is 0.61 to 0.79 of the section there, and the
/// thickest lap lip at the foot of a tapered end is 0.38 of the end (review of CamCraftLabs#1572 at
/// cbd5f56b). The upper share is the land thinner than the wall by at least LIKE_MOST, as a thinner
/// wall is asked elsewhere (`taper::Pairs::joins`).
pub(super) const GOES_ON: (f64, f64) = (0.6, 1.0 - LIKE_MOST);

/// True when some face of the part lies under the end of a chord at `x` from `at` along `d`
/// (outward normal `n`): the way down from just there meets a face, whatever the face is -- the
/// part going on, the end's own face turned at a corner, or a lap lip at its foot. `below` asks
/// whether what lies under an end is the part going on as a wall; this one asks only whether
/// anything lies there, to drop a chord that cut a corner of the part and left it at its side
/// (CamCraftLabs#1589).
pub(super) fn beneath(p: &Part, (at, n, d): (V, V, V), x: f64) -> bool {
    let q = add(at, scale(d, x));
    p.mesh.hit(q, scale(n, -1.0)).is_some()
}

/// True when the part goes on past the end of the chord at `x` from `at` along `d` (outward normal
/// `n`): under that end lies a wall whose thickness is between the shares of `GOES_ON` of `t`, and
/// it is not the end's own face turned at a corner -- an end face that leans out is beside the land
/// (`Skins::beside`) -- nor a thin lap lip at its foot (CamCraftLabs#1578).
pub(super) fn below(
    p: &Part,
    skins: &Skins,
    skin: usize,
    (at, n, d): (V, V, V),
    x: f64,
    t: f64,
) -> bool {
    let down = scale(n, -1.0);
    let q = add(at, scale(d, x));
    let Some((near, k)) = p.mesh.hit(q, down) else {
        return false;
    };
    let Some(entry) = p.mesh.tris.get(k) else {
        return false;
    };
    if skins.beside(skin).any(|h| h == skins.of(entry.face)) {
        return false;
    }
    let top = add(q, scale(down, near));
    let Some((far, _)) = p.mesh.hit(add(top, scale(down, SAME_LENGTH)), down) else {
        return false;
    };
    let thick = far + SAME_LENGTH;
    thick >= GOES_ON.0 * t - SAME_LENGTH && thick <= GOES_ON.1 * t + SAME_LENGTH
}
