//! The feed and melt rules of gravity casting as checks on a mold's numbers (CamCraftLabs#235):
//! CAST-SPRUE (tapered, narrow end down), CAST-WELL, CAST-BASIN, CAST-GATING, CAST-RUNNER-END,
//! CAST-RISER (feeder modulus), CAST-VENT, and CAST-MELT (the pour against the crucible and the
//! most two people lift). `mold make` sizes its feed by these rules, so on its own mold only
//! notes remain; a feed that breaks a rule gets the rule's finding.
//! Provenance: our own code; the limits and sources are in data/mold/rules.json,
//! materials.json and crucibles.json.

use crate::cast_feed::density_lb_in3;
use crate::cast_part::cite;
use crate::data::{Row, Table};
use crate::fit::{MM_PER_IN, known};
use crate::hit::{Hit, HitSpec, hit, p3};
use crate::rules::Rules;
use findings::Severity;
use machinability::geom::V;
use serde::Serialize;

/// The numbers of a gravity feed system, in mm and mm2 unless named otherwise.
#[derive(Debug, Clone, Serialize)]
pub struct FeedCheck {
    pub choke_mm2: f64,
    /// Radius growth per length of the sprue, from its narrow end up.
    pub sprue_taper: f64,
    /// True when the narrow end of the sprue is at its bottom.
    pub narrow_end_down: bool,
    pub well_mm2: f64,
    pub well_depth: f64,
    pub runner_mm2: f64,
    pub runner_depth: f64,
    pub gate_mm2: f64,
    /// 0 when there is no basin.
    pub basin_depth: f64,
    /// The shortest runner extension past an ingate.
    pub extension: f64,
    /// The casting modulus and each riser's modulus.
    pub casting_modulus: f64,
    pub riser_moduli: Vec<f64>,
    pub vents: usize,
    /// Casting plus feed, the melt of one pour, mm3.
    pub melt_mm3: f64,
}

fn finding(
    rules: &Rules,
    rule: &'static str,
    sev: Option<Severity>,
    what: String,
    measure: Option<(String, String)>,
    at: V,
) -> Hit {
    hit(
        rules,
        HitSpec {
            rule,
            severity: sev,
            what,
            detail: format!("feed system, near {}", p3(at)),
            measure,
            extra: String::new(),
            first_fix: None,
            faces: Vec::new(),
            at,
        },
    )
}

/// The feed rules on a feed system; `at` marks the sprue.
pub fn feed(rules: &Rules, f: &FeedCheck, at: V) -> Result<Vec<Hit>, String> {
    let l = |r: &str, k: &str| rules.limit(r, k);
    let mut out = Vec::new();
    let a = f.choke_mm2;
    let taper = l("CAST-SPRUE", "taper_per_length")?;
    if !f.narrow_end_down || f.sprue_taper < taper - 1e-9 {
        out.push(finding(
            rules,
            "CAST-SPRUE",
            None,
            format!(
                "the sprue grows {:.4} per unit of length{}",
                f.sprue_taper,
                if f.narrow_end_down {
                    ""
                } else {
                    " with its narrow end up"
                }
            ),
            Some((
                format!("{:.4} per length", f.sprue_taper),
                format!("at least {taper} per length, narrow end down"),
            )),
            at,
        ));
    }
    let wr = l("CAST-WELL", "area_choke_ratio")?;
    let wd = l("CAST-WELL", "depth_runner_ratio")?;
    if f.well_mm2 < wr * a * (1.0 - 1e-6) || f.well_depth < wd * f.runner_depth * (1.0 - 1e-6) {
        out.push(finding(rules, "CAST-WELL", None, format!(
            "the well is {:.1} mm2 and {:.1} mm deep for a choke of {a:.1} mm2 and a runner {:.1} mm deep",
            f.well_mm2, f.well_depth, f.runner_depth
        ), Some((format!("{:.1} mm2, {:.1} mm deep", f.well_mm2, f.well_depth), format!("at least {:.1} mm2 and {:.1} mm deep", wr * a, wd * f.runner_depth))), at));
    }
    let over = l("CAST-BASIN", "pour_over_in3")?;
    let depth = l("CAST-BASIN", "depth_in")? * MM_PER_IN;
    let melt_in3 = f.melt_mm3 / MM_PER_IN.powi(3);
    if melt_in3 > over && f.basin_depth < depth - 1e-6 {
        out.push(finding(
            rules,
            "CAST-BASIN",
            None,
            format!(
                "{melt_in3:.1} in3 is poured and the basin is {:.1} mm deep",
                f.basin_depth
            ),
            Some((
                format!("basin {:.1} mm", f.basin_depth),
                format!("at least {depth:.1} mm over {over} in3"),
            )),
            at,
        ));
    }
    let rr = l("CAST-GATING", "permanent_runner_ratio")?;
    let gr = l("CAST-GATING", "permanent_gate_ratio")?;
    if f.runner_mm2 < rr * a * (1.0 - 1e-3) || f.gate_mm2 < gr * a * (1.0 - 1e-3) {
        out.push(finding(
            rules,
            "CAST-GATING",
            None,
            format!(
                "sprue : runner : gate is 1 : {:.2} : {:.2}",
                f.runner_mm2 / a,
                f.gate_mm2 / a
            ),
            Some((
                format!("1 : {:.2} : {:.2}", f.runner_mm2 / a, f.gate_mm2 / a),
                format!("1 : {rr} : {gr}"),
            )),
            at,
        ));
    }
    let ext = l("CAST-RUNNER-END", "length_in")? * MM_PER_IN;
    if f.extension < ext - 1e-6 {
        out.push(finding(
            rules,
            "CAST-RUNNER-END",
            None,
            format!("the runner runs {:.1} mm past the last ingate", f.extension),
            Some((
                format!("{:.1} mm", f.extension),
                format!("at least {ext:.1} mm"),
            )),
            at,
        ));
    }
    let mr = l("CAST-RISER", "modulus_ratio")?;
    let need = mr * f.casting_modulus;
    for m in f.riser_moduli.iter().filter(|m| **m < need * (1.0 - 1e-6)) {
        out.push(finding(
            rules,
            "CAST-RISER",
            None,
            format!(
                "a riser's modulus is {m:.2} mm for a casting modulus of {:.2} mm",
                f.casting_modulus
            ),
            Some((
                format!("{m:.2} mm"),
                format!("at least {need:.2} mm ({mr} x)"),
            )),
            at,
        ));
    }
    if f.vents == 0 {
        out.push(finding(
            rules,
            "CAST-VENT",
            None,
            "the mold has no vent".into(),
            None,
            at,
        ));
    }
    Ok(out)
}

/// The crucible to check the melt against: a row of crucibles.json, or a volume in cm3.
#[derive(Debug, Clone)]
pub enum Crucible {
    Row(String),
    Cm3(f64),
}

/// CAST-MELT: the pour against the crucible and against the most that two people lift. The
/// crucible's capacity for the metal is its own figure in lb when the source gives one for that
/// metal, otherwise the smallest volume its figures give (lb over that metal's liquid density).
pub fn melt(
    rules: &Rules,
    mats: &Table,
    crucibles: &Table,
    metal: (&str, &Row),
    melt_mm3: f64,
    crucible: Option<&Crucible>,
    at: V,
) -> Result<Vec<Hit>, String> {
    let (id, row) = metal;
    let (dens, dv) =
        density_lb_in3(row).ok_or(format!("mold make: no density for {id} in materials.json"))?;
    let melt_in3 = melt_mm3 / MM_PER_IN.powi(3);
    let lb = melt_in3 * dens;
    let kg = lb * 0.453_592_37;
    let cm3 = melt_mm3 / 1000.0;
    let mut out = Vec::new();
    let pour = format!("{cm3:.1} cm3 ({lb:.2} lb, {kg:.2} kg) of {}", row.name);
    let lift = rules.limit("CAST-MELT", "lift_two_people_lb")?;
    if lb > lift {
        out.push(finding(
            rules,
            "CAST-MELT",
            None,
            format!("the pour is {pour}, more than the {lift} lb two people can safely lift"),
            Some((format!("{lb:.1} lb"), format!("at most {lift} lb"))),
            at,
        ));
    }
    let (cap_mm3, how) = match crucible {
        None => {
            out.push(finding(rules, "CAST-MELT", Some(Severity::Note), format!(
                "the pour is {pour} (casting, sprue, well, runners, ingates and risers; the basin is not counted); no crucible was given, so check that yours holds it"
            ), None, at));
            return Ok(out);
        }
        Some(Crucible::Cm3(c)) => (c * 1000.0, format!("the given crucible of {c} cm3")),
        Some(Crucible::Row(cid)) => {
            let c = crucibles
                .rows
                .get(cid)
                .filter(|r| r.kind == "crucible")
                .ok_or(format!(
                    "crucible '{cid}': use one of {}",
                    crucibles
                        .rows
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                ))?;
            capacity(rules, mats, c, id, dens)?
        }
    };
    if melt_mm3 > cap_mm3 {
        out.push(finding(
            rules,
            "CAST-MELT",
            None,
            format!(
                "the pour is {pour}; {how} holds {:.1} cm3",
                cap_mm3 / 1000.0
            ),
            Some((
                format!("{cm3:.1} cm3"),
                format!("at most {:.1} cm3", cap_mm3 / 1000.0),
            )),
            at,
        ));
    } else {
        out.push(finding(
            rules,
            "CAST-MELT",
            Some(Severity::Note),
            format!(
                "the pour is {pour}; {how} holds {:.1} cm3 (density {dens:.4} lb/in3, {})",
                cap_mm3 / 1000.0,
                cite(rules, dv)
            ),
            None,
            at,
        ));
    }
    Ok(out)
}

/// A crucible row's capacity for metal `id` in mm3, and how it was found.
fn capacity(
    rules: &Rules,
    mats: &Table,
    c: &Row,
    id: &str,
    dens: f64,
) -> Result<(f64, String), String> {
    let lb_vol = |key: &str, metal: &str| -> Option<(f64, String)> {
        let v = known(c, key).filter(|v| v.unit.as_deref() == Some("lb"))?;
        let d = mats.rows.get(metal).and_then(density_lb_in3)?.0;
        let lb = v.max.or(v.min)?;
        Some((
            lb / d * MM_PER_IN.powi(3),
            format!("the {} ({lb} lb of {metal}, {})", c.name, cite(rules, v)),
        ))
    };
    let own = if id.starts_with("aluminium") {
        lb_vol("pour_aluminium", id)
    } else if id == "bronze" {
        lb_vol("pour_bronze", id)
    } else {
        None
    };
    if let Some(x) = own {
        return Ok(x);
    }
    let mut all: Vec<(f64, String)> = [
        ("pour_aluminium", "aluminium-a356"),
        ("pour_bronze", "bronze"),
    ]
    .iter()
    .filter_map(|(k, m)| lb_vol(k, m))
    .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (v, how) = all
        .into_iter()
        .next()
        .ok_or(format!("crucible {}: no capacity from a source", c.name))?;
    let _ = dens;
    Ok((
        v,
        format!("{how}, taken by volume for {id}: our arithmetic"),
    ))
}
