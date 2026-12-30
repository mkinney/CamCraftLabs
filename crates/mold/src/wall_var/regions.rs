//! MOLD-WALL-VAR: the main wall regions of a part, by the two measures of the rule
//! (CamCraftLabs#649, #1053, #1068).
//! Provenance: our own geometry.

use super::{
    LIKE_MOST, LIKE_SHARE, LIKE_SLOPE, NEAR, PARALLEL, Part, RULE, Region, Wall, drafted,
    foot_ring, near, on, pair, plate_rim, solid, taper, wheel, with_nominal,
};
use crate::rules::Rules;
use crate::sample::dist;
use machinability::geom::{V, scale, sub};
use std::collections::{BTreeMap, BTreeSet};

/// The faces that are no main wall: the marked flow `leaders`, the bosses, the ribs and the rounds
/// in the corner of two walls. `p` has the nominal wall of the rule (`with_nominal`).
pub(super) fn no_wall(p: &Part, leaders: &[usize]) -> BTreeSet<usize> {
    let mut out_of_it: BTreeSet<usize> = leaders.iter().copied().collect();
    for b in p.bosses {
        out_of_it.extend(b.faces.iter().chain(&b.hole_faces));
    }
    for r in crate::ribs::find(p.brep, p.field, p.settings.pull) {
        out_of_it.extend(r.sides);
    }
    out_of_it.extend(crate::round_radius::root_rounds(p.brep, p.nominal));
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
        rings: BTreeSet::new(),
    };
    let field = p.field;
    let by_the_ball: Vec<(usize, f64)> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &common.out_of_it))
        .filter_map(|i| field.wall(i).filter(|t| *t <= common.top).map(|t| (i, t)))
        .collect();
    // The measures of a low foot ring under a cup are the width of the ring, not a wall of the part
    // (CamCraftLabs#1284): both rules leave them out of their regions, as they do the heights of
    // rims and ledges, and count them in the share over all measures. So is the width of a low rim
    // on one face of a plate a lip on the plate (CamCraftLabs#1322); its thickness is kept by the
    // pairs to tell the height of the rim with the plate from a thick end of the plate. The height
    // of a low rib shows by itself that it is no thick end (CamCraftLabs#1436).
    for &(i, t) in &by_the_ball {
        if foot_ring::is_ring_measure(p, i, t, &common.pairs) {
            common.rings.insert(i);
        } else if let Some(top) = plate_rim::plate_rim_top(p, i, t, &common.pairs) {
            common.rings.insert(i);
            common.pairs.rim_widths.push((top, t));
        } else if plate_rim::is_rib_height(p, i, t, &common.pairs) {
            common.rings.insert(i);
        }
    }
    // Asked once: the skins of a measure do not change below, so neither does the answer.
    let asked: BTreeMap<usize, f64> = by_the_ball.iter().copied().collect();
    let mut earlier = regions_by(p, &common, By::Earlier, by_the_ball);
    earlier.extend(wheel::rims(p, &common, &earlier));
    let mut out = Vec::new();
    if let Some(all) = taper::for_the_added(p, &mut common) {
        // A ring measure the ball rejects is no measure of the added rule either.
        for &(i, t) in all.iter().filter(|(i, t)| asked.get(i) != Some(t)) {
            if !common.rings.contains(&i)
                && (foot_ring::is_ring_measure(p, i, t, &common.pairs)
                    || plate_rim::plate_rim_top(p, i, t, &common.pairs).is_some()
                    || plate_rim::is_rib_height(p, i, t, &common.pairs))
            {
                common.rings.insert(i);
            }
        }
        let every: Vec<usize> = (0..all.len()).collect();
        for g in Walls::new(p, &all).groups(&every) {
            let region: Vec<_> = g.iter().map(|&k| all[k]).collect();
            common.pairs.ledges_of(p, &region);
        }
        out = regions_by(p, &common, By::Added, all);
    }
    out.extend(earlier);
    Ok(out)
}

/// The wall measures of a rule, for the groups of like thickness.
pub(super) struct Walls {
    /// (sample, thickness, the point across the wall)
    pub(super) at: Vec<(usize, f64, V)>,
    /// The two points of each measure.
    points: Vec<(V, V)>,
    near: f64,
}

impl Walls {
    pub(super) fn new(p: &Part, all: &[(usize, f64)]) -> Walls {
        let of = |i: usize| &p.field.samples[i];
        let across = |i: usize, t: f64| sub(of(i).p, scale(of(i).n, t));
        let at: Vec<_> = all.iter().map(|&(i, t)| (i, t, across(i, t))).collect();
        Walls {
            points: at.iter().map(|w| (of(w.0).p, w.2)).collect(),
            at,
            near: NEAR * p.field.spacing,
        }
    }

    /// True when two measures are beside each other and as thick.
    fn like(&self, a: usize, b: usize) -> bool {
        let ((ti, tj), (point, across)) = ((self.at[a].1, self.at[b].1), self.points[a]);
        let q = self.points[b].0;
        let d = dist(point, q).min(dist(across, q));
        let t = ti.min(tj);
        d <= self.near && (ti - tj).abs() <= (LIKE_SHARE * t + LIKE_SLOPE * d).min(LIKE_MOST * t)
    }

    /// The groups of like thickness among the measures `of`, as places in that list.
    pub(super) fn groups(&self, of: &[usize]) -> Vec<Vec<usize>> {
        let points: Vec<(V, V)> = of.iter().map(|&k| self.points[k]).collect();
        near::cluster_near(&points, self.near, |a, b| self.like(of[a], of[b]))
    }
}

/// What both rules that pick the main walls use: the thickest a main wall may be, the share of
/// the wall measures that a main wall has at least, the faces left out (marked flow leaders,
/// bosses and ribs; lettering too in the added rule), and the pairs of skins that tell a rim and the
/// end of a wall behind a taper.
pub(super) struct Common {
    pub(super) top: f64,
    pub(super) pad: f64,
    pub(super) out_of_it: BTreeSet<usize>,
    pub(super) pairs: taper::Pairs,
    /// The samples whose measure is the width of a low foot ring under a cup
    /// (`foot_ring::is_ring_measure`, CamCraftLabs#1284).
    pub(super) rings: BTreeSet<usize>,
}

/// The main wall regions of the part by the rule `by`, from `all` its wall measures (sample,
/// thickness). Both rules leave the heights of rims and ledges out of the regions, but count the
/// share of a region over all measures, those heights too: without them the width of a low rib passed the share (the ruling on CamCraftLabs#1080).
/// In the earlier rule a left-out measure beside a region and as thick counts for it: the samples
/// at the corners of its own skin, counted against it only, took a thick end under the share. That
/// rule also needs the share of the measures that are left in, so that these samples lift no lip
/// over it.
/// Both keep a region behind a taper at an end of the part at any share: the pair of its skins and
/// the taper are the evidence, not its area (CamCraftLabs#1068).
fn regions_by(p: &Part, common: &Common, by: By, all: Vec<(usize, f64)>) -> Vec<Region> {
    let field = p.field;
    let (pad, pairs) = (common.pad, &common.pairs);
    // The measures of `all` that are the height of a rim or a ledge, the width of a foot ring
    // (CamCraftLabs#1284), and the others. The thick end of a step at the end of the part
    // (CamCraftLabs#1099) is a wall of its own, so the ledge rule leaves it in.
    let (rims, kept): (Vec<usize>, Vec<usize>) = (0..all.len()).partition(|&k| {
        let i = all[k].0;
        (pairs.ledge[i] && pairs.step_end[i].is_none()) || common.rings.contains(&i)
    });
    let walls = Walls::new(p, &all);
    let measures = drafted(p, &kept.iter().map(|&k| walls.at[k]).collect::<Vec<_>>());
    let groups = walls.groups(&kept);
    let beside = near::beside(&walls.points, (&kept, &rims), walls.near, |a, b| {
        walls.like(a, b)
    });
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
                    // The thick end of a step at the end of the part is a wall at any share: the
                    // pair of its skins and the step are the evidence, not its area, as the land
                    // behind a taper is (CamCraftLabs#1068, #1099). Few samples stand on a short
                    // end, and no ball fills it.
                    let stepped = region.iter().all(|&(i, _)| pairs.step_end[i].is_some());
                    stepped
                        || (share(g.len(), kept.len())
                            && share(g.len() + rims.len(), all.len())
                            && solid::is_wall_earlier(p, &region, pairs))
                }
                By::Added => {
                    // The share is of the true area: a count of samples makes the narrow top of a
                    // low ridge too wide (review of CamCraftLabs#1063 at 440e040b).
                    let of: Vec<(usize, f64)> = (g.iter())
                        .filter_map(|&k| Some((all[kept[k]].0, *areas.get(kept[k])?)))
                        .collect();
                    // The height of a low rim with the plate is no wall of the added rule either:
                    // the ball fills the rim and the plate together, and the plate under the rim
                    // is the wall (CamCraftLabs#1322).
                    pair::skin_area(field, &of) >= pad * skin
                        && solid::is_wall(p, &region)
                        && !plate_rim::is_rim_height(p, &region, pairs)
                }
            };
            // The slope of a low rim on one face of a plate leads to no wall (CamCraftLabs#1322).
            // Only the height of such a rim is asked for: a turned thick end with a small chamfer
            // or a rounded edge is a wall by its taper (review of CamCraftLabs#1405).
            let led = region.len() >= 2
                && taper::led_to_the_end(p, &region, pairs)
                && !plate_rim::is_rim_height(p, &region, pairs);
            (main || led).then_some(of_it)
        })
        .filter_map(|g| Region::of(g.iter().map(|&k| measures[k]).collect()))
        .map(|r| {
            let step = |w: &Wall| {
                let s = pairs.step_end[w.sample]?;
                Some((w.sample, s.riser?, s.from))
            };
            let steps: Vec<_> = r.walls.iter().filter_map(step).collect();
            let risers: BTreeMap<usize, f64> = steps.iter().map(|s| (s.1, s.2)).collect();
            let faces = |(&skin, &from): (&usize, &f64)| {
                let tris = pairs.skins.tris(p.mesh, skin);
                tris.map(move |t| (t.face, from))
            };
            Region {
                land: by == By::Added,
                steps: steps.iter().map(|s| (s.0, s.2)).collect(),
                risers: risers.iter().flat_map(faces).collect(),
                ..r
            }
        })
        .collect()
}
