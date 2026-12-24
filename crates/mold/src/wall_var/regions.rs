//! MOLD-WALL-VAR: the main wall regions of a part, by the two measures of the rule
//! (CamCraftLabs#649, #1053, #1068).
//! Provenance: our own geometry.

use super::{
    LIKE_MOST, LIKE_SHARE, LIKE_SLOPE, NEAR, PARALLEL, Part, RULE, Region, drafted, near, on, pair,
    solid, taper, with_nominal,
};
use crate::rules::Rules;
use crate::sample::dist;
use machinability::geom::{V, scale, sub};
use std::collections::BTreeSet;

/// The faces that are no main wall: the marked flow `leaders`, the bosses and the ribs.
pub(super) fn no_wall(p: &Part, leaders: &[usize]) -> BTreeSet<usize> {
    let mut out_of_it: BTreeSet<usize> = leaders.iter().copied().collect();
    for b in p.bosses {
        out_of_it.extend(b.faces.iter().chain(&b.hole_faces));
    }
    for r in crate::ribs::find(p.brep, p.field, p.settings.pull) {
        out_of_it.extend(r.sides);
    }
    out_of_it
}

/// The rule that picks the main walls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    /// The ball of the field measures each wall, and a region is a wall on its own skin
    /// (CamCraftLabs#1034, #1035).
    Earlier,
    /// Also the pair of faces measures a wall, and a region may be a wall by a ball on a skin
    /// beside it, for the land behind a taper only (CamCraftLabs#1053).
    Added,
}

/// The main wall regions of the part: those of the added measure of CamCraftLabs#1053, and each
/// region of the earlier rule that it judges rightly; a sample may be in one of each. The added
/// measure finds narrow thick edges behind a taper, but its pair samples can join a region that
/// the earlier rule judges rightly and lose it; such a wall is kept (review of CamCraftLabs#1063).
pub fn regions(rules: &Rules, p: &Part, leaders: &[usize]) -> Result<Vec<Region>, String> {
    let p = &with_nominal(p);
    // What both rules leave out and their limits, found once.
    let mut common = Common {
        top: crate::walls::thick_limit(rules, p.field, p.nominal)?,
        pad: rules.limit(RULE, "pad_area_share")?,
        out_of_it: no_wall(p, leaders),
        pairs: taper::pairs(p),
    };
    let earlier = regions_by(p, &common, By::Earlier);
    let mut out = Vec::new();
    if taper::for_the_added(p, &mut common) {
        out = regions_by(p, &common, By::Added);
    }
    out.extend(earlier);
    Ok(out)
}

/// What both rules that pick the main walls use: the thickest a main wall may be, the share of
/// the wall measures that a main wall has at least, the faces left out (marked flow leaders,
/// bosses and ribs; lettering too in the added rule), and the pairs of skins that tell a rim and the
/// end of a wall behind a taper.
pub(super) struct Common {
    pub(super) top: f64,
    pad: f64,
    pub(super) out_of_it: BTreeSet<usize>,
    pub(super) pairs: taper::Pairs,
}

/// The main wall regions of the part by the rule `by`. Both rules leave the heights of rims and
/// ledges out of the regions, but count the share of a region over all measures, those heights
/// too: without them the width of a low rib passed the share (the ruling on CamCraftLabs#1080).
/// In the earlier rule a left-out measure beside a region and as thick counts for it: the samples
/// at the corners of its own skin, counted against it only, took a thick end under the share. That
/// rule also needs the share of the measures that are left in, so that these samples lift no lip
/// over it.
/// Both keep a region behind a taper at an end of the part at any share: the pair of its skins and
/// the taper are the evidence, not its area (CamCraftLabs#1068).
fn regions_by(p: &Part, common: &Common, by: By) -> Vec<Region> {
    let field = p.field;
    let (top, pad, pairs) = (common.top, common.pad, &common.pairs);
    let at = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &common.out_of_it))
        .collect::<Vec<_>>();
    let all: Vec<(usize, f64)> = match by {
        By::Earlier => at
            .iter()
            .filter_map(|&i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
            .collect(),
        By::Added => pair::measures(p, &at, top),
    };
    // The measures of `all` that are the height of a rim or a ledge, and the others.
    let (rims, kept): (Vec<usize>, Vec<usize>) =
        (0..all.len()).partition(|&k| pairs.ledge[all[k].0]);
    // (sample, thickness, the point across the wall)
    let walls: Vec<(usize, f64, V)> = all
        .iter()
        .map(|&(i, t)| {
            let s = &field.samples[i];
            (i, t, sub(s.p, scale(s.n, t)))
        })
        .collect();
    let measures = drafted(p, &kept.iter().map(|&k| walls[k]).collect::<Vec<_>>());
    let near = NEAR * field.spacing;
    let points: Vec<(V, V)> = walls.iter().map(|w| (field.samples[w.0].p, w.2)).collect();
    let like = |a: usize, b: usize| {
        let ((i, ti, across), (j, tj, _)) = (walls[a], walls[b]);
        let q = field.samples[j].p;
        let d = dist(field.samples[i].p, q).min(dist(across, q));
        let t = ti.min(tj);
        d <= near && (ti - tj).abs() <= (LIKE_SHARE * t + LIKE_SLOPE * d).min(LIKE_MOST * t)
    };
    let of_kept: Vec<(V, V)> = kept.iter().map(|&k| points[k]).collect();
    let groups = near::cluster_near(&of_kept, near, |a, b| like(kept[a], kept[b]));
    let beside = near::beside(&points, (&kept, &rims), near, like);
    let areas = match by {
        By::Earlier => Vec::new(),
        By::Added => pair::areas(p, &all),
    };
    let skin: f64 = areas.iter().sum();
    groups
        .into_iter()
        .filter_map(|g| {
            let region: Vec<_> = g.iter().map(|&k| all[kept[k]]).collect();
            let share = |a: usize, b: usize| a as f64 >= pad * b as f64;
            // The added measure speaks only for the wall behind a taper, by the measures that are
            // behind it: the height of a lip is no wall, and the width of a bar, a few percent more
            // than its thickness, joins the region and is not its thickness (CamCraftLabs#1099).
            let of_it: Vec<usize> = match by {
                By::Earlier => g.clone(),
                By::Added => {
                    let behind = taper::behind(p, &region, pairs);
                    g.iter().zip(behind).filter(|x| x.1).map(|x| *x.0).collect()
                }
            };
            if of_it.is_empty() {
                return None;
            }
            let main = match by {
                By::Earlier => {
                    let rims: BTreeSet<usize> =
                        g.iter().flat_map(|&k| &beside[k]).copied().collect();
                    share(g.len(), kept.len())
                        && share(g.len() + rims.len(), all.len())
                        && solid::is_wall_earlier(p, &region)
                }
                By::Added => {
                    // The share is of the true area: a count of samples makes the narrow top of a
                    // low ridge too wide (review of CamCraftLabs#1063 at 440e040b).
                    let of: Vec<(usize, f64)> = (g.iter())
                        .filter_map(|&k| Some((all[kept[k]].0, *areas.get(kept[k])?)))
                        .collect();
                    pair::skin_area(field, &of) >= pad * skin && solid::is_wall(p, &region)
                }
            };
            (main || (region.len() >= 2 && taper::led_to_the_end(p, &region, pairs)))
                .then_some(of_it)
        })
        .filter_map(|g| Region::of(g.iter().map(|&k| measures[k]).collect()))
        .map(|r| Region {
            land: by == By::Added,
            ..r
        })
        .collect()
}
