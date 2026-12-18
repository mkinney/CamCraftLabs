//! MOLD-WALL-VAR (CamCraftLabs#649): how much the main walls of a part vary overall, as
//! (thickest - thinnest) / nominal, against the limit of the resin's family. The main walls are
//! the regions of like thickness in the wall measures of `sample::Field`, without ribs, bosses,
//! thick sections (MOLD-THICK), marked flow leaders and regions too small to be a main wall.
//! Provenance: our own geometry; the limits and their source (Bayer, pp. 20 and 22) are in
//! data/mold/rules.json, the resin families in data/mold/materials.json.

use crate::bosses::Boss;
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::{Family, Material};
use crate::rules::Rules;
use crate::sample::{Field, dist};
use crate::settings::Settings;
use crate::topo::{cluster, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{V, scale, sub};
use std::collections::BTreeSet;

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
/// This share of a region's samples at each end is left out of its range (stray measures).
const STRAY: f64 = 0.02;

/// What the rule measures on.
pub struct Part<'a> {
    pub brep: &'a Brep,
    pub field: &'a Field,
    pub nominal: f64,
    pub bosses: &'a [Boss],
}

/// A main wall region: its samples (indices of the field) and its thickness range in mm.
#[derive(Debug, Clone)]
pub struct Region {
    pub samples: Vec<usize>,
    pub lo: f64,
    pub hi: f64,
}

/// True when sample `i`, or the face across the wall from it, is on one of `faces`.
fn on(field: &Field, i: usize, faces: &BTreeSet<usize>) -> bool {
    faces.contains(&field.samples[i].face) || field.ray[i].is_some_and(|(_, f)| faces.contains(&f))
}

/// The main wall regions of the part.
pub fn regions(rules: &Rules, p: &Part, leaders: &[usize]) -> Result<Vec<Region>, String> {
    let field = p.field;
    let top = crate::walls::thick_limit(rules, field, p.nominal)?;
    let pad = rules.limit(RULE, "pad_area_share")?;
    let mut out_of_it: BTreeSet<usize> = leaders.iter().copied().collect();
    for b in p.bosses {
        out_of_it.extend(b.faces.iter().chain(&b.hole_faces));
    }
    for r in crate::ribs::find(p.brep, field) {
        out_of_it.extend(r.sides);
    }
    // (sample, thickness, the point across the wall)
    let walls: Vec<(usize, f64, V)> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL && !on(field, i, &out_of_it))
        .filter_map(|i| field.wall(i).filter(|t| *t <= top).map(|t| (i, t)))
        .map(|(i, t)| {
            let s = &field.samples[i];
            (i, t, sub(s.p, scale(s.n, t)))
        })
        .collect();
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
        .filter(|g| g.len() as f64 >= pad * walls.len() as f64)
        .filter_map(|g| {
            let mut t: Vec<f64> = g.iter().map(|&k| walls[k].1).collect();
            t.sort_by(f64::total_cmp);
            let stray = (STRAY * t.len() as f64) as usize;
            Some(Region {
                lo: *t.get(stray)?,
                hi: *t.get(t.len() - 1 - stray)?,
                samples: g.iter().map(|&k| walls[k].0).collect(),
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
            .map(|h| ("The suggested gate".to_string(), h.at))
            .collect();
    }
    s.gates
        .iter()
        .enumerate()
        .map(|(k, g)| (format!("Gate {} as set", k + 1), *g))
        .collect()
}

/// The main wall at a gate: the wall measure of the nearest sample of the regions.
fn wall_at(field: &Field, regions: &[Region], gate: V) -> Option<f64> {
    regions
        .iter()
        .flat_map(|r| &r.samples)
        .min_by(|a, b| {
            let d = |i: usize| dist(field.samples[i].p, gate);
            d(**a).total_cmp(&d(**b))
        })
        .and_then(|&i| field.wall(i))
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
        .ok_or(format!("material '{id}': no resin family"))?;
    let mut out = leader_notes(rules, p, (id, family), leaders)?;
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
    let ratio = (hi - lo) / p.nominal;
    if ratio <= limit + 1e-6 {
        return Ok(out);
    }
    // The marks go on the walls that are farther from the nominal one.
    let half = (lo + hi) / 2.0;
    let thicker = hi - p.nominal >= p.nominal - lo;
    let off: Vec<usize> = regions
        .iter()
        .flat_map(|r| &r.samples)
        .copied()
        .filter(|&i| p.field.wall(i).is_some_and(|t| (t > half) == thicker))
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
    let mut extra = format!(
        "{} is {}. The main walls are measured without ribs, bosses, thick sections, marked flow leaders and regions under {:.0} % of the wall area (our own choice).",
        mat.name,
        family.words(),
        100.0 * rules.limit(RULE, "pad_area_share")?
    );
    if family == Family::Semicrystalline {
        extra.push_str(" The source gives no number for such a resin, only that it takes less than a low-shrink one; half is our own reading (OPEN-WALL-VAR-CRYSTALLINE).");
    }
    for (name, g) in gates {
        if let Some(t) = wall_at(p.field, &regions, *g).filter(|t| *t < half) {
            extra.push_str(&format!(
                " {name}, near {}, is in the thinner wall ({t:.2} mm): fill from the thick wall to the thin one, not the other way.",
                p3(*g)
            ));
        }
    }
    out.push(hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: format!(
                "the main walls go from {lo:.2} to {hi:.2} mm, {:.0} % of the nominal wall",
                100.0 * ratio
            ),
            detail: format!(
                "the {} walls, faces {} near {}",
                if thicker { "thicker" } else { "thinner" },
                face_list(&faces),
                p3(at)
            ),
            measure: Some((
                format!(
                    "variation {:.1} % ({lo:.2} to {hi:.2} mm, nominal wall {:.2} mm)",
                    100.0 * ratio,
                    p.nominal
                ),
                format!("at most {} % for {id}", 100.0 * limit),
            )),
            extra,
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
) -> Result<Vec<Hit>, String> {
    let most = rules.limit(RULE, "leader_ratio")?;
    let mut out = Vec::new();
    for &f in leaders {
        let t = crate::walls::face_wall(p.field, f).ok_or(format!(
            "flow-leader face F{f} measures no wall; mark a flat face of the thicker channel"
        ))?;
        let over = t / p.nominal - 1.0;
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
                what: format!(
                    "the flow leader on F{f} is {t:.2} mm, {:.0} % thicker than the nominal wall",
                    100.0 * over
                ),
                detail: format!("F{f} near {}", p3(at)),
                measure: Some((
                    format!("flow leader {t:.2} mm"),
                    format!(
                        "at most {:.2} mm (nominal wall {:.2} mm + {} %)",
                        p.nominal * (1.0 + most),
                        p.nominal,
                        100.0 * most
                    ),
                )),
                extra: if family == Family::Semicrystalline {
                    format!("The source gives this limit for low-shrink resins; {id} shrinks more, so keep the leader thinner still.")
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
