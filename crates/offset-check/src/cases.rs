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
    /// How the boundary is found: `slot` or `circle` (from the operation's
    /// parameters), `obj_floor` (the upward faces of a model at `floor_z`), or
    /// `none` (the operation makes no offset path; `triage` says why).
    pub boundary: String,
    /// For `obj_floor`: path of the OBJ model under the catalog directory.
    pub obj: Option<String>,
    /// For `obj_floor`: the Z of the pocket floor in the model (mm).
    pub floor_z: Option<f64>,
    /// For `obj_floor`: one side of the model (`+x`, `-x`, `+y`, `-y`) where
    /// the pocket is open; the boundary there is moved out by `open_extend`
    /// mm, so that no wall is assumed where the tool leaves the stock.
    pub open_side: Option<String>,
    pub open_extend: Option<f64>,
    /// For `circle`: the index in the operation's `holes`; without it the
    /// operation's own `center` and `radius` are used.
    pub hole: Option<usize>,
    /// For `sketch`: the name of the sketch entity in the project. Each
    /// closed chain of lines in it is one boundary.
    pub sketch: Option<String>,
    /// Which side of the boundary the tool centre path is on: `inside`
    /// (default; pockets, bores), `outside` (contours) or `edge` (on the
    /// boundary; chamfers, engraving).
    #[serde(default = "inside")]
    pub side: String,
    /// What is compared: `loops` (default; the closed loops of each Z level
    /// against the reference loops), `on` (every cutting move lies on a
    /// reference loop; lead-in and lead-out are cut off), `rings` (the same
    /// against the rings at each `stepover`), `inside` (no move leaves the
    /// reference region).
    #[serde(default = "loops")]
    pub mode: String,
    /// For `inside`: the largest distance (mm) from the reference boundary to
    /// the nearest cutting move; without it the reach is only reported.
    pub reach: Option<f64>,
    /// For `on` and `rings`: the most moves cut off at each end (default 2).
    pub max_lead_moves: Option<usize>,
    /// For `on`: the share (0 to 1) of the reference length that the cutting
    /// moves of the best Z level must cover. Tabs leave gaps at the lower
    /// levels; a path that covers one corner only does not agree.
    pub min_coverage: Option<f64>,
    /// For `rings`: the operation parameter that, times the tool diameter,
    /// is the ring spacing; without it the parameter `stepover` is used.
    pub step_param: Option<String>,
    /// The loop direction is not judged (edge work: the cone has no side).
    #[serde(default)]
    pub direction_free: bool,
    pub triage: Option<String>,
}

fn inside() -> String {
    "inside".into()
}

fn loops() -> String {
    "loops".into()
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
        for c in &f.catalog {
            c.check()?;
        }
        Ok(f)
    }
}

impl CatalogCase {
    fn check(&self) -> Result<(), String> {
        let bad =
            |what: &str, v: &str| Err(format!("case file: {}: unknown {what} {v:?}", self.name));
        if self.boundary == "sketch" && self.sketch.is_none() {
            return Err(format!(
                "case file: {}: boundary sketch needs the sketch name",
                self.name
            ));
        }
        if !["slot", "circle", "sketch", "obj_floor", "none"].contains(&self.boundary.as_str()) {
            return bad("boundary", &self.boundary);
        }
        if !["inside", "outside", "edge"].contains(&self.side.as_str()) {
            return bad("side", &self.side);
        }
        if !["loops", "on", "rings", "inside"].contains(&self.mode.as_str()) {
            return bad("mode", &self.mode);
        }
        if self.boundary == "none" && self.triage.is_none() {
            return Err(format!(
                "case file: {}: boundary none needs a triage text that says why",
                self.name
            ));
        }
        if self.boundary == "obj_floor" && (self.obj.is_none() || self.floor_z.is_none()) {
            return Err(format!(
                "case file: {}: obj_floor needs obj and floor_z",
                self.name
            ));
        }
        if let Some(s) = &self.open_side {
            if !["+x", "-x", "+y", "-y"].contains(&s.as_str()) {
                return bad("open_side", s);
            }
            if !self.open_extend.is_some_and(|e| e.is_finite() && e > 0.0) {
                return Err(format!(
                    "case file: {}: open_side needs a positive open_extend",
                    self.name
                ));
            }
        }
        Ok(())
    }
}

/// A full circle of the given centre and radius as a region.
pub fn circle_region(c: [f64; 2], r: f64, sag: f64) -> Result<Region, String> {
    if !(r.is_finite() && r > 0.0 && c.iter().all(|v| v.is_finite())) {
        return Err("circle: needs a centre and a positive radius".into());
    }
    let start = [c[0] + r, c[1]];
    Ok(Region {
        outer: arc_points(start, start, c, true, sag)?,
        holes: vec![],
    })
}

/// The circle of a hole (`holes[i]`: `xy`, `radius`) or of an operation
/// (`center`, `radius`).
pub fn operation_circle(
    params: &serde_json::Value,
    hole: Option<usize>,
    sag: f64,
) -> Result<Region, String> {
    let src = match hole {
        Some(i) => &params["holes"][i],
        None => params,
    };
    let key = if hole.is_some() { "xy" } else { "center" };
    match (
        src[key][0].as_f64(),
        src[key][1].as_f64(),
        src["radius"].as_f64(),
    ) {
        (Some(x), Some(y), Some(r)) => circle_region([x, y], r, sag),
        _ => Err(format!("circle: no {key} and radius in the operation")),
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
