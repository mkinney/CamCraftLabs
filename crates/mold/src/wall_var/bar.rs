//! MOLD-WALL-VAR (CamCraftLabs#1099): tells the width of a bar from its wall. A bar a little wider
//! than it is thick has two pairs of skins that face each other; the closer pair is the wall, and
//! the other pair measures how wide the bar is.
//! Provenance: our own geometry; the count of directions is our own choice.

use super::pad::{Measure, without_pads};
use super::{LIKE_MOST, PARALLEL, Part, Region, SAME_LENGTH, Wall, drafted, on};
use crate::sample::WALL_OPPOSITE;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};

/// The first look round the middle of a measure is along this many lines square to it, evenly
/// spaced. Each skin they meet then gives the line square to itself, so the width of a flat bar
/// is exact however the part is turned.
const LINES: usize = 4;
/// How much shorter than the measure a line across a square post can come out by draft alone, as a
/// share of the measure. The line leans with the side it is square to; off the axis that costs up
/// to the cosine between that side and the skin of the measure, which is the squared sine of the
/// draft: nothing on a straight bar, and at most this where two skins still face each other
/// (PARALLEL). Within it, neither side of a post is thinner than the other (review of
/// CamCraftLabs#1115).
const LEAN_MOST: f64 = (1.0 + PARALLEL) / 2.0;

/// The regions without the measures that are the width of a bar (`across`). Where the wall of the
/// bar is measured itself, its width goes. Where it is not -- it may be the height of a rim, which
/// the main walls leave out -- the width was all that spoke for the bar there: the measure then
/// counts with the thickness of the bar, so that a bar that really varies keeps its finding. A wall
/// on one of the `skip` faces (leaders, bosses and ribs) is no main wall and does not count. The
/// height of a thick end at the end of the bar (`Region::steps`) is no width where the bar is wider, by
/// more than LIKE_MOST, than the wall that the end rises from is thick, also where the end is higher
/// than wide: the height is what steps up from that wall. A narrower bar has its width for a wall all
/// along, and the step is only in its height (review of CamCraftLabs#1572). How long such an
/// end is, from the step up to it (`Region::risers`), is no wall thinner than the one it rises from: such
/// a measure goes, and no width counts with it for a thickness. What is left over a short raised section
/// of the bar is a pad and goes too (`without_pads`): `top` and `pad` as in `thickness`.
pub(super) fn without_widths(
    regions: Vec<Region>,
    p: &Part,
    skip: &BTreeSet<usize>,
    (top, pad): (f64, f64),
) -> Vec<Region> {
    let pair = |a: usize, b: usize| (a.min(b), a.max(b));
    let mut measured: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut seen: Vec<Vec<(Wall, Option<Across>)>> = Vec::new();
    let risers: BTreeMap<usize, f64> = regions.iter().flat_map(|r| r.risers.clone()).collect();
    let is_long = |t: f64, faces: [usize; 2]| {
        let mut from = faces.iter().filter_map(|f| risers.get(f));
        from.any(|from| t < from - SAME_LENGTH)
    };
    for r in regions {
        let height = |w: &Wall| {
            r.steps.get(&w.sample).is_some_and(|&from| {
                // Between the step and the end face is how long the end is, not how wide the bar is.
                let wide = |b: &Across| !b.faces.iter().any(|f| risers.contains_key(f));
                let narrow = |b: &Across| b.t <= (1.0 + LIKE_MOST) * from + SAME_LENGTH;
                !(sections(p, w.sample, w.t).iter()).any(|b| wide(b) && narrow(b))
            })
        };
        let bar = |w: &Wall| (!height(w)).then(|| across(p, w.sample, w.t))?;
        let of = |w: Wall| (w, bar(&w));
        let not_long = |w: &Wall| {
            let far = p.field.ray[w.sample].map(|r| r.1);
            !far.is_some_and(|far| is_long(w.t, [p.field.samples[w.sample].face, far]))
        };
        let walls: Vec<_> = r.walls.into_iter().filter(not_long).map(of).collect();
        for (w, _) in walls.iter().filter(|w| w.1.is_none()) {
            if let Some((_, far)) = p.field.ray[w.sample] {
                measured.insert(pair(p.field.samples[w.sample].face, far));
            }
        }
        seen.push(walls);
    }
    let counts = |(w, bar): (Wall, Option<Across>)| {
        let wall = match &bar {
            None => Some(w),
            Some(bar) => {
                let [a, b] = bar.faces;
                let own =
                    bar.parallel && !is_long(bar.t, bar.faces) && !measured.contains(&pair(a, b));
                (own && !skip.contains(&a) && !skip.contains(&b)).then(|| bar.wall(w))
            }
        };
        Measure { wall, bar }
    };
    let least = pad * measures(p, skip, top).len() as f64;
    seen.into_iter()
        .filter_map(|walls| {
            let all: Vec<Measure> = walls.into_iter().map(counts).collect();
            Region::of(without_pads(p, &all, least))
        })
        .collect()
}

/// The wall measures (sample, thickness) that a main wall has its share of: between nearly parallel
/// skins, not on one of the `skip` faces, up to `top` mm.
fn measures(p: &Part, skip: &BTreeSet<usize>, top: f64) -> Vec<(usize, f64)> {
    let field = p.field;
    (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, skip))
        .filter_map(|i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
        .collect()
}

/// The lands behind a taper (CamCraftLabs#1053) in two readings, by their height and by the width
/// of the bar where that is less. The taper tells that a land is the thick end of the wall, also on
/// a strip 3 mm wide that rises to 3.2 mm. A measure more than LIKE_MOST longer than the bar is
/// thick across it is in neither: it is the height of a bar whose wall is its width (review of
/// CamCraftLabs#1063).
pub(super) fn lands(lands: Vec<Region>, p: &Part) -> [Vec<Region>; 2] {
    let mut both = [Vec::new(), Vec::new()];
    for r in lands {
        let (high, wide): (Vec<Wall>, Vec<Wall>) = r
            .walls
            .into_iter()
            .filter_map(|w| match across(p, w.sample, w.t) {
                None => Some((w, w)),
                Some(b) => (w.t <= b.t * (1.0 + LIKE_MOST)).then(|| (w, b.wall(w))),
            })
            .unzip();
        both[0].extend(Region::of(high));
        both[1].extend(Region::of(wide));
    }
    both
}

/// How thick the bars of the part are, in regions of like thickness, from every measure of a width
/// up to `top` mm. That takes in the measures that are in no main wall region: with wide samples
/// one half of a stepped bar can be too few of them for a region, or be the height of a rim. A
/// thickness with less than the share `pad` of all wall measures is that of a pad, not of a wall.
pub(super) fn thickness(p: &Part, skip: &BTreeSet<usize>, top: f64, pad: f64) -> Vec<Region> {
    let field = p.field;
    let all = measures(p, skip, top);
    let (widths, bars): (Vec<_>, Vec<_>) = all
        .iter()
        .filter_map(|&(i, t)| {
            let bar = across(p, i, t).filter(|b| b.parallel)?;
            let free = !bar.faces.iter().any(|f| skip.contains(f));
            free.then_some(((i, t, field.samples[i].p), bar))
        })
        .unzip();
    let drafted = drafted(p, &widths).into_iter().zip(&bars);
    let mut walls: Vec<Wall> = drafted.map(|(w, bar)| bar.wall(w)).collect();
    walls.sort_by(|a, b| a.t.total_cmp(&b.t));
    walls
        .chunk_by(|a, b| b.t <= a.t * (1.0 + LIKE_MOST))
        .filter(|like| like.len() as f64 >= pad * all.len() as f64)
        .filter_map(|like| Region::of(like.to_vec()))
        .collect()
}

/// The wall of a bar, seen from a measure of its width.
pub(super) struct Across {
    /// The sample that measures the width, and that width.
    pub(super) sample: usize,
    pub(super) wide: f64,
    /// How thick the bar is.
    pub(super) t: f64,
    /// The outward normal of one of the two skins of that wall.
    pub(super) n: V,
    /// The two faces of that wall.
    faces: [usize; 2],
    /// The two are as near to parallel as the skins of a main wall.
    pub(super) parallel: bool,
}

impl Across {
    /// The measure `w` of the width with the thickness of the bar in its place.
    fn wall(&self, w: Wall) -> Wall {
        let less = w.t - self.t;
        Wall {
            sample: w.sample,
            t: self.t,
            lo: w.lo - less,
            hi: w.hi - less,
        }
    }
}

/// The wall of the bar when the measure at sample `i` (thickness `t`) is the width of one: through
/// the middle of the measure, square to it, the part is thinner than `t` (LEAN_MOST) between two
/// skins that face each other as the two skins of any wall measure do, which a taper may join. Two
/// sides that meet at a corner do not face each other, so the corner of a plate is no bar. None
/// when the measure is no width.
fn across(p: &Part, i: usize, t: f64) -> Option<Across> {
    let of = sections(p, i, t).into_iter();
    of.min_by(|a, b| a.t.total_cmp(&b.t))
}

/// The walls thinner than `t` through the middle of the measure at sample `i`, square to it, each seen
/// from one of its sides (`across`).
fn sections(p: &Part, i: usize, t: f64) -> Vec<Across> {
    let Some(s) = p.field.samples.get(i) else {
        return Vec::new();
    };
    let middle = sub(s.p, scale(s.n, t / 2.0));
    let axis = if s.n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = unit(cross(s.n, axis));
    let e2 = cross(s.n, e1);
    let thinner = |d: V| {
        let a = skin(p.mesh, middle, d)?;
        let b = skin(p.mesh, middle, scale(d, -1.0))?;
        let lean = dot(a.n, s.n).abs().max(dot(b.n, s.n).abs());
        let thin = a.far + b.far < t * (1.0 - lean.min(LEAN_MOST)) - SAME_LENGTH;
        (thin && dot(a.n, d) >= -PARALLEL && dot(a.n, b.n) <= WALL_OPPOSITE).then_some(Across {
            sample: i,
            wide: t,
            t: a.far + b.far,
            n: a.n,
            faces: [a.face, b.face],
            parallel: dot(a.n, b.n) <= PARALLEL,
        })
    };
    (0..LINES)
        .flat_map(|k| {
            let a = k as f64 * std::f64::consts::PI / LINES as f64;
            let d = add(scale(e1, a.cos()), scale(e2, a.sin()));
            [d, scale(d, -1.0)]
        })
        .filter_map(|d| {
            // Only a skin nearer than `t` can be a side of a thinner wall.
            let n = skin(p.mesh, middle, d).filter(|h| h.far < t)?.n;
            let flat = sub(n, scale(s.n, dot(n, s.n)));
            (len(flat) > 1e-6).then(|| thinner(unit(flat)))?
        })
        .collect()
}

/// A skin that a line meets: how far along it, its outward normal and its face.
struct Skin {
    far: f64,
    n: V,
    face: usize,
}

/// The first skin that a line from `from` along `d` meets.
fn skin(mesh: &Mesh, from: V, d: V) -> Option<Skin> {
    let (far, k) = mesh.hit(from, d)?;
    mesh.tris.get(k).map(|t| Skin {
        far,
        n: t.n,
        face: t.face,
    })
}
