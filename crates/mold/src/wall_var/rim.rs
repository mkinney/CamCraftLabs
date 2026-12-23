//! MOLD-WALL-VAR (CamCraftLabs#1068): the nominal wall of the rule, and the rims and ledges whose
//! height along the pull is not a wall of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::land::Land;
use super::skin::{Skins, Width};
use super::solid::Pairs;
use super::{LIKE_MOST, PARALLEL, Part, SAME_LENGTH};
use crate::sample::Field;
use machinability::geom::{Mesh, V, add, cross, dot, scale, sub, unit};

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

/// A skin of a measure that is narrower than the nominal wall.
struct Narrow {
    at: V,
    n: V,
    width: Width,
    /// It is the floor of a notch in the side of a solid part (`three_sides`).
    notch: bool,
}

/// True when one of the two skins of the measure at sample `i` is narrower than the nominal wall
/// and stands out of the part: past one end of its narrowest chord the part ends (`stands_out`).
/// The skin of a thin flange is not narrow (`FLANGE`), nor is the floor of a notch in the side of
/// the part, a wall thinner than the nominal one like the floor of a pocket (CamCraftLabs#1100).
/// A ledge on a wall has two narrow skins; under the floor of a notch is the wide side of the part.
pub(super) fn is_narrow(p: &Part, i: usize, nominal: f64, skins: &Skins) -> bool {
    let (f, s) = (p.field, &p.field.samples[i]);
    let Some((t, g)) = f.ray[i] else {
        return false;
    };
    let across = sub(s.p, scale(s.n, t));
    let narrow: Vec<Narrow> = [(s.face, s.p, s.n), (g, across, f.back[i])]
        .into_iter()
        .filter_map(|(face, at, n)| narrow_skin(p, skins, skins.of(face), (at, n), (t, nominal)))
        .collect();
    let thin = t < nominal - SAME_LENGTH;
    let one = narrow.len() == 1;
    narrow.iter().any(|k| {
        let (w, d, ends) = k.width;
        let wall = thin && (w > FLANGE * t + SAME_LENGTH || (one && k.notch));
        !wall && stands_out(p.mesh, (k.at, k.n, d), ends, t.min(w))
    })
}

/// The least width of `skin` through the point `at` (outward normal `n`) of a measure `t`, when it
/// is narrower than the nominal wall. A land that goes on without a step over faces of about the same
/// height -- past a small bevel -- is as wide as all of them, and a small hole does not divide it
/// (`Land`, CamCraftLabs#1100).
fn narrow_skin(
    p: &Part,
    skins: &Skins,
    skin: usize,
    (at, n): (V, V),
    (t, nominal): (f64, f64),
) -> Option<Narrow> {
    let narrow = |w: &Width| w.0 < nominal - SAME_LENGTH;
    skins.width(p.mesh, skin, at, n).filter(narrow)?;
    let land = Land::new(skins, p.mesh, skin, (at, n), (LIKE_MOST * t, nominal));
    let width = skins
        .width_over(p.mesh, skin, (at, n), |d, ends| land.go_on(d, ends))
        .filter(narrow)?;
    let notch = three_sides(p.mesh, (&land, at, n), width, (t, nominal));
    Some(Narrow {
        at,
        n,
        width,
        notch,
    })
}

/// True when the part goes on past three sides of the land round `at` -- one end of its least chord
/// `lo..hi` along `d`, and both ends of the chord square to it -- and the fourth looks out of a notch
/// in a solid part (`cut_into_a_solid`). A rim or a ledge on the outside ends with the part along its
/// length too, unless a rib stands at each end; a ledge round the inside of a box or a cup looks at
/// the wall across (review of CamCraftLabs#1118).
fn three_sides(
    mesh: &Mesh,
    (land, at, n): (&Land, V, V),
    (_, d, (lo, hi)): Width,
    (t, nominal): (f64, f64),
) -> bool {
    let depth = t.min(hi - lo);
    let along = cross(n, d);
    let (a, b) = land.go_on(along, (0.0, 0.0));
    let goes_on = |d: V, x: f64, way: f64| !ends_past(mesh, (at, n, d), x, way, depth);
    let (short, long) = (0.05 * (hi - lo) + 1e-3, 0.05 * (b - a) + 1e-3);
    // The side at `x` is open, and the back of the notch is square to it, the other way: near a corner
    // the least chord slants.
    let opens = |x: f64, way: f64| {
        let (under, out) = (sub(at, scale(n, depth / 4.0)), off_axis(scale(d, way)));
        let side = mesh.hit(under, out).and_then(|(_, k)| mesh.tris.get(k));
        !mesh.blocked(add(under, scale(d, x)), out)
            && side.is_some_and(|s| cut_into_a_solid(mesh, (at, n), s.n, (t, nominal)))
    };
    goes_on(along, a - long, -1.0)
        && goes_on(along, b + long, 1.0)
        && match (goes_on(d, lo - short, -1.0), goes_on(d, hi + short, 1.0)) {
            (true, true) => true,
            (true, false) => opens(hi + short, 1.0),
            (false, true) => opens(lo - short, -1.0),
            (false, false) => false,
        }
}

/// True when the notch over the floor at `at` (outward normal `n`, `t` thick) is a pocket in the side of
/// a solid part: the part is over the floor too, and from the open side (outward normal `side`) inward,
/// near the floor, half way up and near the roof, it is thicker behind the notch than the nominal wall
/// and at least as thick as the floor and the notch are high together. Nothing is over a foot or a rim of
/// a box, a lip at the foot of a frame or the lap edge of a lid, and behind a foot under a rim is the wall
/// of the box, thinner than that, or its floor at some height only (reviews of CamCraftLabs#1118 at
/// b85861f6).
fn cut_into_a_solid(mesh: &Mesh, (at, n): (V, V), side: V, (t, nominal): (f64, f64)) -> bool {
    // The way from just past `q` along `u` to the next surface.
    let next = |q: V, u: V| mesh.hit(add(q, scale(u, SAME_LENGTH)), u).map(|h| h.0);
    let Some(high) = next(at, off_axis(n)) else {
        return false;
    };
    let back = off_axis(sub(scale(n, dot(side, n)), side));
    [0.05, 0.5, 0.95].iter().all(|k| {
        let q = add(at, scale(n, k * high));
        next(q, back)
            .and_then(|room| next(add(q, scale(back, room + SAME_LENGTH)), back))
            .is_some_and(|thick| thick > nominal + SAME_LENGTH && thick >= t + high)
    })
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
    ends_past(mesh, (at, n, d), lo - past, -1.0, depth)
        || ends_past(mesh, (at, n, d), hi + past, 1.0, depth)
}

/// True when the point at `x` from `at` along `d`, a quarter of `depth` under the face (outward
/// normal `n`), is outside the part, seen the `way` the chord ends.
fn ends_past(mesh: &Mesh, (at, n, d): (V, V, V), x: f64, way: f64, depth: f64) -> bool {
    let q = sub(add(at, scale(d, x)), scale(n, depth / 4.0));
    !inside(mesh, q, scale(d, way))
}

/// The direction `u` tilted a little off the axes, so that a ray along it runs in no face or edge.
fn off_axis(u: V) -> V {
    unit(add(u, [0.000_123_7, 0.000_271_3, 0.000_191_9]))
}

/// True when `q` is inside the closed mesh: the first surface that a ray from `q` along `u`,
/// tilted a little off the axes, meets faces along the ray (the ray leaves the part there).
fn inside(mesh: &Mesh, q: V, u: V) -> bool {
    let u = off_axis(u);
    mesh.hit(q, u)
        .and_then(|(_, k)| mesh.tris.get(k))
        .is_some_and(|t| dot(t.n, u) > 0.0)
}
