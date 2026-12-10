//! The JSON answer of the page: the analysis (score, findings, marks) and the mesh of each face
//! for the 3D view. Provenance: our own format; the analysis is the machinability crate.

use crate::step;
use machinability::Settings;
use machinability::settings::parse_directions;
use serde::Deserialize;
use serde_json::{Value, json};

/// Options that the page can set; every field is optional (the CLI defaults apply).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// `6`, `3axis`, `3+2` or a list such as `+z,-x` (the CLI's `--directions`).
    pub directions: Option<String>,
    /// The CLI's `--tool-min-radius`, in mm.
    pub tool_min_radius: Option<f64>,
    /// The CLI's `--stock X,Y,Z`, in mm.
    pub stock: Option<[f64; 3]>,
    /// The CLI's `--travel X,Y,Z`, in mm.
    pub travel: Option<[f64; 3]>,
    /// The CLI's `--material`, an id of materials.json.
    pub material: Option<String>,
    /// The CLI's `--thread`, one `SPEC:DEPTH[:HOLE_DEPTH]` each.
    pub threads: Option<Vec<String>>,
}

fn size(what: &str, v: Option<[f64; 3]>) -> Result<Option<[f64; 3]>, String> {
    match v {
        Some(v)
            if !v
                .iter()
                .all(|x| x.is_finite() && *x > 0.0 && *x <= 100_000.0) =>
        {
            Err(format!(
                "{what}: give X, Y and Z above 0 and at most 100000 mm"
            ))
        }
        v => Ok(v),
    }
}

pub fn settings(options: &str) -> Result<Settings, String> {
    let mut s = Settings::default();
    if options.trim().is_empty() {
        return Ok(s);
    }
    let o: Options = serde_json::from_str(options).map_err(|e| format!("options: {e}"))?;
    if let Some(d) = o.directions {
        s.directions = parse_directions(&d)?;
    }
    if let Some(r) = o.tool_min_radius {
        if !(r.is_finite() && r > 0.0 && r <= 100.0) {
            return Err("tool radius: give a number above 0 and at most 100 mm".into());
        }
        s.tool_min_radius = r;
    }
    s.stock = size("stock", o.stock)?;
    s.travel = size("machine travel", o.travel)?;
    if let Some(m) = o.material.filter(|m| !m.trim().is_empty()) {
        machinability::material::lookup(&m)?;
        s.material = m;
    }
    for t in o.threads.unwrap_or_default() {
        if !t.trim().is_empty() {
            s.threads.push(machinability::settings::parse_thread(&t)?);
        }
    }
    Ok(s)
}

fn error(e: &str) -> String {
    json!({ "ok": false, "error": e }).to_string()
}

/// Rounds to 1 micrometre, which keeps the JSON short and is far below the mesh deflection.
fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Reads and analyzes a STEP file. `name` is only shown back. Never panics on bad input.
pub fn analyze_json(name: &str, step_text: &str, options: &str) -> String {
    let s = match settings(options) {
        Ok(s) => s,
        Err(e) => return error(&e),
    };
    let brep = match step::read(step_text) {
        Ok(b) => b,
        Err(e) => return error(&e),
    };
    let tris = step::triangle_count(&brep);
    if tris > step::MAX_TRIANGLES {
        return error(&format!(
            "the part has {tris} mesh triangles; the browser analysis takes at most {}. Use the command-line tool",
            step::MAX_TRIANGLES
        ));
    }
    let a = match machinability::analyze(name, &brep, &s) {
        Ok(a) => a,
        Err(e) => return error(&e),
    };
    let faces: Vec<Value> = brep
        .faces
        .iter()
        .map(|f| {
            let p: Vec<f64> = f
                .vertices
                .iter()
                .flat_map(|v| v.iter().map(|x| r3(*x)))
                .collect();
            let t: Vec<usize> = f.triangles.iter().flatten().copied().collect();
            json!({ "id": f.id, "kind": f.kind, "p": p, "t": t })
        })
        .collect();
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for f in &brep.faces {
        *kinds.entry(f.kind.as_str()).or_default() += 1;
    }
    // The finding cards (CamCraftLabs#269): title, sources with their links, and the two pictures.
    let cards = machinability::card::cards(&brep, &a);
    json!({
        "ok": true,
        "analysis": a,
        "cards": cards,
        "faces": faces,
        "reader": { "faces": brep.faces.len(), "edges": brep.edges.len(), "triangles": tris, "kinds": kinds,
                    "mm_per_unit": step::unit_scale(step_text).unwrap_or(1.0) },
    })
    .to_string()
}
