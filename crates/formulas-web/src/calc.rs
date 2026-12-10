//! The calculators of the page: each one runs functions of the `formulas` crate on the values
//! that the user typed, and names its formula record in `data/formulas/formulas.jsonl` (relation,
//! valid range, source and page). Original design; the formulas and sources are the crate's.
//!
//! The page does not suggest a cutting speed, a chip load or any other cutting value: every input
//! comes from the user, and the results are geometry and unit arithmetic only.

use std::f64::consts::PI;

use formulas as f;
use serde_json::{Map, Value, json};

use crate::units::System;

/// The formula records and the reference list, built into the module so that the page shows the
/// same relation, range and source as the data file.
const FORMULAS: &str = include_str!("../../../data/formulas/formulas.jsonl");
const REFS: &str = include_str!("../../../data/refs/refs.jsonl");

/// One input or result of a calculator: its symbol, its meaning and its unit.
pub struct Quantity {
    pub sym: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
}

const fn q(sym: &'static str, label: &'static str, unit: &'static str) -> Quantity {
    Quantity { sym, label, unit }
}

/// One calculator: a formula of the data file, forward or inverse.
pub struct Calculator {
    pub id: &'static str,
    /// The `id` of the record in `data/formulas/formulas.jsonl`.
    pub formula: &'static str,
    /// True when the calculator uses the record's `inverse` relation.
    pub inverse: bool,
    pub title: &'static str,
    pub inputs: &'static [Quantity],
    pub outputs: &'static [Quantity],
}

const R_BALL: Quantity = q("R", "ball (corner) radius of the cutter", "mm");
const STEP: Quantity = q("s", "stepover between passes", "mm");
const CUSP: Quantity = q("h", "cusp (scallop) height", "mm");
const AE: Quantity = q("ae", "radial width of cut", "mm");
const D_CUT: Quantity = q("D", "cutter diameter", "mm");
const PHI_DEG: Quantity = q("phi_deg", "engagement angle", "deg");
const PHI_RAD: Quantity = q("phi", "engagement angle", "rad");
const FZ: Quantity = q("fz", "feed per tooth (chip load)", "mm");
const HM: Quantity = q("hm", "mean chip thickness", "mm");
const R_ARC: Quantity = q("r", "arc radius", "mm");
const THETA_DEG: Quantity = q("theta_deg", "angle the chord spans at the centre", "deg");
const CHORD_E: Quantity = q("e", "chord error (sagitta)", "mm");
const CHORD_L: Quantity = q("L", "longest chord with that error", "mm");
const VC: Quantity = q("Vc", "cutting (surface) speed", "m/min");
const D_ANY: Quantity = q("D", "cutter or work diameter", "mm");
const Z: Quantity = q("z", "number of teeth", "1");
const N: Quantity = q("n", "spindle speed", "rev/min");
const VF: Quantity = q("vf", "table feed rate", "mm/min");

/// Every calculator, in the order of the page.
pub const CALCULATORS: &[Calculator] = &[
    Calculator {
        id: "scallop-height",
        formula: "scallop-ball-flat",
        inverse: false,
        title: "Cusp height from stepover (ball end, flat floor)",
        inputs: &[R_BALL, STEP],
        outputs: &[CUSP],
    },
    Calculator {
        id: "scallop-stepover",
        formula: "scallop-ball-flat",
        inverse: true,
        title: "Stepover for a cusp height (ball end, flat floor)",
        inputs: &[R_BALL, CUSP],
        outputs: &[STEP],
    },
    Calculator {
        id: "engagement-angle",
        formula: "engagement-angle",
        inverse: false,
        title: "Engagement angle from radial width of cut",
        inputs: &[AE, D_CUT],
        outputs: &[PHI_DEG, PHI_RAD],
    },
    Calculator {
        id: "width-for-angle",
        formula: "engagement-angle",
        inverse: true,
        title: "Radial width of cut for an engagement angle",
        inputs: &[PHI_DEG, D_CUT],
        outputs: &[AE],
    },
    Calculator {
        id: "mean-chip-thickness",
        formula: "mean-chip-thickness",
        inverse: false,
        title: "Chip thinning: mean chip thickness of a peripheral cut",
        inputs: &[FZ, AE, D_CUT],
        outputs: &[PHI_DEG, HM],
    },
    Calculator {
        id: "chord-sagitta",
        formula: "chord-sagitta",
        inverse: false,
        title: "Chord error of an arc cut into straight moves",
        inputs: &[R_ARC, THETA_DEG],
        outputs: &[CHORD_E],
    },
    Calculator {
        id: "chord-length",
        formula: "chord-sagitta",
        inverse: true,
        title: "Longest chord for a chord error",
        inputs: &[R_ARC, CHORD_E],
        outputs: &[CHORD_L],
    },
    Calculator {
        id: "spindle-speed-feed",
        formula: "spindle-speed-feed",
        inverse: false,
        title: "Spindle speed (rpm) and table feed from surface speed and chip load",
        inputs: &[VC, D_ANY, FZ, Z],
        outputs: &[N, VF],
    },
];

fn records(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
}

fn record(text: &str, id: &str) -> Option<Value> {
    records(text).find(|r| r.get("id").and_then(Value::as_str) == Some(id))
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_string)
}

/// The source of a formula record, as one line: the record's own citation, or the entry of
/// `data/refs/refs.jsonl` that its `ref` names.
pub fn source_line(rec: &Value) -> Option<String> {
    let src = rec.get("source")?;
    if let Some(c) = text(src, "citation") {
        return Some(c);
    }
    let r = record(REFS, src.get("ref")?.as_str()?)?;
    let authors = r
        .get("authors")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default();
    let mut line = format!(
        "{authors} ({}). {}",
        r.get("year").map(Value::to_string).unwrap_or_default(),
        text(&r, "title").unwrap_or_default()
    );
    if let Some(doi) = text(&r, "doi") {
        line.push_str(&format!(", doi {doi}"));
    }
    Some(line)
}

fn quantities(list: &[Quantity]) -> Value {
    list.iter()
        .map(|x| {
            json!({"sym": x.sym, "label": x.label, "unit": x.unit,
                   "unit_inch": System::Inch.label(x.unit)})
        })
        .collect()
}

/// The calculators as JSON: id, title, relation, valid range, source, page, inputs and outputs.
/// A calculator whose record is missing from the data file has `null` for those fields.
pub fn calculators_json() -> String {
    let list: Vec<Value> = CALCULATORS
        .iter()
        .map(|c| {
            let rec = record(FORMULAS, c.formula);
            let rel_key = if c.inverse { "inverse" } else { "relation" };
            json!({
                "id": c.id,
                "formula": c.formula,
                "title": c.title,
                "relation": rec.as_ref().and_then(|r| text(r, rel_key)),
                "valid": rec.as_ref().and_then(|r| text(r, "valid")),
                "source": rec.as_ref().and_then(source_line),
                "page": rec.as_ref().and_then(|r| r.get("source")).and_then(|s| text(s, "pdf_page")),
                "inputs": quantities(c.inputs),
                "outputs": quantities(c.outputs),
            })
        })
        .collect();
    Value::Array(list).to_string()
}

fn number(values: &Map<String, Value>, x: &Quantity) -> Result<f64, String> {
    match values.get(x.sym) {
        Some(Value::Number(n)) => n
            .as_f64()
            .ok_or_else(|| format!("{} is not a number", x.label)),
        Some(_) => Err(format!("{} is not a number", x.label)),
        None => Err(format!("{} is missing", x.label)),
    }
}

/// Degrees to radians with exact ends: 180 degrees is exactly `PI`, so the range checks of the
/// formulas (which use `PI`) accept it.
fn radians(deg: f64) -> f64 {
    deg / 180.0 * PI
}

fn teeth(z: f64) -> Result<u32, String> {
    if z.is_finite() && z.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(&z) {
        // In range and whole, so the cast is exact.
        Ok(z as u32)
    } else {
        Err(format!(
            "number of teeth must be a whole number >= 1, got {z}"
        ))
    }
}

fn run(id: &str, v: &Map<String, Value>) -> Result<Vec<f64>, String> {
    let e = |err: f::FormulaError| err.0;
    let n = |x: &Quantity| number(v, x);
    Ok(match id {
        "scallop-height" => vec![f::scallop_height(n(&R_BALL)?, n(&STEP)?).map_err(e)?],
        "scallop-stepover" => vec![f::scallop_stepover(n(&R_BALL)?, n(&CUSP)?).map_err(e)?],
        "engagement-angle" => {
            let phi = f::engagement_angle(n(&AE)?, n(&D_CUT)?).map_err(e)?;
            vec![phi.to_degrees(), phi]
        }
        "width-for-angle" => {
            vec![f::width_for_angle(radians(n(&PHI_DEG)?), n(&D_CUT)?).map_err(e)?]
        }
        "mean-chip-thickness" => {
            let fz = n(&FZ)?;
            let phi = f::engagement_angle(n(&AE)?, n(&D_CUT)?).map_err(e)?;
            vec![
                phi.to_degrees(),
                f::mean_chip_thickness(fz, phi).map_err(e)?,
            ]
        }
        "chord-sagitta" => vec![f::chord_sagitta(n(&R_ARC)?, radians(n(&THETA_DEG)?)).map_err(e)?],
        "chord-length" => vec![f::chord_length(n(&R_ARC)?, n(&CHORD_E)?).map_err(e)?],
        "spindle-speed-feed" => {
            let speed = f::spindle_speed(n(&VC)?, n(&D_ANY)?).map_err(e)?;
            if !speed.is_finite() {
                return Err("spindle speed is too large to compute".into());
            }
            let z = teeth(n(&Z)?)?;
            vec![speed, f::table_feed(n(&FZ)?, z, speed).map_err(e)?]
        }
        _ => return Err(format!("no calculator {id:?}")),
    })
}

/// Runs calculator `id` on `values` (a JSON object of input values by symbol). Returns
/// `{"ok":true,"id":..,"results":[{sym,label,unit,value}]}` or `{"ok":false,"error":..}`.
pub fn compute_json(id: &str, values: &str) -> String {
    let fail = |msg: String| json!({"ok": false, "error": msg}).to_string();
    let Some(calc) = CALCULATORS.iter().find(|c| c.id == id) else {
        return fail(format!("no calculator {id:?}"));
    };
    let map = match serde_json::from_str::<Value>(values) {
        Ok(Value::Object(m)) => m,
        Ok(_) => return fail("the values are not a JSON object".into()),
        Err(err) => return fail(format!("the values are not JSON: {err}")),
    };
    let system = match System::from_values(&map) {
        Ok(s) => s,
        Err(msg) => return fail(msg),
    };
    // Inch values become the data file's units; the results are turned back below.
    let mut map = map;
    for x in calc.inputs {
        if let Some(v) = map.get(x.sym).and_then(Value::as_f64) {
            map.insert(x.sym.into(), json!(v * system.to_metric(x.unit)));
        }
    }
    let out = match run(id, &map) {
        Ok(out) => out,
        Err(msg) => return fail(msg),
    };
    if let Some(bad) = out.iter().position(|x| !x.is_finite()) {
        let label = calc.outputs.get(bad).map_or("a result", |o| o.label);
        return fail(format!("{label} is too large to compute"));
    }
    let results: Vec<Value> = calc
        .outputs
        .iter()
        .zip(out)
        .map(|(x, value)| {
            let value = value / system.to_metric(x.unit);
            json!({"sym": x.sym, "label": x.label, "unit": system.label(x.unit), "value": value})
        })
        .collect();
    json!({"ok": true, "id": id, "results": results}).to_string()
}
