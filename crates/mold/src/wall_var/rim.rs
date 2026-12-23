//! MOLD-WALL-VAR (CamCraftLabs#1068): the nominal wall of the rule, and the rims and ledges whose
//! height along the pull is not a wall of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::skin::Skins;
use super::solid::Pairs;
use super::{PARALLEL, Part, SAME_LENGTH};
use crate::sample::Field;
use machinability::geom::{Mesh, V, add, dot, scale, sub, unit};

/// A face runs across the pull when its normal is within about 18 degrees of the pull axis (our
/// own choice): its wall measures run along the pull, and a narrow one of them is a rim or a ledge.
pub(super) const ACROSS: f64 = 0.95;
/// A skin of a measure thinner than the nominal wall is the narrow side of a rim only when it is at
/// most this many times as wide as the measure is high (our own choice, from the ruling on
/// CamCraftLabs#1080): a wider one is a thin flange, whose thickness is a wall.
const FLANGE: f64 = 1.5;

/// The nominal wall of this rule: the median of the wall measures whose two skins face each other
/// nearly parallel across the pull (CamCraftLabs#1068). The measures of a taper transition are left
/// out: a ray from a taper meets the face across at an angle and carries every thickness of the
/// taper, which pulls the median of the whole field off the wall the part is built of (the narrow
/// 1.05 mm edge of CamCraftLabs#1068 measured 0.74 mm at 1 mm samples). None when no sample faces
/// its ray back nearly parallel; then the caller's nominal stands.
pub(super) fn nominal(field: &Field) -> Option<f64> {
    let mut w: Vec<f64> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL)
        .filter_map(|i| field.wall(i))
        .collect();
    if w.is_empty() {
        return None;
    }
    w.sort_by(f64::total_cmp);
    Some(w[w.len() / 2])
}

/// True when the measure at sample `i` (thickness `t`) is the height of a rim or a ledge, not a
/// wall of the part (CamCraftLabs#1068): the ray runs along the pull, one of the two skins of the
/// measure is narrower than the nominal wall and stands out of the part (`is_narrow`), and either
/// the measure is thinner than the nominal wall or no taper leads the region up from the wall it
/// belongs to. A rim at least as wide as the nominal wall is a wall of its own -- a shelf the part
/// stands on -- and is not a ledge. The floor of a hole, a pocket or a groove is narrow too, but the
/// part goes on past its edges under the walls round it: its measure is a wall (review of
/// CamCraftLabs#1080).
pub(super) fn is_ledge(p: &Part, i: usize, t: f64, nominal: f64, pairs: &Pairs) -> bool {
    dot(p.field.samples[i].n, p.settings.pull).abs() >= ACROSS
        && pairs.narrow[i]
        && (t < nominal - SAME_LENGTH || !super::solid::behind_a_taper(p, i, t, pairs, true))
}

/// True when one of the two skins of the measure at sample `i` is narrower than the nominal wall
/// and stands out of the part: past one end of its narrowest chord the part ends (`stands_out`).
/// The skin of a thin flange is not narrow (`FLANGE`).
pub(super) fn is_narrow(p: &Part, i: usize, nominal: f64, skins: &Skins) -> bool {
    let (f, s) = (p.field, &p.field.samples[i]);
    let Some((t, g)) = f.ray[i] else {
        return false;
    };
    let across = sub(s.p, scale(s.n, t));
    [(s.face, s.p, s.n), (g, across, f.back[i])]
        .into_iter()
        .filter_map(|(face, at, n)| {
            let (w, d, ends) = skins.width(p.mesh, skins.of(face), at, n)?;
            let flange = t < nominal - SAME_LENGTH && w > FLANGE * t + SAME_LENGTH;
            (w < nominal - SAME_LENGTH && !flange).then_some((at, n, d, ends))
        })
        .any(|(at, n, d, ends)| stands_out(p.mesh, (at, n, d), ends, t.min(ends.1 - ends.0)))
}

/// True when the skin `skin` through the point `at` (outward normal `n`, measure `t`) is at an end
/// of the part: past one end of its narrowest chord through the point the part ends, as at the land
/// of a tapered edge. A pad or a ridge in the middle of a plate has the part on both sides (review
/// of CamCraftLabs#1080).
pub(super) fn at_the_end(p: &Part, skins: &Skins, skin: usize, (at, n): (V, V), t: f64) -> bool {
    skins
        .width(p.mesh, skin, at, n)
        .is_some_and(|(w, d, ends)| stands_out(p.mesh, (at, n, d), ends, t.min(w)))
}

/// True when the part ends past one end of the chord `lo..hi` of a face through `at` along `d`
/// (outward normal `n`): a point just past that end, a quarter of `depth` into the part, is
/// outside it. A rim's face ends at the rim's outer side; a floor's ends at the walls round it,
/// and the part goes on under them.
fn stands_out(mesh: &Mesh, (at, n, d): (V, V, V), (lo, hi): (f64, f64), depth: f64) -> bool {
    let past = 0.05 * (hi - lo) + 1e-3;
    [(lo - past, -1.0), (hi + past, 1.0)]
        .into_iter()
        .any(|(x, way)| {
            let q = sub(add(at, scale(d, x)), scale(n, depth / 4.0));
            !inside(mesh, q, scale(d, way))
        })
}

/// True when `q` is inside the closed mesh: the first surface that a ray from `q` along `u`,
/// tilted a little off the axes, meets faces along the ray (the ray leaves the part there).
fn inside(mesh: &Mesh, q: V, u: V) -> bool {
    let u = unit(add(u, [0.000_123_7, 0.000_271_3, 0.000_191_9]));
    mesh.hit(q, u)
        .and_then(|(_, k)| mesh.tris.get(k))
        .is_some_and(|t| dot(t.n, u) > 0.0)
}
