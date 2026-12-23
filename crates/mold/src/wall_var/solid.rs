//! MOLD-WALL-VAR (CamCraftLabs#1034): tells a main wall from a length through a solid part, by the
//! ball inside the part that touches both skins; and (CamCraftLabs#1068) tells the thick end of a
//! wall that rises behind a taper from the same length, by the pair of skins and the taper next
//! to it.
//! Provenance: our own geometry; the shares are our own choices.

use super::rim::ACROSS;
use super::{ALONG, LIKE_MOST, PARALLEL, Part, SAME_LENGTH};
use crate::sample::{Field, WALL_OPPOSITE, ball_fits, dist};
use machinability::brep::Brep;
use machinability::geom::{V, dot, scale, sub};
use std::collections::{BTreeMap, BTreeSet};

/// The thicknesses each face carries back to the face its rays meet, sorted: the two skins of a
/// wall face each other across it (CamCraftLabs#1053); the thinnest wall each face carries to the
/// face across, by the rays whose two skins face each other nearly parallel; and the pairs of faces
/// that share an edge.
pub(super) struct Pairs {
    rays: BTreeMap<(usize, usize), Vec<f64>>,
    thinnest: BTreeMap<(usize, usize), f64>,
    touch: BTreeSet<(usize, usize)>,
}

/// Two mesh vertices within this many mm are one point (our own choice: far below a sample).
const SAME_POINT: f64 = 1e-4;

/// The pairs of the field's rays, by the face they come from and the face they meet; and the
/// faces that share an edge: an edge of the B-rep, or two vertices of the mesh.
pub(super) fn pairs(field: &Field, brep: &Brep) -> Pairs {
    let mut rays: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    let mut thinnest: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (i, sm) in field.samples.iter().enumerate() {
        if let Some((t, f)) = field.ray[i] {
            rays.entry((sm.face, f)).or_default().push(t);
            if field.facing[i] <= PARALLEL {
                let least = thinnest.entry((sm.face, f)).or_insert(t);
                *least = least.min(t);
            }
        }
    }
    for list in rays.values_mut() {
        list.sort_by(f64::total_cmp);
    }
    let key = |v: V| v.map(|x| (x / SAME_POINT).round() as i64);
    let mut at: BTreeMap<[i64; 3], BTreeSet<usize>> = BTreeMap::new();
    for f in &brep.faces {
        for &v in &f.vertices {
            at.entry(key(v)).or_default().insert(f.id);
        }
    }
    let mut shared: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for faces in at.values() {
        for &a in faces {
            for &b in faces.range(a + 1..) {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut touch: BTreeSet<(usize, usize)> = shared
        .into_iter()
        .filter(|&(_, n)| n >= 2)
        .map(|(k, _)| k)
        .collect();
    for e in &brep.edges {
        for &a in &e.faces {
            for &b in e.faces.iter().filter(|&&b| b > a) {
                touch.insert((a, b));
            }
        }
    }
    Pairs {
        rays,
        thinnest,
        touch,
    }
}

impl Pairs {
    /// True when faces `a` and `b` share an edge.
    fn touch(&self, a: usize, b: usize) -> bool {
        self.touch.contains(&(a.min(b), a.max(b)))
    }

    /// True when the taper face `taper` joins the face `top` of a wall `t` thick to the wall it
    /// rises from: a face other than `top` that shares an edge with the taper carries a wall to
    /// the same face `g` across, thinner than `t`. A bevel that slopes away from `top` to the end
    /// of the part joins it to no thinner wall and does not count (review of CamCraftLabs#1080 at
    /// fd60e8eb).
    fn joins(&self, taper: usize, top: usize, g: usize, t: f64) -> bool {
        self.thinnest.iter().any(|(&(h, across), &least)| {
            across == g && h != top && h != taper && least < t - SAME_LENGTH && self.touch(h, taper)
        })
    }
}

/// True when the measure at sample `i` (thickness `t`) is the thick end of a wall that rises
/// behind a taper (CamCraftLabs#1068), seen from either of its two skins (`led`): the sample's
/// face may be the land of the edge, or the skin across from it, whose far face is the land (the
/// bottom under a tapered edge; review of CamCraftLabs#1080). `steep` lets a taper too steep for a
/// wall measure count by its lean alone (`rim::is_ledge`).
pub(super) fn behind_a_taper(p: &Part, i: usize, t: f64, pairs: &Pairs, steep: bool) -> bool {
    let Some((_, g)) = p.field.ray[i] else {
        return false;
    };
    let face = p.field.samples[i].face;
    led(p, (face, g), t, pairs, steep) || led(p, (g, face), t, pairs, steep)
}

/// True when the face `top` is the land of a wall `t` thick to the face `across` that rises behind
/// a taper: every ray of `top` meets `across` at this one thickness, within LIKE_MOST, so the two
/// skins face each other across a wall of it; and a leaning face next to `top` -- a taper, whose
/// own rays are too angled for the wall list, sharing an edge with it -- carries a ray of about the
/// same thickness back to `across`, and on its other side joins a thinner wall to it
/// (`Pairs::joins`). The pair is the wall; the taper says the region is the end of the wall it
/// rises from, not a length through a solid part. A taper elsewhere on the part leads no wall up
/// to this face and certifies nothing (review of CamCraftLabs#1080), and neither does a bevel that
/// slopes away from it to the end of the part (the same review at fd60e8eb).
pub(super) fn led(
    p: &Part,
    (top, across): (usize, usize),
    t: f64,
    pairs: &Pairs,
    steep: bool,
) -> bool {
    let f = p.field;
    let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t + SAME_LENGTH;
    let one = pairs.rays.get(&(top, across)).is_some_and(|list| {
        list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o))
    });
    // A steep taper's rays meet the face across too far off opposite for the window below; its
    // lean -- neither along the pull nor across it -- and the thinner wall it joins are the
    // evidence then (a 45 degree taper from 5 to 6 mm lost main's finding, review of
    // CamCraftLabs#1080).
    let leans = |n: V| {
        let a = dot(n, p.settings.pull).abs();
        a > ALONG && a < ACROSS
    };
    one && (0..f.samples.len()).any(|j| {
        let sm = &f.samples[j];
        let measures_t = f.facing[j] > PARALLEL
            && f.facing[j] <= WALL_OPPOSITE
            && f.ray[j].is_some_and(|(tj, gj)| gj == across && near(tj));
        (sm.face != top && sm.face != across)
            && (measures_t || (steep && leans(sm.n)))
            && pairs.touch(sm.face, top)
            && pairs.joins(sm.face, top, across, t)
    })
}

/// True when a taper leads the region up from a thinner wall at an end of the part: most of the
/// region's samples behind a taper (`led`, from either skin) have the land of the edge at
/// the end (`super::rim::at_the_end`), the land being the skin that the taper leads up to. A ridge with
/// sloped sides has a few such samples, where a corner of its top gives a short chord to its own
/// end; the land of a tapered edge has them all (review of CamCraftLabs#1080). The taper test is
/// the same for every sample of one face, one face across and one thickness.
pub(super) fn led_to_the_end(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> bool {
    let f = p.field;
    let mut behind: BTreeMap<(usize, usize, u64), bool> = BTreeMap::new();
    let mut led = |top: usize, across: usize, t: f64| {
        *behind
            .entry((top, across, t.to_bits()))
            .or_insert_with(|| led(p, (top, across), t, pairs, false))
    };
    let (mut count, mut ends) = (0usize, 0usize);
    for &(i, t) in region {
        let Some((_, g)) = f.ray[i] else {
            continue;
        };
        let s = &f.samples[i];
        let land = if led(s.face, g, t) {
            (s.face, s.p, s.n)
        } else if led(g, s.face, t) {
            (g, sub(s.p, scale(s.n, t)), f.back[i])
        } else {
            continue;
        };
        count += 1;
        ends += usize::from(super::rim::at_the_end(p, land.0, land.1, land.2, t));
    }
    count > 0 && 2 * ends >= count
}

/// In a main wall the inside ball reaches at least this share of the ray: it touches both skins.
/// Where it nowhere does, the ray is a length through a solid part (our own choice).
const FILLS: f64 = 0.9;

/// True when the region of (sample, thickness) is a wall: the inside ball fills it at one
/// sample or more, or fills the part right beside it. One is enough: in a part about as wide as
/// it is thick the ball fits only under the middle, where few samples are. The mesh decides, so
/// a stray sample does not pass: the ball of the field is too large on wide samples.
pub(super) fn is_wall(p: &Part, region: &[(usize, f64)]) -> bool {
    region.iter().any(|&(i, t)| fills(p, i, t)) || filled_beside(p, region)
}

/// True when the ball at sample `i` reaches the share FILLS of the thickness `t`.
fn fills(p: &Part, i: usize, t: f64) -> bool {
    let s = &p.field.samples[i];
    p.field.ball[i] >= FILLS * t && ball_fits(p.mesh, s.p, s.n, FILLS * t)
}

/// True when a ball that fills the thickness of the region touches the same skin beside it, not
/// farther than its own radius, at any sample spacing. A thick edge behind a taper is such a wall:
/// its end face keeps the ball out of the narrow edge, and the ball sits under the taper. The ball
/// must fill the region's thickness and not only the wall where it is: a thin wall beside a solid
/// length does not make the length a wall.
fn filled_beside(p: &Part, region: &[(usize, f64)]) -> bool {
    let f = p.field;
    let least = region.iter().map(|r| r.1).fold(f64::MAX, f64::min);
    (0..f.samples.len())
        .filter(|&j| f.ball[j] >= FILLS * least && region.iter().all(|r| r.0 != j))
        .any(|j| {
            let s = &f.samples[j];
            // The thinnest measure of the region that the ball at `j` is beside.
            let t = region
                .iter()
                .filter(|&&(i, t)| {
                    let o = &f.samples[i];
                    dot(o.n, s.n) >= -PARALLEL && dist(o.p, s.p) <= t / 2.0
                })
                .map(|r| r.1)
                .fold(f64::MAX, f64::min);
            t < f64::MAX && fills(p, j, t)
        })
}
