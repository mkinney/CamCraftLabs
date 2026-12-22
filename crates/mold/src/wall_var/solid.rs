//! MOLD-WALL-VAR (CamCraftLabs#1034): tells a main wall from a length through a solid part, by the
//! ball inside the part that touches both skins.
//! Provenance: our own geometry; the shares are our own choices.

use super::{LIKE_MOST, PARALLEL, Part};
use crate::sample::{Field, ball_fits, ball_fits_slid, dist};
use machinability::geom::{V, dot, len, scale, sub};
use std::collections::BTreeMap;

/// The samples whose ray meets each face, grouped by the face they come from and their
/// thickness: the two skins of a wall face each other across it (CamCraftLabs#1053).
type Pairs = BTreeMap<(usize, usize), Vec<f64>>;

/// The wall measure of sample `i` when the ball of the field does not measure it: every ray of the face the ray meets meets the face of `i` back at
/// the same thickness, within LIKE_MOST, so the two skins face each other across a wall of that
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

/// True when the region of (sample, thickness), one of `all` the wall measures, is a main wall: it
/// has at least the share `pad` of them, and the ball fills it. A region that has the share only
/// with the samples that the pair of faces measures needs the ball beside it: at fine samples
/// those fill the sides of a low rib up to its edges, and the ball between them reaches down into
/// the plate (reviews of CamCraftLabs#1063).
pub(super) fn is_main(p: &Part, region: &[(usize, f64)], all: &[(usize, f64)], pad: f64) -> bool {
    let share = |a: usize, b: usize| a as f64 >= pad * b as f64;
    let ball = |of: &[(usize, f64)]| of.iter().filter(|w| p.field.wall(w.0).is_some()).count();
    if share(ball(region), ball(all)) {
        is_wall(p, region)
    } else {
        share(region.len(), all.len()) && filled_beside(p, region)
    }
}

/// In a main wall the inside ball reaches at least this share of the ray: it touches both skins.
/// Where it nowhere does, the ray is a length through a solid part (our own choice).
const FILLS: f64 = 0.9;

/// True when the region of (sample, thickness) is a wall: the inside ball fills it at one
/// sample or more, or fills the part right beside it. One is enough: in a part about as wide as
/// it is thick the ball fits only under the middle, where few samples are. The mesh decides, so
/// a stray sample does not pass: the ball of the field is too large on wide samples.
fn is_wall(p: &Part, region: &[(usize, f64)]) -> bool {
    region.iter().any(|&(i, t)| fills(p, i, t)) || filled_beside(p, region)
}

/// True when the ball at sample `i` reaches the share FILLS of the thickness `t`.
fn fills(p: &Part, i: usize, t: f64) -> bool {
    let s = &p.field.samples[i];
    p.field.ball[i] >= FILLS * t && ball_fits(p.mesh, s.p, s.n, FILLS * t)
}

/// True when a ball that fills the thickness of the region touches a skin parallel or opposite
/// to the region's own skin right beside it, at any sample spacing. A thick edge behind a taper
/// is such a wall: its end face keeps the ball out of the narrow edge, and the ball sits on the
/// skin opposite the edge, under the taper, slid within the region's own radius. The ball must
/// fill the region's thickness and not only the wall where it is: a thin wall beside a solid
/// length does not make the length a wall. The part must also be about that thick where the ball
/// comes to rest, measured through its centre: a plate holds a ball as wide as a low rim on it, but
/// the part goes on behind the ball, so it touches no second skin and says nothing about the rim.
/// The thickness at the host does not tell: from a step on the rim the ball slides down into the
/// plate (reviews of CamCraftLabs#1063).
fn filled_beside(p: &Part, region: &[(usize, f64)]) -> bool {
    let f = p.field;
    (0..f.samples.len())
        .filter(|&j| region.iter().all(|r| r.0 != j))
        .any(|j| {
            let s = &f.samples[j];
            // A region sample whose skin the ball at `j` may touch: parallel or opposite to the
            // skin of `j`, within the region's own diameter of the sample or of the point across
            // the wall from it.
            let beside = |i: usize, t: f64| {
                let o = &f.samples[i];
                dot(o.n, s.n).abs() >= -PARALLEL
                    && dist(s.p, o.p).min(dist(s.p, sub(o.p, scale(o.n, t)))) <= t
            };
            // The thinnest measure of the region that the ball at `j` is beside.
            let t = region
                .iter()
                .filter(|&&(i, t)| beside(i, t))
                .map(|&(_, t)| t)
                .fold(f64::MAX, f64::min);
            // The ball of the region's thickness fits at `j`, slid along its own skin by at
            // most the region's radius; its centre stays within that radius of the region, or of
            // the point across the wall from it, measured along the skin: the depth of the
            // centre below the skin of `j` is the ball's own radius, not reach
            // (CamCraftLabs#1053).
            t < f64::MAX
                && ball_fits_slid(p.mesh, s.p, s.n, FILLS * t, t / 2.0).is_some_and(|c| {
                    let along = |q: V| {
                        let v = sub(c, q);
                        len(sub(v, scale(s.n, dot(v, s.n))))
                    };
                    let to = |way: V| p.mesh.hit(c, way).map(|(d, _)| d);
                    let through = to(s.n).zip(to(scale(s.n, -1.0))).map(|(a, b)| a + b);
                    through.is_some_and(|w| w <= (1.0 + LIKE_MOST) * t)
                        && region.iter().any(|&(i, t_o)| {
                            let o = &f.samples[i];
                            dot(o.n, s.n).abs() >= -PARALLEL
                                && along(o.p).min(along(sub(o.p, scale(o.n, t_o)))) <= t / 2.0
                        })
                })
        })
}
