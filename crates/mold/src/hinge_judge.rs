//! The judgement of a marked living hinge (MOLD-HINGE, CamCraftLabs#626): the numbers of one
//! hinge against the limits of the rule, as findings. Provenance: our own code; the limits and
//! their source (EMME361 lecture slides, PDF pages 55 to 60) are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use findings::{Confidence, Severity, Suggestion};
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
    let fact = |what: &str, measured: String, limit: String| Fact {
        what: what.into(),
        measured,
        limit,
    };
    let or = |x: Option<f64>, none: &str| x.map_or(none.to_string(), |x| format!("{x:.2} mm"));
    Ok(Facts {
        faces: r.faces.clone(),
        readings: vec![
            fact(
                "web",
                format!("{:.2} mm", r.web),
                format!("{} to {} mm", limit("web_min")?, limit("web_max")?),
            ),
            fact(
                "land",
                format!("{:.2} mm", r.land),
                format!("at least {:.2} mm", limit("land_ratio")? * r.web),
            ),
            fact(
                "shoulder radius",
                or(r.radius, "none found"),
                format!("at least {} mm", limit("radius_min")?),
            ),
            fact(
                "gate distance",
                or(r.gate, "no gate set"),
                format!("at least {:.2} mm", limit("gate_land_ratio")? * r.land),
            ),
        ],
    })
}

fn fix(text: String, trade_off: &str) -> Option<Suggestion> {
    Some(Suggestion {
        fix: text,
        trade_off: trade_off.into(),
        confidence: Confidence::Sure,
    })
}

/// Judges one hinge against the limits of MOLD-HINGE.
pub fn judge(rules: &Rules, r: &Reading) -> Result<Vec<Hit>, String> {
    if ![r.web, r.land].iter().all(|x| x.is_finite() && *x > 0.0) {
        return Err("hinge: the web and the land must be numbers above 0".into());
    }
    let ratio = rules.limit("MOLD-HINGE", "land_ratio")?;
    let r_min = rules.limit("MOLD-HINGE", "radius_min")?;
    let (w_min, w_max) = (
        rules.limit("MOLD-HINGE", "web_min")?,
        rules.limit("MOLD-HINGE", "web_max")?,
    );
    let gate_ratio = rules.limit("MOLD-HINGE", "gate_land_ratio")?;
    let radius = r.radius.unwrap_or(0.0);
    let gate = r
        .gate
        .map_or("no gate set".to_string(), |g| format!("{g:.2} mm"));
    let sum = format!(
        "This hinge: web {:.2} mm (light duty {w_min} to {w_max} mm), land {:.2} mm ({:.2} x the web, at least {ratio} x), shoulder radius {} (at least {r_min} mm), gate distance {gate} (at least {:.2} mm, {gate_ratio} x the land).",
        r.web,
        r.land,
        r.land / r.web,
        r.radius
            .map_or("none found (a sharp shoulder)".to_string(), |x| format!(
                "{x:.2} mm"
            )),
        gate_ratio * r.land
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
                detail: format!("faces {} near {}", face_list(&r.faces), p3(r.at)),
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
            format!(
                "the land is {:.2} mm, {:.2} x the web of {:.2} mm, under {ratio} x",
                r.land,
                r.land / r.web,
                r.web
            ),
            (
                format!("land {:.2} mm ({:.2} x web)", r.land, r.land / r.web),
                format!("at least {need:.2} mm ({ratio} x the web {:.2} mm)", r.web),
            ),
            fix(
                format!("Lengthen the land to {need:.2} mm or more (typically 0.76 to 1.52 mm; more for a larger swing)."),
                "A wider groove in the mold; a longer thin strip to fill.",
            ),
        ));
    }
    if radius < r_min - EPS {
        let what = match r.radius {
            Some(x) => format!("the shoulder radius is {x:.2} mm, under {r_min} mm"),
            None => format!("the shoulders have no round found, under {r_min} mm"),
        };
        out.push(say(
            None,
            what,
            (
                format!("shoulder radius {radius:.2} mm"),
                format!("at least {r_min} mm"),
            ),
            fix(
                format!("Round every corner of the hinge with a radius of {r_min} mm or more."),
                "A larger round takes a little more of the land.",
            ),
        ));
    }
    if r.web < w_min - EPS || r.web > w_max + EPS {
        out.push(say(
            Some(Severity::Note),
            format!(
                "the web is {:.2} mm, outside the light-duty range {w_min} to {w_max} mm",
                r.web
            ),
            (
                format!("web {:.2} mm", r.web),
                format!("{w_min} to {w_max} mm (light duty; our own choice to read it as a note)"),
            ),
            None,
        ));
    }
    if let Some(g) = r.gate.filter(|g| *g < gate_ratio * r.land - EPS) {
        out.push(say(
            None,
            format!(
                "a gate stands {g:.2} mm from the hinge, within one land length ({:.2} mm)",
                gate_ratio * r.land
            ),
            (
                format!("gate distance {g:.2} mm"),
                format!(
                    "at least {:.2} mm ({gate_ratio} x the land; our own choice)",
                    gate_ratio * r.land
                ),
            ),
            fix(
                "Gate the big cavity and let the melt cross the hinge at right angles to the hinge line; keep gates away from the hinge on both sides.".into(),
                "The gate may move to a worse place for the rest of the part.",
            ),
        ));
    }
    if let Some(w) = &r.weld {
        out.push(say(
            None,
            format!("a weld line crosses the hinge: {w}"),
            (
                "a weld line at the hinge".to_string(),
                "no weld line in the hinge".to_string(),
            ),
            fix(
                "Move the gate so that the melt fills the big cavity first and crosses the hinge once, square to its line.".into(),
                "The weld line moves to another part of the shape.",
            ),
        ));
    }
    if r.material != "pp" {
        out.push(say(
            Some(Severity::Note),
            format!(
                "the material is {}; the source shows living hinges in PP only",
                r.material
            ),
            (
                format!("material {}", r.material),
                "PP (the source's examples; our own note)".to_string(),
            ),
            None,
        ));
    }
    Ok(out)
}
