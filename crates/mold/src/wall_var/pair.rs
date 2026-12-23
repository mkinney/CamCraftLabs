//! MOLD-WALL-VAR (CamCraftLabs#1053): the wall measures of the rule, by the ball of the field or by
//! the two faces that carry one thickness to each other, and the share of the skins each stands for.
//! Provenance: our own geometry; the shares are our own choices.

use super::solid::is_wall;
use super::{LIKE_MOST, Part};
use crate::sample::{Field, dist};
use machinability::geom::{V, add, scale, sub};
use std::collections::BTreeMap;

/// The samples whose ray meets each face, grouped by the face they come from and their
/// thickness: the two skins of a wall face each other across it (CamCraftLabs#1053).
type Pairs = BTreeMap<(usize, usize), Vec<f64>>;

/// The wall measure of sample `i` when the ball of the field does not measure it: every ray of the
/// face that its ray meets comes back to the face of `i` at the same thickness, within LIKE_MOST, so the two skins face each other across a wall of that
/// one thickness (CamCraftLabs#1053). The point ball shrinks near a convex corner where a taper
/// meets an edge as the samples get finer, and a narrow thick edge behind a taper then stops
/// measuring its own wall; the face across does not shrink with the samples. A pair of skins
/// across a taper carries every thickness along it back, and that pair proves nothing beyond
/// the ray itself, so it does not measure.
fn pair_measure(field: &Field, i: usize, pairs: &Pairs) -> Option<f64> {
    let (t, f) = field.ray[i]?;
    let list = pairs.get(&(field.samples[i].face, f))?;
    let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t;
    let one =
        list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o));
    one.then_some(t)
}

/// The wall measures (sample, thickness) up to `top` of the samples `at`: by the ball of the field,
/// else by the pair of faces. Two faces that only the pair measures must be a wall by themselves:
/// the two sides of a low rib carry its width back to each other, and a width close to the
/// thickness of the plate would join the region of the plate, which is a wall, and pass with it
/// (reviews of CamCraftLabs#1063).
pub(super) fn measures(p: &Part, at: &[usize], top: f64) -> Vec<(usize, f64)> {
    let field = p.field;
    // The thickness each face carries back to the face its rays meet.
    let mut pairs: Pairs = BTreeMap::new();
    for (i, sm) in field.samples.iter().enumerate() {
        if let Some((t, f)) = field.ray[i] {
            pairs.entry((f, sm.face)).or_default().push(t);
        }
    }
    // A face across that has no sample whose ray comes back, as the skin under an edge narrower
    // than the spacing: the rays back are cast from the points across the wall instead (review
    // of CamCraftLabs#1063 at 14bcca42). Where the face across has samples, they decide.
    let mut cast: Pairs = BTreeMap::new();
    for &i in at {
        let (sm, Some((t, f))) = (&field.samples[i], field.ray[i]) else {
            continue;
        };
        if pairs.contains_key(&(sm.face, f)) {
            continue;
        }
        let inward = scale(field.back[i], -1.0);
        let q = add(sub(sm.p, scale(sm.n, t)), scale(inward, 1e-3));
        let back = p.mesh.hit(q, inward).and_then(|(d, k)| {
            let tri = p.mesh.tris.get(k)?;
            (tri.face == sm.face).then_some(d + 1e-3)
        });
        if let Some(d) = back {
            cast.entry((sm.face, f)).or_default().push(d);
        }
    }
    pairs.extend(cast);
    for list in pairs.values_mut() {
        list.sort_by(f64::total_cmp);
    }
    let mut out: Vec<(usize, f64)> = Vec::new();
    // The measures that only the pair of faces gives, by pair.
    let mut only: BTreeMap<(usize, usize), Vec<(usize, f64)>> = BTreeMap::new();
    for &i in at {
        let Some((_, f)) = field.ray[i] else { continue };
        let face = field.samples[i].face;
        if let Some(t) = field.wall(i) {
            out.push((i, t));
        } else if let Some(t) = pair_measure(field, i, &pairs).filter(|&t| t <= top) {
            let key = (face.min(f), face.max(f));
            only.entry(key).or_default().push((i, t));
        }
    }
    out.extend(only.into_values().filter(|w| is_wall(p, w)).flatten());
    out.retain(|&(_, t)| t <= top);
    out.sort_by_key(|&(i, _)| i);
    out
}

/// The share of the wall skins that each of `all` the wall measures stands for: 1, or 2 when no
/// wall measure is within a sample spacing of the point across the wall from it. Then the skin
/// across has no samples there, as under an edge narrower than the spacing behind a taper, whose
/// region counted one of its two skins and fell under the pad share (review of CamCraftLabs#1063
/// at 92c41fc1).
pub(super) fn weights(field: &Field, all: &[(usize, f64)]) -> Vec<f64> {
    let s = field.spacing;
    let cell = |q: V| q.map(|x| (x / s).floor() as i64);
    let mut grid: BTreeMap<[i64; 3], Vec<V>> = BTreeMap::new();
    for &(i, _) in all {
        let q = field.samples[i].p;
        grid.entry(cell(q)).or_default().push(q);
    }
    let near = |q: V| {
        let c = cell(q);
        (-1..=1).any(|a| {
            (-1..=1).any(|b| {
                (-1..=1).any(|d| {
                    grid.get(&[c[0] + a, c[1] + b, c[2] + d])
                        .is_some_and(|l| l.iter().any(|&o| dist(o, q) <= s))
                })
            })
        })
    };
    all.iter()
        .map(|&(i, t)| {
            let o = &field.samples[i];
            if near(sub(o.p, scale(o.n, t))) {
                1.0
            } else {
                2.0
            }
        })
        .collect()
}
