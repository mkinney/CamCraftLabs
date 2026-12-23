//! MOLD-WALL-VAR (CamCraftLabs#649): how much the main walls of a part vary overall, as
//! (thickest - thinnest) / nominal, against the limit of the resin's family. The main walls are
//! the regions of like thickness in the wall measures of `sample::Field`, without ribs, bosses,
//! thick sections (MOLD-THICK), marked flow leaders and regions too small to be a main wall, and
//! without a length through a solid part, where the inside ball nowhere fills the ray (`solid`).
//! The taper that the required draft gives a wall along the pull is not variation.
//! Provenance: our own geometry; the limits and their source (Bayer, pp. 20-22) are in
//! data/mold/rules.json, the resin families in data/mold/materials.json.

use crate::bosses::Boss;
use crate::catalog::{f0, f1, f2, sentences, tr};
use crate::draft::Needs;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::{Family, Material};
use crate::rules::Rules;
use crate::sample::{Field, dist};
use crate::settings::Settings;
use crate::topo::middle;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, scale, sub};
use std::collections::BTreeSet;

mod drafted;
mod leader;
mod near;
mod pair;
mod rim;
mod skin;
mod solid;
mod taper;

const RULE: &str = "MOLD-WALL-VAR";
/// The two skins of a main wall are within about 14 degrees of parallel (our own choice: a
/// steeper ray measures a wedge at a corner or a short transition, not a wall).
const PARALLEL: f64 = -0.97;
/// Two samples are neighbours within this many sample spacings.
const NEAR: f64 = 2.5;
/// Neighbours are of like thickness when they differ by at most this share of the thinner one,
/// plus this much per mm between them (a gentle taper is one region, a step is two), and never
/// by more than LIKE_MOST of it, so that wide samples do not join a pad to the wall round it.
const LIKE_SHARE: f64 = 0.05;
const LIKE_SLOPE: f64 = 0.05;
const LIKE_MOST: f64 = 0.1;
/// Two lengths within this many mm are the same length (our own choice, far below any wall): every
/// comparison of a width or a thickness with another in the rims and tapers of this rule allows
/// it, so that a rim exactly as wide as the nominal wall is not narrower than it by a rounding
/// error (review of CamCraftLabs#1080).
const SAME_LENGTH: f64 = 1e-3;
/// This share of a region's samples at each end is left out of its range (stray measures).
const STRAY: f64 = 0.02;
/// A skin within about 14 degrees of the pull is the side of a wall along it (our own choice).
const ALONG: f64 = 0.25;

/// What the rule measures on.
pub struct Part<'a> {
    pub brep: &'a Brep,
    pub field: &'a Field,
    pub nominal: f64,
    pub bosses: &'a [Boss],
    pub mesh: &'a Mesh,
    pub settings: &'a Settings,
    /// The draft that the draft rules ask for.
    pub needs: Needs,
}

/// A wall measure: the sample, and the thinnest and thickest that its wall is along the pull by
/// the taper of its required draft alone (both the measure itself on any other wall).
#[derive(Debug, Clone, Copy)]
pub struct Wall {
    pub sample: usize,
    pub lo: f64,
    pub hi: f64,
}

/// A main wall region: its wall measures and its thickness range in mm, where a drafted wall
/// counts with the thickness in its height that is nearest to the other walls. `lo` is above
/// `hi` when the draft explains more than the whole range.
#[derive(Debug, Clone)]
pub struct Region {
    pub walls: Vec<Wall>,
    pub lo: f64,
    pub hi: f64,
}

/// The part with the nominal wall of this rule (`rim::nominal`), where it has one.
fn with_nominal<'a>(p: &Part<'a>) -> Part<'a> {
    Part {
        nominal: rim::nominal(p.field).unwrap_or(p.nominal),
        ..*p
    }
}

/// True when sample `i`, or the face across the wall from it, is on one of `faces`.
fn on(field: &Field, i: usize, faces: &BTreeSet<usize>) -> bool {
    faces.contains(&field.samples[i].face) || field.ray[i].is_some_and(|(_, f)| faces.contains(&f))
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
    let mut out_of_it: BTreeSet<usize> = leaders.iter().copied().collect();
    for b in p.bosses {
        out_of_it.extend(b.faces.iter().chain(&b.hole_faces));
    }
    for r in crate::ribs::find(p.brep, p.field, p.settings.pull) {
        out_of_it.extend(r.sides);
    }
    let mut common = Common {
        top: crate::walls::thick_limit(rules, p.field, p.nominal)?,
        pad: rules.limit(RULE, "pad_area_share")?,
        out_of_it,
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
/// bosses and ribs; lettering too in the added rule), and the pairs of skins that tell a rim and the end of a wall behind a taper.
struct Common {
    top: f64,
    pad: f64,
    out_of_it: BTreeSet<usize>,
    pairs: taper::Pairs,
}

/// The thinnest and thickest of `regions`, when they vary by more than `limit` of the nominal wall.
fn varies(p: &Part, regions: &[Region], limit: f64) -> Option<(f64, f64)> {
    let lo = regions.iter().map(|r| r.lo).min_by(f64::total_cmp)?;
    let hi = regions.iter().map(|r| r.hi).max_by(f64::total_cmp)?;
    ((hi - lo) / p.nominal > limit + 1e-6).then_some((lo, hi))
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
    let measures = drafted::drafted(p, &kept.iter().map(|&k| walls[k]).collect::<Vec<_>>());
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
    let weight = match by {
        By::Earlier => Vec::new(),
        By::Added => pair::weights(field, &all),
    };
    let total: f64 = weight.iter().sum();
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
                    let area: f64 = g.iter().filter_map(|&k| weight.get(kept[k])).sum();
                    solid::is_main(p, &region, &all, (area, total), pad)
                }
            };
            (main || (region.len() >= 2 && taper::led_to_the_end(p, &region, pairs)))
                .then_some(of_it)
        })
        .filter_map(|g| {
            let walls: Vec<Wall> = g.iter().map(|&k| measures[k]).collect();
            let mut most: Vec<f64> = walls.iter().map(|w| w.hi).collect();
            let mut least: Vec<f64> = walls.iter().map(|w| w.lo).collect();
            most.sort_by(f64::total_cmp);
            least.sort_by(f64::total_cmp);
            let stray = (STRAY * walls.len() as f64) as usize;
            Some(Region {
                lo: *most.get(stray)?,
                hi: *least.get(walls.len() - 1 - stray)?,
                walls,
            })
        })
        .collect()
}

/// The gates to judge: those the user set, else the one the hints suggest.
pub fn gates(s: &Settings, hints: &[Hit]) -> Vec<(String, V)> {
    if s.gates.is_empty() {
        return hints
            .iter()
            .filter(|h| h.finding.rule_id == "MOLD-GATE")
            .map(|h| (tr!("wall_var.gate_suggested"), h.at))
            .collect();
    }
    s.gates
        .iter()
        .enumerate()
        .map(|(k, g)| (tr!("wall_var.gate_set", n = k + 1), *g))
        .collect()
}

/// The main wall at a gate: the wall measure nearest to it.
fn wall_at(field: &Field, regions: &[Region], gate: V) -> Option<Wall> {
    let d = |w: &Wall| dist(field.samples[w.sample].p, gate);
    regions
        .iter()
        .flat_map(|r| &r.walls)
        .min_by(|a, b| d(a).total_cmp(&d(b)))
        .copied()
}

/// MOLD-WALL-VAR: one finding when the main walls vary by more than the family's limit, and a
/// note for each marked flow leader that is thicker than the source allows one to be.
pub fn check(
    rules: &Rules,
    p: &Part,
    (id, mat): (&str, &Material),
    leaders: &[usize],
    gates: &[(String, V)],
) -> Result<Vec<Hit>, String> {
    let p = &with_nominal(p);
    let family = mat
        .family
        .ok_or_else(|| tr!("wall_var.no_family", material = id))?;
    let most = rules.limit(RULE, "leader_ratio")?;
    let mut out = leader::notes(rules, p, (id, family), leaders, most)?;
    let limit = rules.limit(
        RULE,
        match family {
            Family::Amorphous | Family::Filled => "low_shrink_ratio",
            Family::Semicrystalline => "crystalline_ratio",
        },
    )?;
    let regions = regions(rules, p, leaders)?;
    let Some((lo, hi)) = varies(p, &regions, limit) else {
        return Ok(out);
    };
    let ratio = (hi - lo) / p.nominal;
    // The marks go on the walls that are farther from the nominal one.
    let half = (lo + hi) / 2.0;
    let thicker = hi - p.nominal >= p.nominal - lo;
    let off: Vec<usize> = regions
        .iter()
        .flat_map(|r| &r.walls)
        .filter(|w| if thicker { w.lo > half } else { w.hi <= half })
        .map(|w| w.sample)
        .collect::<BTreeSet<usize>>()
        .into_iter()
        .collect();
    let faces: BTreeSet<usize> = off.iter().map(|&i| p.field.samples[i].face).collect();
    let faces: Vec<usize> = faces.into_iter().collect();
    // A point on the marked walls: the sample nearest their middle.
    let mid = middle(
        &off.iter()
            .map(|&i| p.field.samples[i].p)
            .collect::<Vec<_>>(),
    );
    let at = off
        .iter()
        .map(|&i| p.field.samples[i].p)
        .min_by(|a, b| dist(*a, mid).total_cmp(&dist(*b, mid)))
        .unwrap_or(mid);
    let mut extra = vec![tr!(
        "wall_var.why",
        material = mat.name,
        family = family.words(),
        percent = f0(100.0 * rules.limit(RULE, "pad_area_share")?)
    )];
    if family == Family::Semicrystalline {
        extra.push(tr!("wall_var.crystalline"));
    }
    for (name, g) in gates {
        let wall = wall_at(p.field, &regions, *g).filter(|w| w.hi < half);
        // The ray is the measure of each wall here, also where the field's own ball has no say.
        if let Some((t, _)) = wall.and_then(|w| p.field.ray[w.sample]) {
            extra.push(tr!("wall_var.gate", gate = name, at = p3(*g), t = f2(t)));
        }
    }
    out.push(hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!(
                "wall_var.what",
                thin = f2(lo),
                thick = f2(hi),
                percent = f0(100.0 * ratio)
            ),
            detail: tr!(
                if thicker {
                    "wall_var.place.thicker"
                } else {
                    "wall_var.place.thinner"
                },
                faces = face_list(&faces),
                at = p3(at)
            ),
            measure: Some((
                tr!(
                    "wall_var.measure",
                    percent = f1(100.0 * ratio),
                    thin = f2(lo),
                    thick = f2(hi),
                    nominal = f2(p.nominal)
                ),
                tr!("wall_var.limit", percent = 100.0 * limit, material = id),
            )),
            extra: sentences(&extra),
            first_fix: None,
            faces,
            at,
        },
    ));
    Ok(out)
}
