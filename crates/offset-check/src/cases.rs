//! The case file (TOML): tolerances, generated hard cases, catalog cases that
//! read a CamCraft project, and seeded offset faults. Source: our own design
//! (CamCraftLabs#24).

use serde::Deserialize;

use crate::geom::{LoopSpec, arc_points};
use crate::offset::Region;

#[derive(Debug, Deserialize)]
pub struct Tolerance {
    /// Largest Hausdorff distance (mm) at which two loops agree.
    pub hausdorff: f64,
    /// Largest chord sag (mm) of a sampled arc or a rounded join.
    pub sag: f64,
    /// Spacing (mm) of the samples along each segment when measuring.
    pub density: f64,
}

/// A generated hard case: the two references offset one region and must
/// agree (or the case carries a `triage` text that says why they need not).
#[derive(Debug, Deserialize)]
pub struct HardCase {
    pub name: String,
    pub note: String,
    /// Offset distance (mm): negative shrinks (a pocket's tool centre path,
    /// tool radius plus stock to leave), positive grows (an outside contour).
    pub delta: f64,
    pub outer: LoopSpec,
    #[serde(default)]
    pub holes: Vec<LoopSpec>,
    pub triage: Option<String>,
}

/// A catalog case: one operation of a CamCraft project, its boundary rebuilt
/// from the operation's parameters.
#[derive(Debug, Deserialize)]
pub struct CatalogCase {
    pub name: String,
    /// Path of the `.camproj` under the catalog directory.
    pub camproj: String,
    pub op: String,
    /// How the boundary is found: `slot` (from the operation's parameters) or
    /// `obj_floor` (the upward faces of a model at `floor_z`).
    pub boundary: String,
    /// For `obj_floor`: path of the OBJ model under the catalog directory.
    pub obj: Option<String>,
    /// For `obj_floor`: the Z of the pocket floor in the model (mm).
    pub floor_z: Option<f64>,
    pub triage: Option<String>,
}

/// A seeded offset fault: applied to the Clipper2 offset of a hard case, it
/// must make the comparison fail. Kinds: `wrong_distance` (the offset is
/// `amount` mm off), `drop_loop` (the last loop is missing), `reverse_loop`
/// (the first loop runs the wrong way).
#[derive(Debug, Deserialize)]
pub struct Fault {
    pub name: String,
    pub case: String,
    pub kind: String,
    #[serde(default)]
    pub amount: f64,
}

#[derive(Debug, Deserialize)]
pub struct CaseFile {
    pub tolerance: Tolerance,
    #[serde(default, rename = "case")]
    pub cases: Vec<HardCase>,
    #[serde(default)]
    pub catalog: Vec<CatalogCase>,
    #[serde(default)]
    pub fault: Vec<Fault>,
}

impl CaseFile {
    pub fn parse(text: &str) -> Result<CaseFile, String> {
        let f: CaseFile = toml::from_str(text).map_err(|e| format!("case file: {e}"))?;
        let t = &f.tolerance;
        if !(t.hausdorff > 0.0 && t.sag > 0.0 && t.density > 0.0) {
            return Err("case file: tolerances must be positive".into());
        }
        for x in &f.fault {
            if !["wrong_distance", "drop_loop", "reverse_loop"].contains(&x.kind.as_str()) {
                return Err(format!(
                    "case file: fault {}: unknown kind {}",
                    x.name, x.kind
                ));
            }
            if !f.cases.iter().any(|c| c.name == x.case) {
                return Err(format!("case file: fault {}: no case {}", x.name, x.case));
            }
        }
        Ok(f)
    }
}

impl HardCase {
    pub fn region(&self, sag: f64) -> Result<Region, String> {
        Ok(Region {
            outer: self.outer.sample(sag)?,
            holes: self
                .holes
                .iter()
                .map(|h| h.sample(sag))
                .collect::<Result<_, _>>()?,
        })
    }
}

/// The region of a CamCraft slot (`a`, `b`, `width`): a stadium.
pub fn slot_region(params: &serde_json::Value, sag: f64) -> Result<Region, String> {
    let p = |k: &str| -> Result<[f64; 2], String> {
        let v = &params[k];
        match (v[0].as_f64(), v[1].as_f64()) {
            (Some(x), Some(y)) => Ok([x, y]),
            _ => Err(format!("slot: no point {k:?}")),
        }
    };
    let (a, b) = (p("a")?, p("b")?);
    let r = params["width"].as_f64().ok_or("slot: no width")? / 2.0;
    let len = (b[0] - a[0]).hypot(b[1] - a[1]);
    if !(len > 0.0 && r > 0.0) {
        return Err("slot: needs a length and a width".into());
    }
    let n = [-(b[1] - a[1]) / len * r, (b[0] - a[0]) / len * r];
    let (a_lo, a_hi) = ([a[0] - n[0], a[1] - n[1]], [a[0] + n[0], a[1] + n[1]]);
    let (b_lo, b_hi) = ([b[0] - n[0], b[1] - n[1]], [b[0] + n[0], b[1] + n[1]]);
    let mut outer = vec![a_lo];
    outer.extend(arc_points(b_lo, b_hi, b, true, sag)?);
    outer.extend(arc_points(a_hi, a_lo, a, true, sag)?);
    Ok(Region {
        outer,
        holes: vec![],
    })
}
