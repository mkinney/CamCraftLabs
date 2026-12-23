//! MOLD-WALL-VAR (CamCraftLabs#649): how much the main walls of a part vary overall, as
//! (thickest - thinnest) / nominal, against the limit of the resin's family. The main walls are
//! the regions of like thickness in the wall measures of `sample::Field`, without ribs, bosses,
//! thick sections (MOLD-THICK), marked flow leaders, regions too small to be a main wall, lengths
//! through a solid part, where the inside ball nowhere fills the ray (`solid`), and those to the
//! round in the corner of two walls (`root_rounds`). The taper of the required draft is no variation.
//! Provenance: our own geometry; the limits and their source (Bayer, pp. 20-22) are in
//! data/mold/rules.json, the resin families in data/mold/materials.json.

use crate::bosses::Boss;
use crate::catalog::{f0, f1, f2, sentences, tr};
use crate::draft::{Needs, is_inside};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::{Family, Material};
use crate::rules::Rules;
use crate::sample::{Field, dist};
use crate::settings::Settings;
use crate::topo::{cluster, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot, scale, sub};
use std::collections::{BTreeMap, BTreeSet};

mod rim;
mod skin;
mod solid;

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

/// True when sample `i`, or the face across the wall from it, is on one of `faces`.
fn on(field: &Field, i: usize, faces: &BTreeSet<usize>) -> bool {
    faces.contains(&field.samples[i].face) || field.ray[i].is_some_and(|(_, f)| faces.contains(&f))
}

/// The wall measures `walls` (sample, thickness) with the range that required draft explains. A
/// wall whose two skins run along the pull may taper by the draft that both need together; only
/// the taper it has counts, and what goes beyond the need stays variation.
fn drafted(p: &Part, walls: &[(usize, f64, V)]) -> Vec<Wall> {
    let (field, pull) = (p.field, p.settings.pull);
    let height = |i: usize| dot(field.samples[i].p, pull);
    // The two faces of the wall at a sample, when both run along the pull.
    let sides = |i: usize| {
        let (a, b) = (field.samples[i].face, field.ray[i]?.1);
        let along = |n: V| dot(n, pull).abs() <= ALONG;
        (along(field.samples[i].n) && along(field.back[i])).then_some((a.min(b), a.max(b)))
    };
    // For each pair of faces: the ends of their wall along the pull.
    let mut ends: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
    for &(i, _, _) in walls {
        if let Some(key) = sides(i) {
            let e = ends.entry(key).or_insert((f64::MAX, f64::MIN));
            *e = (e.0.min(height(i)), e.1.max(height(i)));
        }
    }
    // The taper in mm per mm of height that the draft of each pair's two faces may give.
    let need = |f: usize| {
        let core = is_inside(p.mesh, field, &field.of_face(f), pull);
        p.needs
            .face(core, p.settings.textured(f))
            .to_radians()
            .tan()
    };
    let most: BTreeMap<(usize, usize), f64> = ends
        .keys()
        .map(|&(a, b)| ((a, b), need(a) + need(b)))
        .collect();
    let lean = |n: V| dot(n, pull).clamp(-1.0, 1.0).asin().tan();
    walls
        .iter()
        .map(|&(i, t, _)| {
            let even = Wall {
                sample: i,
                lo: t,
                hi: t,
            };
            let Some(key) = sides(i) else { return even };
            let (Some((low, high)), Some(most)) = (ends.get(&key), most.get(&key)) else {
                return even;
            };
            // Two skins that both look up make a wall that gets thinner upward.
            let slope = -(lean(field.samples[i].n) + lean(field.back[i])).clamp(-most, *most);
            let (a, b) = (
                t + slope * (low - height(i)),
                t + slope * (high - height(i)),
            );
            Wall {
                sample: i,
                lo: a.min(b),
                hi: a.max(b),
            }
        })
        .collect()
}

/// The main wall regions of the part.
pub fn regions(rules: &Rules, p: &Part, leaders: &[usize]) -> Result<Vec<Region>, String> {
    let field = p.field;
    let nominal = rim::nominal(field).unwrap_or(p.nominal);
    let top = crate::walls::thick_limit(rules, field, nominal)?;
    let pad = rules.limit(RULE, "pad_area_share")?;
    let mut out_of_it: BTreeSet<usize> = leaders.iter().copied().collect();
    for b in p.bosses {
        out_of_it.extend(b.faces.iter().chain(&b.hole_faces));
    }
    for r in crate::ribs::find(p.brep, field, p.settings.pull) {
        out_of_it.extend(r.sides);
    }
    out_of_it.extend(crate::round_radius::root_rounds(p.brep, nominal));
    let pairs = solid::pairs(p, nominal);
    // (sample, thickness, the point across the wall), without the heights of rims and ledges.
    let walls: Vec<(usize, f64, V)> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &out_of_it))
        .filter_map(|i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
        .filter(|&(i, t)| !rim::is_ledge(p, i, t, nominal, &pairs))
        .map(|(i, t)| {
            let s = &field.samples[i];
            (i, t, sub(s.p, scale(s.n, t)))
        })
        .collect();
    let measures = drafted(p, &walls);
    let near = NEAR * field.spacing;
    let groups = cluster(walls.len(), |a, b| {
        let ((i, ti, across), (j, tj, _)) = (walls[a], walls[b]);
        let q = field.samples[j].p;
        let d = dist(field.samples[i].p, q).min(dist(across, q));
        let t = ti.min(tj);
        d <= near && (ti - tj).abs() <= (LIKE_SHARE * t + LIKE_SLOPE * d).min(LIKE_MOST * t)
    });
    Ok(groups
        .into_iter()
        .filter(|g| {
            let region: Vec<_> = g.iter().map(|&k| (walls[k].0, walls[k].1)).collect();
            // A region behind a taper at an end of the part is a wall at any share: the pair of
            // its skins and the taper are the evidence, not its area (CamCraftLabs#1068). A pad or
            // a ridge with sloped sides in the middle of a plate is the end of no wall and keeps
            // the share (review of CamCraftLabs#1080).
            let share = g.len() as f64 >= pad * walls.len() as f64;
            (share && solid::is_wall(p, &region))
                || (g.len() >= 2 && solid::led_to_the_end(p, &region, &pairs))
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
        .collect())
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
    let family = mat
        .family
        .ok_or_else(|| tr!("wall_var.no_family", material = id))?;
    let nominal = rim::nominal(p.field).unwrap_or(p.nominal);
    let mut out = leader_notes(rules, p, (id, family), leaders, nominal)?;
    let limit = rules.limit(
        RULE,
        match family {
            Family::Amorphous | Family::Filled => "low_shrink_ratio",
            Family::Semicrystalline => "crystalline_ratio",
        },
    )?;
    let regions = regions(rules, p, leaders)?;
    let thin = regions.iter().min_by(|a, b| a.lo.total_cmp(&b.lo));
    let thick = regions.iter().max_by(|a, b| a.hi.total_cmp(&b.hi));
    let (Some(thin), Some(thick)) = (thin, thick) else {
        return Ok(out);
    };
    let (lo, hi) = (thin.lo, thick.hi);
    let ratio = (hi - lo) / nominal;
    if ratio <= limit + 1e-6 {
        return Ok(out);
    }
    // The marks go on the walls that are farther from the nominal one.
    let half = (lo + hi) / 2.0;
    let thicker = hi - nominal >= nominal - lo;
    let off: Vec<usize> = regions
        .iter()
        .flat_map(|r| &r.walls)
        .filter(|w| if thicker { w.lo > half } else { w.hi <= half })
        .map(|w| w.sample)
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
        if let Some(t) = wall.and_then(|w| p.field.wall(w.sample)) {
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
                    nominal = f2(nominal)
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

/// A note for each marked flow leader thicker than the nominal wall by more than the source's
/// limit. A marked face that measures no wall is refused: the mark would do nothing.
fn leader_notes(
    rules: &Rules,
    p: &Part,
    (id, family): (&str, Family),
    leaders: &[usize],
    nominal: f64,
) -> Result<Vec<Hit>, String> {
    let most = rules.limit(RULE, "leader_ratio")?;
    let mut out = Vec::new();
    for &f in leaders {
        let t = crate::walls::face_wall(p.field, f).ok_or_else(|| tr!("wall.no_face", face = f))?;
        let over = t / nominal - 1.0;
        if over <= most + 1e-6 {
            continue;
        }
        let points: Vec<V> = p
            .field
            .of_face(f)
            .into_iter()
            .map(|i| p.field.samples[i].p)
            .collect();
        let at = middle(&points);
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: Some(Severity::Note),
                what: tr!(
                    "wall_var.leader.what",
                    face = f,
                    t = f2(t),
                    percent = f0(100.0 * over)
                ),
                detail: tr!("place.face", face = f, at = p3(at)),
                measure: Some((
                    tr!("wall_var.leader.measure", t = f2(t)),
                    tr!(
                        "wall_var.leader.limit",
                        max = f2(nominal * (1.0 + most)),
                        nominal = f2(nominal),
                        percent = 100.0 * most
                    ),
                )),
                extra: if family == Family::Semicrystalline {
                    tr!("wall_var.leader.why", material = id)
                } else {
                    String::new()
                },
                first_fix: None,
                faces: vec![f],
                at,
            },
        ));
    }
    Ok(out)
}
