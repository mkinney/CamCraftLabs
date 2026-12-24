//! MOLD-WALL-VAR: the main wall regions of a part, by the two measures of the rule
//! (CamCraftLabs#649, #1053, #1068).
//! Provenance: our own geometry.

use super::{
    LIKE_MOST, LIKE_SHARE, LIKE_SLOPE, NEAR, PARALLEL, Part, RULE, Region, drafted, near, on, pair,
    solid, taper, with_nominal,
};
use crate::rules::Rules;
use crate::sample::{WALL_BALL_SHARE, ball_fits, dist};
use machinability::geom::{V, scale, sub};
use std::collections::BTreeSet;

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
    };
    let field = p.field;
    let by_the_ball = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &common.out_of_it))
        .filter_map(|i| field.wall(i).filter(|t| *t <= common.top).map(|t| (i, t)))
        .collect();
    let (by_the_ball, rescued) = over_a_narrow_edge(p, &common, by_the_ball);
    let earlier = regions_by(p, &common, By::Earlier, by_the_ball, &rescued);
    let mut out = Vec::new();
    if let Some(all) = taper::for_the_added(p, &mut common) {
        let every: Vec<usize> = (0..all.len()).collect();
        for g in Walls::new(p, &all).groups(&every) {
            let region: Vec<_> = g.iter().map(|&k| all[k]).collect();
            common.pairs.ledges_of(p, &region);
        }
        out = regions_by(p, &common, By::Added, all, &BTreeSet::new());
    }
    out.extend(earlier);
    Ok(out)
}

/// The wall measures of samples that a narrow edge keeps out of their own point (CamCraftLabs#1213):
/// a sample whose ray crosses a wall as far as a measure already in `set` does, within `near` of a
/// point of it (its own point or the point across it), of like thickness, and whose ray the wall
/// can host a ball of at least half its thickness along (`ball_on_the_ray`). On a fine mesh the
/// samples of a rim near the edge of its face lose their ball -- the ball that touches at the point
/// meets the taper of the tip there -- so `Field::wall` lets them go, and the ring of the rim's
/// measures would part into arcs each too small to be a main wall on its own. The ray, not the
/// ball at the point, says that the wall goes on: the rim of a wheel is 3 mm thick and 5 mm tall,
/// and a ball of 1.5 mm sits on the ray of its samples past the taper of the tip; the ring of a cup
/// is 1 mm tall, and its measures are the many the ball keeps out, so its width stays no wall. A
/// measure is added only beside a measure of the set, or of one added the same way, so a wall that
/// no measure of the ball reaches stays out. With the set are returned the samples the measures
/// were added for: they hold the region together and count in the size of its group's share, but
/// the whole the share is taken of, and the judgment of the wall and its range, stay with the
/// measures the ball accepts at their own point (`regions_by`).
fn over_a_narrow_edge(
    p: &Part,
    common: &Common,
    set: Vec<(usize, f64)>,
) -> (Vec<(usize, f64)>, BTreeSet<usize>) {
    let field = p.field;
    let near = NEAR * field.spacing;
    let mut have: BTreeSet<usize> = set.iter().map(|&(i, _)| i).collect();
    // The samples that could be measures of a wall in the set, were the ball not the judge: a ray
    // to the other side, within the thick limit, that `Field::wall` let go for its ball alone.
    let mut candidates: Vec<(usize, f64)> = (0..field.samples.len())
        .filter(|&i| {
            !have.contains(&i) && !on(field, i, &common.out_of_it) && field.facing[i] <= PARALLEL
        })
        .filter_map(|i| field.ray[i].map(|(t, _)| (i, t)))
        .filter(|&(i, t)| t <= common.top && field.wall(i).is_none())
        .collect();
    candidates.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let across = |i: usize, t: f64| sub(field.samples[i].p, scale(field.samples[i].n, t));
    let like = |ti: f64, tj: f64, d: f64| {
        let t = ti.min(tj);
        (ti - tj).abs() <= (LIKE_SHARE * t + LIKE_SLOPE * d).min(LIKE_MOST * t)
    };
    let mut out = set;
    let mut rescued = BTreeSet::new();
    loop {
        // The points of the measures of the set, each with its point across the wall.
        let grid = near::Grid::new(
            out.iter()
                .enumerate()
                .flat_map(|(k, &(i, t))| [(field.samples[i].p, k), (across(i, t), k)]),
            near,
        );
        let mut added = Vec::new();
        for &(i, t) in &candidates {
            if have.contains(&i) {
                continue;
            }
            let mut around: Vec<usize> = Vec::new();
            grid.around(field.samples[i].p, &mut around);
            grid.around(across(i, t), &mut around);
            let beside = around.iter().any(|&k| {
                let (j, tj) = out[k];
                let d = dist(field.samples[i].p, field.samples[j].p)
                    .min(dist(field.samples[i].p, across(j, tj)))
                    .min(dist(across(i, t), field.samples[j].p))
                    .min(dist(across(i, t), across(j, tj)));
                d <= near && like(t, tj, d)
            });
            if beside && ball_on_the_ray(p.mesh, field.samples[i].p, field.samples[i].n, t) {
                added.push((i, t));
                have.insert(i);
                rescued.insert(i);
            }
        }
        if added.is_empty() {
            break;
        }
        out.extend(added);
    }
    out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    (out, rescued)
}

/// True when a ball of at least half the ray `t` fits inside the part with its centre on the
/// inward ray from `p` (outward normal `n`): the centre keeps its radius below the skin and stays
/// before the far skin, so the ball is inside from the first skin to the ray's end (`ball_fits`
/// judges it against the mesh, not the sample points). The middle of the ray is tried first, where
/// a wall is thickest.
fn ball_on_the_ray(mesh: &machinability::geom::Mesh, p: V, n: V, t: f64) -> bool {
    let d = WALL_BALL_SHARE * t;
    let r = d / 2.0;
    for rho in [t / 2.0, r, t - r] {
        if rho < r - 1e-9 || rho > t - r + 1e-9 {
            continue;
        }
        // The point the ball of `ball_fits` touches at, so that its centre sits at depth `rho`.
        if ball_fits(mesh, sub(p, scale(n, rho - r)), n, d) {
            return true;
        }
    }
    false
}

/// The wall measures of a rule, for the groups of like thickness.
struct Walls {
    /// (sample, thickness, the point across the wall)
    at: Vec<(usize, f64, V)>,
    /// The two points of each measure.
    points: Vec<(V, V)>,
    near: f64,
}

impl Walls {
    fn new(p: &Part, all: &[(usize, f64)]) -> Walls {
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
    fn groups(&self, of: &[usize]) -> Vec<Vec<usize>> {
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
    pad: f64,
    pub(super) out_of_it: BTreeSet<usize>,
    pub(super) pairs: taper::Pairs,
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
fn regions_by(
    p: &Part,
    common: &Common,
    by: By,
    all: Vec<(usize, f64)>,
    rescued: &BTreeSet<usize>,
) -> Vec<Region> {
    let field = p.field;
    let (pad, pairs) = (common.pad, &common.pairs);
    // The measures of `all` that are the height of a rim or a ledge, and the others.
    let (rims, kept): (Vec<usize>, Vec<usize>) =
        (0..all.len()).partition(|&k| pairs.ledge[all[k].0]);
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
    // The whole the share is taken of, as the earlier rule knew it: the measures the ball accepts
    // at their own point. A measure a narrow edge added (CamCraftLabs#1213) is the glue that keeps
    // a parted wall together and counts in its group, but it is not of the whole, or the regions
    // the ball already found would be pushed under the share by it (the floor of a blind hole and
    // the thin end of a box at 5 % on `main`).
    let kept_ball = kept
        .iter()
        .filter(|&&k| !rescued.contains(&all[k].0))
        .count();
    let all_ball = all.iter().filter(|&&(i, _)| !rescued.contains(&i)).count();
    groups
        .into_iter()
        .filter_map(|g| {
            let region: Vec<_> = g.iter().map(|&k| all[kept[k]]).collect();
            let share = |a: usize, b: usize| a as f64 >= pad * b as f64;
            // The measures of the judgment: the group without the ones a narrow edge kept out of
            // their own point (CamCraftLabs#1213), as above.
            let judged: Vec<(usize, f64)> = g
                .iter()
                .filter(|&&k| !rescued.contains(&all[kept[k]].0))
                .map(|&k| all[kept[k]])
                .collect();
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
                    // The measures of the wall's own share: the ball-accepted measures, and the
                    // ones a narrow edge added only while the wall would part without them
                    // (CamCraftLabs#1213). The added measures join the share when the
                    // ball-accepted measures of the group form more than one cluster of their own
                    // -- a rim of a fine mesh parts into arcs the ball lets go at the tip taper,
                    // and the added measures are the glue that holds the rim together. A wall the
                    // ball already holds as one piece takes no help from them, or the width of a
                    // low foot ring would pass the share (CamCraftLabs#1203).
                    let of_the_wall = if g.len() > judged.len() {
                        let alone: Vec<usize> = g
                            .iter()
                            .filter(|&&k| !rescued.contains(&all[kept[k]].0))
                            .map(|&k| kept[k])
                            .collect();
                        let parts = alone.len() >= 2 && walls.groups(&alone).len() >= 2;
                        if parts { g.len() } else { judged.len() }
                    } else {
                        judged.len()
                    };
                    share(of_the_wall, kept_ball)
                        && share(of_the_wall + rims.len(), all_ball)
                        && solid::is_wall_earlier(p, &judged, pairs)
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
            (main || (judged.len() >= 2 && taper::led_to_the_end(p, &judged, pairs)))
                .then_some(of_it)
        })
        .filter_map(|g| {
            // The measures a narrow edge kept out of their own point (CamCraftLabs#1213) hold the
            // region together and count in its share, but the judgment of the wall and its range
            // are of the measures the ball accepts at their own point, as the heights of rims and
            // ledges are counted in the share and left out of the regions: so the width of a low
            // rim stays no wall (CamCraftLabs#1183, #1203), and the ends of a taper are not reached
            // by the rescue (the ruling of CamCraftLabs#1037).
            let g: Vec<usize> = g
                .into_iter()
                .filter(|&k| !rescued.contains(&all[kept[k]].0))
                .collect();
            Region::of(g.iter().map(|&k| measures[k]).collect())
        })
        .map(|r| Region {
            land: by == By::Added,
            ..r
        })
        .collect()
}
