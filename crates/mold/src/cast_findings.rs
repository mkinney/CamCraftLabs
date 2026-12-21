//! The feed and melt rules of gravity casting as checks on a mold's numbers (CamCraftLabs#235):
//! CAST-SPRUE (tapered, narrow end down), CAST-WELL, CAST-BASIN, CAST-GATING, CAST-RUNNER-END,
//! CAST-RISER (feeder modulus), CAST-VENT, and CAST-MELT (the pour against the crucible and the
//! most two people lift). `mold make` sizes its feed by these rules, so on its own mold only
//! notes remain; a feed that breaks a rule gets the rule's finding.
//! Provenance: our own code; the limits and sources are in data/mold/rules.json,
//! materials.json and crucibles.json.

use crate::cast_feed::density_lb_in3;
use crate::cast_part::cite;
use crate::catalog::{t, tr};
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
            detail: tr!("feed_check.place", at = p3(at)),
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
            tr!(
                "feed_check.sprue.what",
                taper = format!("{:.4}", f.sprue_taper),
                orientation = if f.narrow_end_down {
                    ""
                } else {
                    t("feed_check.sprue.up")
                }
            ),
            Some((
                tr!(
                    "feed_check.sprue.measure",
                    taper = format!("{:.4}", f.sprue_taper)
                ),
                tr!("feed_check.sprue.limit", taper = taper),
            )),
            at,
        ));
    }
    let wr = l("CAST-WELL", "area_choke_ratio")?;
    let wd = l("CAST-WELL", "depth_runner_ratio")?;
    if f.well_mm2 < wr * a * (1.0 - 1e-6) || f.well_depth < wd * f.runner_depth * (1.0 - 1e-6) {
        out.push(finding(
            rules,
            "CAST-WELL",
            None,
            tr!(
                "feed_check.well.what",
                area = format!("{:.1}", f.well_mm2),
                depth = format!("{:.1}", f.well_depth),
                a = format!("{:.1}", a),
                runner_depth = format!("{:.1}", f.runner_depth)
            ),
            Some((
                tr!(
                    "feed_check.well.measure",
                    area = format!("{:.1}", f.well_mm2),
                    depth = format!("{:.1}", f.well_depth)
                ),
                tr!(
                    "feed_check.well.limit",
                    area = format!("{:.1}", wr * a),
                    depth = format!("{:.1}", wd * f.runner_depth)
                ),
            )),
            at,
        ));
    }
    let over = l("CAST-BASIN", "pour_over_in3")?;
    let depth = l("CAST-BASIN", "depth_in")? * MM_PER_IN;
    let melt_in3 = f.melt_mm3 / MM_PER_IN.powi(3);
    if melt_in3 > over && f.basin_depth < depth - 1e-6 {
        out.push(finding(
            rules,
            "CAST-BASIN",
            None,
            tr!(
                "feed_check.basin.what",
                melt_in3 = format!("{:.1}", melt_in3),
                basin_depth = format!("{:.1}", f.basin_depth)
            ),
            Some((
                tr!(
                    "feed_check.basin.measure",
                    depth = format!("{:.1}", f.basin_depth)
                ),
                tr!(
                    "feed_check.basin.limit",
                    depth = format!("{:.1}", depth),
                    over = over
                ),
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
            tr!(
                "feed_check.gating.what",
                runner_ratio = format!("{:.2}", f.runner_mm2 / a),
                gate_ratio = format!("{:.2}", f.gate_mm2 / a)
            ),
            Some((
                tr!(
                    "feed_check.gating.measure",
                    runner_ratio = format!("{:.2}", f.runner_mm2 / a),
                    gate_ratio = format!("{:.2}", f.gate_mm2 / a)
                ),
                tr!("feed_check.gating.limit", rr = rr, gr = gr),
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
            tr!(
                "feed_check.extension.what",
                length = format!("{:.1}", f.extension)
            ),
            Some((
                tr!(
                    "feed_check.extension.measure",
                    length = format!("{:.1}", f.extension)
                ),
                tr!("feed_check.extension.limit", ext = format!("{:.1}", ext)),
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
            tr!(
                "feed_check.riser.what",
                m = format!("{:.2}", m),
                casting_modulus = format!("{:.2}", f.casting_modulus)
            ),
            Some((
                tr!("feed_check.riser.measure", m = format!("{:.2}", m)),
                tr!(
                    "feed_check.riser.limit",
                    need = format!("{:.2}", need),
                    mr = mr
                ),
            )),
            at,
        ));
    }
    if f.vents == 0 {
        out.push(finding(
            rules,
            "CAST-VENT",
            None,
            t("feed_check.no_vent").into(),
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
    let (dens, dv) = density_lb_in3(row).ok_or(tr!("feed_check.no_density", id = id))?;
    let melt_in3 = melt_mm3 / MM_PER_IN.powi(3);
    let lb = melt_in3 * dens;
    let kg = lb * 0.453_592_37;
    let cm3 = melt_mm3 / 1000.0;
    let mut out = Vec::new();
    let pour = tr!(
        "feed_check.pour",
        cm3 = format!("{:.1}", cm3),
        lb = format!("{:.2}", lb),
        kg = format!("{:.2}", kg),
        material = row.name
    );
    let lift = rules.limit("CAST-MELT", "lift_two_people_lb")?;
    if lb > lift {
        out.push(finding(
            rules,
            "CAST-MELT",
            None,
            tr!("feed_check.lift.what", pour = pour, lift = lift),
            Some((
                tr!("feed_check.lift.measure", lb = format!("{:.1}", lb)),
                tr!("feed_check.lift.limit", lift = lift),
            )),
            at,
        ));
    }
    let (cap_mm3, how) = match crucible {
        None => {
            out.push(finding(
                rules,
                "CAST-MELT",
                Some(Severity::Note),
                tr!("feed_check.no_crucible", pour = pour),
                None,
                at,
            ));
            return Ok(out);
        }
        Some(Crucible::Cm3(c)) => (c * 1000.0, tr!("feed_check.given_crucible", c = c)),
        Some(Crucible::Row(cid)) => {
            let c = crucibles
                .rows
                .get(cid)
                .filter(|r| r.kind == "crucible")
                .ok_or(tr!(
                    "feed_check.bad_crucible",
                    cid = cid,
                    list = crucibles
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
            tr!(
                "feed_check.capacity.what",
                pour = pour,
                how = how,
                capacity = format!("{:.1}", cap_mm3 / 1000.0)
            ),
            Some((
                tr!("feed_check.capacity.measure", cm3 = format!("{:.1}", cm3)),
                tr!(
                    "feed_check.capacity.limit",
                    capacity = format!("{:.1}", cap_mm3 / 1000.0)
                ),
            )),
            at,
        ));
    } else {
        out.push(finding(
            rules,
            "CAST-MELT",
            Some(Severity::Note),
            tr!(
                "feed_check.capacity.note",
                pour = pour,
                how = how,
                capacity = format!("{:.1}", cap_mm3 / 1000.0),
                dens = format!("{:.4}", dens),
                source = cite(rules, dv)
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
            tr!(
                "feed_check.capacity.source",
                crucible = c.name,
                lb = lb,
                metal = metal,
                source = cite(rules, v)
            ),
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
        .ok_or(tr!("feed_check.no_capacity", crucible = c.name))?;
    let _ = dens;
    Ok((v, tr!("feed_check.capacity.volume", how = how, id = id)))
}
