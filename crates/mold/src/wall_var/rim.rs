//! MOLD-WALL-VAR (CamCraftLabs#1068): the nominal wall of the rule, and the rims and ledges whose
//! height along the pull is not a wall of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::land::Land;
use super::skin::{Skins, Width};
use super::taper::Pairs;
use super::{LIKE_MOST, LIKE_SHARE, PARALLEL, Part, SAME_LENGTH};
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
/// belongs to and no step does (`step_end`, CamCraftLabs#1099). A rim at least as wide as the
/// nominal wall is a wall of its own -- a shelf the part stands on -- and is not a ledge. The floor
/// of a hole, a pocket or a groove is narrow too, but the part goes on past its edges under the
/// walls round it: its measure is a wall (review of CamCraftLabs#1080).
pub(super) fn is_ledge(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    dot(p.field.samples[i].n, p.settings.pull).abs() >= ACROSS
        && pairs.narrow[i]
        && (t < p.nominal - SAME_LENGTH
            || (!super::taper::behind_a_taper(p, i, t, pairs, true) && pairs.step_end[i].is_none()))
}

/// A bar's end is about as wide across as it is long: the widest chord of the end's skin is at
/// most this many times its least chord (our own choice). The bars of CamCraftLabs#1099 and
/// #1115 are 1.0 to 1.8 times as wide as they are thick and their ends at least 0.6 of their
/// thickness long, so their ends are within 3; the foot ring of CamCraftLabs#1365 is 4.3, and a
/// rim or a lip runs across the end of a wide part, 10 times and more.
const BAR_END: f64 = 3.0;

/// A step rises at most this share of the end's thickness above the wall it rises from (our own
/// choice): the wall round a thick end is a wall of the same part, never a pocket floor or the
/// land under a hole. The stepped bars of this rule's tests (CamCraftLabs#1063, #1115) have ends
/// 1.2 to 1.5 times as thick as the wall, and the part of CamCraftLabs#1099 is 1.37; the foot
/// ring of CamCraftLabs#1365 is 1.8 times as thick as the floor it stands on, the top of a block
/// with a deep hole 5 times as thick as the land under the hole, and a small step of
/// CamCraftLabs#1099 item 2 (1.08 times) is no finding either, as `LIKE_MOST` keeps it out.
const RISE_MOST: f64 = 0.4;

/// The face of a thick end is at most this many times the face of the wall it rises from (our own
/// choice): a thick end is a local thickening of the wall, its own face no wider than the wall's.
/// A face much wider than the wall under it is the part's own face with a pocket or a hole in it
/// -- the top of a block with a deep hole or a notch in its side (CamCraftLabs#1100) -- and no
/// step end. The bars of CamCraftLabs#1099 and #1063 have ends far shorter than the wall they
/// rise from.
const END_AREA: f64 = 1.0;

/// How far past a side of a thick end the part is looked for, as a share of the end's thickness (our
/// own choice): an end face with 5 degrees of draft is 0.09 of its height out at its foot.
const DRAFT: f64 = 0.1;

/// The places along each side of a thick end where the part is looked for (our own choice): the end
/// of the bar of CamCraftLabs#1099 is 3.6 mm wide, so they are 0.23 mm apart there.
const PLACES: usize = 16;

/// The step up to a thick end at the end of the part (`step_end`).
#[derive(Clone, Copy)]
pub(super) struct Step {
    /// How thick the wall is that the end rises from: it tells the height of the end from the width of
    /// a bar (`super::bar::without_widths`).
    pub(super) from: f64,
    /// The upright skin that joins the two and does not reach the skin across, as the sides of a bar
    /// do: a measure from it, or to it, is how long the end is. None behind a taper, whose land has a
    /// rule of its own (`super::bar::lands`).
    pub(super) riser: Option<usize>,
}

/// The step when the measure at sample `i` (thickness `t`) is the thick end of a step at the end of
/// the part (CamCraftLabs#1099): the pair of its two skins carries this one thickness across, the
/// wall goes on past one side of the end's skin only (`one_side_goes_on`), that skin is about as wide
/// across as it is long (`BAR_END`), and a skin beside that end joins it to a wall a little thinner
/// -- a skin whose rays meet the same skin across at a thickness between `(1 - RISE_MOST) * t` and
/// `(1 - LIKE_MOST) * t`, and the end's own face is no wider than that wall's face (`END_AREA`).
/// The step says the region is the thick end of the wall it rises from, as
/// a taper says the land behind it is (`taper::led`): the pair and the step are the evidence, not
/// the number of samples on the end. A raised section in the middle of a bar joins a thinner wall
/// across a step too, but the wall goes on past both sides of it, and it is no such end; a pocket
/// floor or the land under a hole is far thinner than the face over it, and `RISE_MOST` leaves
/// those out. Gives the wall that the end rises from, the thickest where there are more.
pub(super) fn step_end(p: &Part, i: usize, t: f64, pairs: &Pairs) -> Option<Step> {
    let f = p.field;
    let s = &f.samples[i];
    let g = pairs.far[i]?;
    let o = pairs.own[i];
    let across = sub(s.p, scale(s.n, t));
    // The pair carries this one thickness across: every ray meets the skin across at about `t`.
    let one = |a: usize, b: usize| {
        let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t + SAME_LENGTH;
        pairs.rays.get(&(a, b)).is_some_and(|list| {
            list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o))
        })
    };
    // The skin `end` is about as wide across as it is long: the end of a bar, not a rim running across
    // the end of a wide part.
    let square = |end: usize, at: V, n: V| {
        let widths = pairs.skins.across_widths(p.mesh, end, (at, n));
        widths.is_some_and(|[a, b]| a.0.max(b.0) <= BAR_END * a.0.min(b.0) + SAME_LENGTH)
    };
    // A skin beside `end` joins it to a wall a little thinner: a skin `k` beside that one meets the
    // pair's other skin at a thickness between `(1 - RISE_MOST)` and `(1 - LIKE_MOST)` of the step's.
    let rises_from = |end: usize, other: usize| {
        let of_pair = |k: usize| k == o || k == g;
        let reaches = |h: usize| pairs.skins.beside(other).any(|x| x == h);
        (pairs.skins.beside(end).filter(|&h| !of_pair(h)))
            .flat_map(|h| pairs.skins.beside(h).map(move |k| (h, k)))
            .filter(|&(_, k)| !of_pair(k))
            .flat_map(|(h, k)| {
                let walls = [thinnest(pairs, k, other), thinnest(pairs, other, k)];
                let riser = Some(h).filter(|&h| !reaches(h) && !pairs.skins.is_sloped(h));
                (walls.into_iter().flatten()).map(move |from| (k, Step { from, riser }))
            })
            .filter(|(k, step)| {
                step.from < (1.0 - LIKE_MOST) * t - SAME_LENGTH
                    && step.from >= (1.0 - RISE_MOST) * t - SAME_LENGTH
                    && skin_area(p, pairs, end) <= END_AREA * skin_area(p, pairs, *k) + SAME_LENGTH
            })
            .map(|(_, step)| step)
            .max_by(|a, b| {
                let riser = a.riser.is_some().cmp(&b.riser.is_some());
                a.from.total_cmp(&b.from).then(riser)
            })
    };
    let end = |end: usize, at: V, n: V, other: usize| {
        if !one(end, other) || !square(end, at, n) {
            return None;
        }
        rises_from(end, other).filter(|_| one_side_goes_on(p, &pairs.skins, end, (at, n), t))
    };
    end(o, s.p, s.n, g).or_else(|| end(g, across, f.back[i], o))
}

/// True when the part goes on past one of the four sides of `skin` only, over the thickness `t` under
/// it: the wall that a thick end rises from (CamCraftLabs#1099). Past the three others nothing is
/// level with the end, from its skin to the skin across. `stands_out` looks just under the skin, over
/// the top of a wall that is a little thinner, and so finds an end at a raised section in the middle
/// of a bar too. The sides are those of the whole skin, not of a chord, which may stop at a hole.
fn one_side_goes_on(p: &Part, skins: &Skins, skin: usize, (at, n): (V, V), t: f64) -> bool {
    let Some([(_, d, _), (_, e, _)]) = skins.across_widths(p.mesh, skin, (at, n)) else {
        return false;
    };
    let ends = |way: V| {
        let corners = skins.tris(p.mesh, skin).flat_map(|k| [k.a, k.b, k.c]);
        corners.fold(0.0, |most: f64, q| most.max(dot(sub(q, at), way)))
    };
    let goes_on = |way: V, along: V| {
        let (lo, hi) = (-ends(scale(along, -1.0)), ends(along));
        // Just over the level of the skin.
        let side = add(scale(way, ends(way) + DRAFT * t), scale(n, SAME_LENGTH));
        (0..PLACES).any(|k| {
            let x = lo + (hi - lo) * (k as f64 + 0.5) / PLACES as f64;
            let q = add(at, add(side, scale(along, x)));
            let under = p.mesh.hit(q, scale(n, -1.0));
            inside(p.mesh, q, way) || under.is_some_and(|(fall, _)| fall <= t + 3.0 * SAME_LENGTH)
        })
    };
    let sides = [(d, e), (scale(d, -1.0), e), (e, d), (scale(e, -1.0), d)];
    sides.into_iter().filter(|&(w, a)| goes_on(w, a)).count() == 1
}

/// The area of the triangles of a skin, summed over the mesh, in mm^2.
fn skin_area(p: &Part, pairs: &Pairs, skin: usize) -> f64 {
    pairs.skins.tris(p.mesh, skin).map(|t| t.area).sum()
}

/// The thinnest wall a skin `k` carries to the skin `across`, from either side of the pair.
fn thinnest(pairs: &Pairs, k: usize, across: usize) -> Option<f64> {
    pairs.thinnest.get(&(k, across)).copied()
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

/// The wall under the end of a chord is the part going on with its own thickness when it is between
/// these shares of the land's measure `t` (our own choice, measured on CamCraftLabs#1578): the bar
/// that goes on past a raised section in its middle is 0.61 to 0.79 of the section there, and the
/// thickest lap lip at the foot of a tapered end is 0.38 of the end (review of CamCraftLabs#1572 at
/// cbd5f56b). The upper share is the land thinner than the wall by at least LIKE_MOST, as a thinner
/// wall is asked elsewhere (`taper::Pairs::joins`).
const GOES_ON: (f64, f64) = (0.6, 1.0 - LIKE_MOST);

/// True when the skin `skin` through the point `at` (outward normal `n`, measure `t`) is at an end
/// of the part: past one end of the chords of the skin through the point the part ends, as at the
/// land of a tapered edge. A pad or a ridge in the middle of a plate has the part on both sides
/// (review of CamCraftLabs#1080), and so has a raised section with the bar going on past it a little
/// thinner: the part ends past the end of a chord only where no wall of that thickness lies under
/// the end (CamCraftLabs#1578). Both chords of the skin must end past the part: a chord that runs
/// out at the side of the part names the side of the part, not the end the taper leads to.
pub(super) fn at_the_end(p: &Part, skins: &Skins, skin: usize, (at, n): (V, V), t: f64) -> bool {
    let widths: Vec<Width> = match skins.across_widths(p.mesh, skin, (at, n)) {
        Some(ws) => ws.to_vec(),
        None => skins.width(p.mesh, skin, at, n).into_iter().collect(),
    };
    !widths.is_empty()
        && widths.iter().all(|&(w, d, (lo, hi))| {
            let past = past_end((lo, hi));
            let depth = t.min(w);
            [(lo - past, -1.0), (hi + past, 1.0)]
                .into_iter()
                .any(|(x, way)| {
                    ends_past(p.mesh, (at, n, d), x, way, depth)
                        && !goes_on_below(p, skins, skin, (at, n, d), x, t)
                })
        })
}

/// True when the part goes on past the end of the chord at `x` from `at` along `d` (outward normal
/// `n`): under that end lies a wall whose thickness is between the shares of `GOES_ON` of `t`, and
/// it is not the end's own face turned at a corner -- an end face that leans out is beside the land
/// (`Skins::beside`) -- nor a thin lap lip at its foot (CamCraftLabs#1578, the review of
/// CamCraftLabs#1572 at cbd5f56b).
fn goes_on_below(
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

/// True when the measure at sample `i` (thickness `t`) is the height of an end of the part that is
/// wider than `least`: both skins are wider there, and past one end of the narrower one the part
/// ends over the whole height. Beside a low rib in the middle of a plate the plate goes on under it
/// (CamCraftLabs#1099).
pub(super) fn is_wide_end(p: &Part, i: usize, t: f64, least: f64, pairs: &Pairs) -> bool {
    let (f, s) = (p.field, &p.field.samples[i]);
    let Some(far) = pairs.far[i] else {
        return false;
    };
    let across = sub(s.p, scale(s.n, t));
    let side = |skin: usize, at: V, n: V| Some((pairs.skins.width(p.mesh, skin, at, n)?, at, n));
    let (Some(a), Some(b)) = (side(pairs.own[i], s.p, s.n), side(far, across, f.back[i])) else {
        return false;
    };
    let ((w, d, ends), at, n) = if a.0.0 <= b.0.0 { a } else { b };
    // `stands_out` looks a quarter of the depth it gets under the skin: just over the skin across.
    w > least + SAME_LENGTH && stands_out(p.mesh, (at, n, d), ends, 4.0 * (1.0 - LIKE_SHARE) * t)
}

/// True when the part ends past one end of the chord `lo..hi` of a face through `at` along `d`
/// (outward normal `n`): a point just past that end, a quarter of `depth` into the part, is
/// outside it. A rim's face ends at the rim's outer side; a floor's ends at the walls round it,
/// and the part goes on under them.
fn stands_out(mesh: &Mesh, (at, n, d): (V, V, V), (lo, hi): (f64, f64), depth: f64) -> bool {
    let past = past_end((lo, hi));
    ends_past(mesh, (at, n, d), lo - past, -1.0, depth)
        || ends_past(mesh, (at, n, d), hi + past, 1.0, depth)
}

/// The point just past the end of the chord `lo..hi` (our own choice): 5 % of the chord, plus a
/// rounding, so that a point on the chord's own end is not taken for past it.
fn past_end((lo, hi): (f64, f64)) -> f64 {
    0.05 * (hi - lo) + 1e-3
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
pub(super) fn inside(mesh: &Mesh, q: V, u: V) -> bool {
    let u = off_axis(u);
    mesh.hit(q, u)
        .and_then(|(_, k)| mesh.tris.get(k))
        .is_some_and(|t| dot(t.n, u) > 0.0)
}
