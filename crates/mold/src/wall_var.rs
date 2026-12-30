//! MOLD-WALL-VAR (CamCraftLabs#649): how much the main walls of a part vary overall, as
//! (thickest - thinnest) / nominal, against the limit of the resin's family. The main walls are
//! the regions of like thickness in the wall measures of `sample::Field`, without ribs, bosses,
//! thick sections (MOLD-THICK), marked flow leaders and regions too small to be a main wall, and
//! without a length through a solid part, where the inside ball nowhere fills the ray (`solid`),
//! one to the round in the corner of two walls (`root_rounds`), or the width of a bar that is
//! thinner the other way (`bar`).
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
use machinability::geom::{Mesh, V};
use std::collections::{BTreeMap, BTreeSet};

mod bar;
mod drafted;
mod foot_ring;
mod goes_on;
mod land;
mod leader;
mod near;
mod pad;
mod pair;
mod plate_rim;
mod regions;
mod rim;
mod rises;
mod skin;
mod solid;
mod taper;
mod wheel;

use drafted::drafted;
pub use regions::regions;
use regions::{Common, no_wall};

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
    /// Its thickness as measured.
    pub t: f64,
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
    /// Its measures are of the land behind a taper, by the added measure of CamCraftLabs#1053.
    pub land: bool,
    /// Its samples on the thick end of an upright step at the end of the part, each with how thick the
    /// wall is that the end rises from (CamCraftLabs#1099).
    pub steps: BTreeMap<usize, f64>,
    /// The faces of the steps up to those ends, each with that thickness: a measure from one of them is
    /// how long the end is, no wall (`bar::without_widths`).
    pub risers: BTreeMap<usize, f64>,
}

impl Region {
    /// The region of `walls`; None when there are none.
    fn of(walls: Vec<Wall>) -> Option<Region> {
        let mut most: Vec<f64> = walls.iter().map(|w| w.hi).collect();
        let mut least: Vec<f64> = walls.iter().map(|w| w.lo).collect();
        most.sort_by(f64::total_cmp);
        least.sort_by(f64::total_cmp);
        let stray = (STRAY * walls.len() as f64) as usize;
        Some(Region {
            lo: *most.get(stray)?,
            hi: *least.get(walls.len().checked_sub(1 + stray)?)?,
            walls,
            land: false,
            steps: BTreeMap::new(),
            risers: BTreeMap::new(),
        })
    }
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

/// The thinnest and the thickest of the main walls in mm; None when there is none.
fn range(regions: &[Region]) -> Option<(f64, f64)> {
    let lo = regions.iter().map(|r| r.lo).min_by(f64::total_cmp)?;
    let hi = regions.iter().map(|r| r.hi).max_by(f64::total_cmp)?;
    Some((lo, hi))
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
    let mut out = leader::notes(rules, p, (id, family), leaders, (p.nominal, most))?;
    let limit = rules.limit(
        RULE,
        match family {
            Family::Amorphous | Family::Filled => "low_shrink_ratio",
            Family::Semicrystalline => "crystalline_ratio",
        },
    )?;
    let mut regions = regions(rules, p, leaders)?;
    let over = |r: &[Region]| range(r).filter(|(lo, hi)| (hi - lo) / p.nominal > limit + 1e-6);
    if over(&regions).is_none() {
        return Ok(out);
    }
    // Only a part with a finding is asked for the widths of its bars: leaving them out can take a
    // finding away or correct its range, and gives none to a part that had none. The regions are
    // made with them: the ball that shows a wall may sit at a sample on the side of the bar.
    let skip = no_wall(p, leaders);
    // The taper tells that a land is the thick end of the wall, also on a strip a little narrower
    // than that end is thick (CamCraftLabs#1053). Its height only gives the range: the widths alone
    // must pass the limit, or a bar with a wall that hardly varies got a finding.
    let (lands, others) = regions.into_iter().partition(|r| r.land);
    let [high, wide] = bar::lands(lands, p);
    let top = crate::walls::thick_limit(rules, p.field, p.nominal)?;
    let pad = rules.limit(RULE, "pad_area_share")?;
    regions = bar::without_widths(others, p, &skip, (top, pad));
    let walls = regions.len();
    regions.extend(wide);
    if over(&regions).is_some() {
        regions.truncate(walls);
        regions.extend(high);
    }
    if over(&regions).is_none() {
        // The widths were all that told of a step: ask every bar how thick it is before the finding
        // goes (review of CamCraftLabs#1115).
        regions.extend(bar::thickness(p, &skip, top, pad));
    }
    let Some((lo, hi)) = over(&regions) else {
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
        if let Some(w) = wall_at(p.field, &regions, *g).filter(|w| w.hi < half) {
            extra.push(tr!("wall_var.gate", gate = name, at = p3(*g), t = f2(w.t)));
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
