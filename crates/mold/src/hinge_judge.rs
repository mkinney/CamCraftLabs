//! The judgement of a marked living hinge (MOLD-HINGE, CamCraftLabs#626): the numbers of one
//! hinge against the limits of the rule, as findings. Provenance: our own code; the limits and
//! their source (EMME361 lecture slides, PDF pages 55 to 60) are in data/mold/rules.json.

use crate::catalog::{f2, faces_near, sure, t, tr};
use crate::hit::{Hit, HitSpec, hit};
use crate::rules::Rules;
use findings::{Severity, Suggestion};
use machinability::geom::V;
use serde::Serialize;

/// Geometry tolerance in mm.
const EPS: f64 = 1e-6;

/// What the judgement needs: the numbers of one hinge and its surroundings.
#[derive(Debug, Clone)]
pub struct Reading {
    pub web: f64,
    pub land: f64,
    /// None: no round was found at the shoulders (read as a sharp shoulder).
    pub radius: Option<f64>,
    /// The distance from the nearest set gate to the web; None: no gate is set.
    pub gate: Option<f64>,
    /// The weld-line hint that touches the hinge, in words.
    pub weld: Option<String>,
    pub material: String,
    pub faces: Vec<usize>,
    pub at: V,
}

/// One measurement of a hinge and its limit, in words.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fact {
    pub what: String,
    pub measured: String,
    pub limit: String,
}

/// What was measured on one marked hinge: its faces, then web, land, shoulder radius and gate
/// distance.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Facts {
    pub faces: Vec<usize>,
    pub readings: Vec<Fact>,
}

/// The measurements of one hinge against the limits of MOLD-HINGE.
pub fn facts(rules: &Rules, r: &Reading) -> Result<Facts, String> {
    let limit = |key: &str| rules.limit("MOLD-HINGE", key);
    let fact = |what: &'static str, measured: String, limit: String| Fact {
        what: t(what).into(),
        measured,
        limit,
    };
    let least = |x: f64| tr!("hinge.least", min = f2(x));
    Ok(Facts {
        faces: r.faces.clone(),
        readings: vec![
            fact(
                "hinge.fact.web",
                mm(r.web),
                tr!(
                    "hinge.fact.range",
                    min = limit("web_min")?,
                    max = limit("web_max")?
                ),
            ),
            fact(
                "hinge.fact.land",
                mm(r.land),
                least(limit("land_ratio")? * r.web),
            ),
            fact(
                "hinge.fact.radius",
                mm_or(r.radius, "hinge.no_round"),
                tr!("hinge.least", min = limit("radius_min")?),
            ),
            fact(
                "hinge.fact.gate",
                mm_or(r.gate, "hinge.no_gate"),
                least(limit("gate_land_ratio")? * r.land),
            ),
        ],
    })
}

fn mm(x: f64) -> String {
    tr!("hinge.mm", x = f2(x))
}

/// The length in mm, or the text `none` when there is none.
fn mm_or(x: Option<f64>, none: &'static str) -> String {
    x.map_or(t(none).to_string(), mm)
}

/// Judges one hinge against the limits of MOLD-HINGE.
pub fn judge(rules: &Rules, r: &Reading) -> Result<Vec<Hit>, String> {
    if ![r.web, r.land].iter().all(|x| x.is_finite() && *x > 0.0) {
        return Err(t("hinge.bad_numbers").into());
    }
    let ratio = rules.limit("MOLD-HINGE", "land_ratio")?;
    let r_min = rules.limit("MOLD-HINGE", "radius_min")?;
    let (w_min, w_max) = (
        rules.limit("MOLD-HINGE", "web_min")?,
        rules.limit("MOLD-HINGE", "web_max")?,
    );
    let gate_ratio = rules.limit("MOLD-HINGE", "gate_land_ratio")?;
    let radius = r.radius.unwrap_or(0.0);
    let gate_min = gate_ratio * r.land;
    let times = r.land / r.web;
    let sum = tr!(
        "hinge.why",
        web = f2(r.web),
        web_min = w_min,
        web_max = w_max,
        land = f2(r.land),
        times = f2(times),
        ratio = ratio,
        radius = mm_or(r.radius, "hinge.no_round.sharp"),
        radius_min = r_min,
        gate = mm_or(r.gate, "hinge.no_gate"),
        gate_min = f2(gate_min),
        gate_ratio = gate_ratio
    );
    let say = |sev: Option<Severity>,
               what: String,
               measure: (String, String),
               first_fix: Option<Suggestion>| {
        hit(
            rules,
            HitSpec {
                rule: "MOLD-HINGE",
                severity: sev,
                what,
                detail: faces_near(&r.faces, r.at),
                measure: Some(measure),
                extra: sum.clone(),
                first_fix,
                faces: r.faces.clone(),
                at: r.at,
            },
        )
    };
    let mut out = Vec::new();
    let need = ratio * r.web;
    if r.land < need - EPS {
        out.push(say(
            None,
            tr!(
                "hinge.land.what",
                land = f2(r.land),
                times = f2(times),
                web = f2(r.web),
                ratio = ratio
            ),
            (
                tr!("hinge.land.measure", land = f2(r.land), times = f2(times)),
                tr!(
                    "hinge.land.limit",
                    min = f2(need),
                    ratio = ratio,
                    web = f2(r.web)
                ),
            ),
            Some(sure(
                tr!("hinge.land.fix", min = f2(need)),
                tr!("hinge.land.cost"),
            )),
        ));
    }
    if radius < r_min - EPS {
        let what = match r.radius {
            Some(x) => tr!("hinge.radius.what", r = f2(x), min = r_min),
            None => tr!("hinge.radius.none.what", min = r_min),
        };
        out.push(say(
            None,
            what,
            (
                tr!("hinge.radius.measure", r = f2(radius)),
                tr!("hinge.least", min = r_min),
            ),
            Some(sure(
                tr!("hinge.radius.fix", min = r_min),
                tr!("hinge.radius.cost"),
            )),
        ));
    }
    if r.web < w_min - EPS || r.web > w_max + EPS {
        out.push(say(
            Some(Severity::Note),
            tr!("hinge.web.what", web = f2(r.web), min = w_min, max = w_max),
            (
                tr!("hinge.web.measure", web = f2(r.web)),
                tr!("hinge.web.limit", min = w_min, max = w_max),
            ),
            None,
        ));
    }
    if let Some(g) = r.gate.filter(|g| *g < gate_min - EPS) {
        out.push(say(
            None,
            tr!("hinge.gate.what", gate = f2(g), min = f2(gate_min)),
            (
                tr!("hinge.gate.measure", gate = f2(g)),
                tr!("hinge.gate.limit", min = f2(gate_min), ratio = gate_ratio),
            ),
            Some(sure(tr!("hinge.gate.fix"), tr!("hinge.gate.cost"))),
        ));
    }
    if let Some(w) = &r.weld {
        out.push(say(
            None,
            tr!("hinge.weld.what", weld = w),
            (tr!("hinge.weld.measure"), tr!("hinge.weld.limit")),
            Some(sure(tr!("hinge.weld.fix"), tr!("hinge.weld.cost"))),
        ));
    }
    if r.material != "pp" {
        out.push(say(
            Some(Severity::Note),
            tr!("hinge.material.what", material = r.material),
            (
                tr!("hinge.material.measure", material = r.material),
                tr!("hinge.material.limit"),
            ),
            None,
        ));
    }
    Ok(out)
}
