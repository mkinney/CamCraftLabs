//! The JSON answer of the page: the analysis (score, findings, marks) and the mesh of each face
//! for the 3D view. Provenance: our own format; the analysis is the machinability crate.

use crate::step;
use machinability::Settings;
use machinability::settings::{length, parse_directions};
use serde::Deserialize;
use serde_json::{Value, json};

/// Options that the page can set; every field is optional (the CLI defaults apply).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// `top` (default), `6`, `4axis[-b][-reclamp]`, `3+2` or a list such as `+z,-x` (the CLI's
    /// `--directions`).
    pub directions: Option<String>,
    /// The CLI's `--tool-min-radius`, in mm.
    pub tool_min_radius: Option<f64>,
    /// The CLI's `--stock X,Y,Z`, in mm.
    pub stock: Option<[f64; 3]>,
    /// The CLI's `--travel X,Y,Z`, in mm.
    pub travel: Option<[f64; 3]>,
    /// The CLI's `--material`, an id of materials.json.
    pub material: Option<String>,
    /// The CLI's `--coolant`: `flood` (default), `mist`, `air` or `none` (CamCraftLabs#290).
    pub coolant: Option<String>,
    /// The CLI's `--thread`, one `SPEC:DEPTH[:HOLE_DEPTH]` each.
    pub threads: Option<Vec<String>>,
    /// The CLI's `--workholding-height`, in mm (Z room of MACH-NEAR-TRAVEL).
    pub workholding_height: Option<f64>,
    /// The CLI's `--tool-length`, in mm (Z room of MACH-NEAR-TRAVEL).
    pub tool_length: Option<f64>,
    /// The CLI's `--finish`: `standard`, an Ra in micrometres (`1.6`) or `63uin` (MACH-FINISH).
    pub finish: Option<String>,
    /// The CLI's `--hardened`: a steel part hardened after machining (MACH-HARDEN).
    pub hardened: Option<bool>,
    /// Whether something square goes into the pockets (CamCraftLabs#1285): true as the CLI's
    /// `--square-fit`, false for nothing square, left out for not told.
    pub square_fit: Option<bool>,
    /// The CLI's `--own`: the machines that are there (CamCraftLabs#1296).
    pub own: Option<Vec<String>>,
    /// The CLI's `--prototype`: a first try with little load.
    pub prototype: Option<bool>,
    /// The language of the texts (`de`, `nl`); English when it is not there or has no catalog
    /// (CamCraftLabs#1106).
    pub language: Option<String>,
}

/// The `language` of an options JSON. Options that cannot be read have none: [`settings`] says
/// what is wrong with them.
#[derive(Default, Deserialize)]
struct Language {
    language: Option<String>,
}

/// Runs `f` with the texts in the language that `options` asks for.
pub(crate) fn in_language<T>(options: &str, f: impl FnOnce() -> T) -> T {
    let asked: Language = serde_json::from_str(options).unwrap_or_default();
    machinability::text::with_language(&asked.language.unwrap_or_default(), f)
}

fn size(what: &str, v: Option<[f64; 3]>) -> Result<Option<[f64; 3]>, String> {
    v.map(|v| machinability::settings::size(what, v))
        .transpose()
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
    if let Some(x) = o.workholding_height {
        s.workholding_height = Some(length("vise or fixture height", x)?);
    }
    if let Some(x) = o.tool_length {
        s.tool_length = Some(length("tool length", x)?);
    }
    if let Some(m) = o.material.filter(|m| !m.trim().is_empty()) {
        s.material = machinability::material::lookup(&m)?.0;
    }
    if let Some(c) = o.coolant.filter(|c| !c.trim().is_empty()) {
        s.coolant = machinability::coolant::parse(&c)?;
    }
    if let Some(f) = o.finish {
        s.finish_ra = machinability::finish::parse(&f)?;
    }
    s.hardened = o.hardened.unwrap_or(false);
    s.square_fit = o.square_fit;
    s.own = machinability::other_ways::parse_own(&o.own.unwrap_or_default().join(","))?;
    s.prototype = o.prototype.unwrap_or(false);
    for t in o.threads.unwrap_or_default() {
        if !t.trim().is_empty() {
            s.threads.push(machinability::settings::parse_thread(&t)?);
        }
    }
    Ok(s)
}

/// The machines of the page's picker (CamCraftLabs#276): `{ok, machines}` from machines.json.
pub fn machines_json() -> String {
    match machinability::machines::all() {
        Ok(list) => json!({ "ok": true, "machines": list }).to_string(),
        Err(e) => error(&e),
    }
}

pub fn error(e: &str) -> String {
    json!({ "ok": false, "error": e }).to_string()
}

/// Rounds to 1 micrometre, which keeps the JSON short and is far below the mesh deflection.
fn r3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// Reads and analyzes a STEP file. `name` is only shown back. Never panics on bad input.
pub fn analyze_json(name: &str, step_text: &str, options: &str) -> String {
    let run = || -> Result<Value, String> {
        let s = settings(options)?;
        let brep = step::read_to_rate(step_text).map_err(|e| e.to_string())?;
        let a = machinability::analyze(name, &brep, &s)?;
        let fixes = machinability::holefix::offers(&brep, &a, &s);
        let mut out = answer(&brep, step_text, a);
        // What the hole and radius fixes would do on each finding (CamCraftLabs#312): the page
        // shows them as text, since it changes only sharp corners of a STEP file itself.
        out["fixes"] = json!(fixes);
        findings::bidi::answer(&mut out, machinability::text::language());
        Ok(out)
    };
    match in_language(options, run) {
        Ok(v) => v.to_string(),
        Err(e) => error(&e),
    }
}

/// How to rotate a part that cannot be made from the top (CamCraftLabs#1642): `{ok, rotate, check, part}`, with
/// `rotate` null when there is no hint, `check` the words of the button that goes there, and `part` the score
/// and the verdict of the part with what the hint found (CamCraftLabs#1644). It takes several checks, so the
/// page asks for it after the first result. Never panics on bad input.
pub fn rotate_json(name: &str, step_text: &str, options: &str) -> String {
    let run = || -> Result<Value, String> {
        let s = settings(options)?;
        let brep = step::read_to_rate(step_text).map_err(|e| e.to_string())?;
        let mut a = machinability::analyze(name, &brep, &s)?;
        let start = crate::clock::now_ms();
        let limit = machinability::rotate::LIMIT.as_secs_f64() * 1000.0;
        let go_on = |_: f64| crate::clock::now_ms() - start < limit;
        let rotate = machinability::rotate::hint(name, &brep, &a, &s, &go_on);
        let check = machinability::rotate::check();
        let there = rotate.as_ref().and_then(|r| r.outlook.as_ref());
        machinability::outlook::settle(&mut a, there)?;
        let part = json!({ "score": a.score, "verdict": a.verdict });
        let mut out = json!({ "ok": true, "rotate": rotate, "check": check, "part": part });
        findings::bidi::answer(&mut out, machinability::text::language());
        Ok(out)
    };
    match in_language(options, run) {
        Ok(v) => v.to_string(),
        Err(e) => error(&e),
    }
}

/// The answer for an analyzed part: the analysis, the mesh of each face and what the reader saw.
pub(crate) fn answer(
    brep: &machinability::brep::Brep,
    step_text: &str,
    a: machinability::Analysis,
) -> Value {
    // The finding cards (CamCraftLabs#269): title, sources with their links, and the two pictures.
    let cards = machinability::card::cards(brep, &a);
    // Another way to make the part (CamCraftLabs#1296), in the words of the static page.
    let ways: Vec<Value> = a
        .other_ways
        .iter()
        .map(|w| json!({ "what": w.what, "rest": w.rest() }))
        .collect();
    json!({
        "ok": true,
        "rotated": machinability::rotate::words(&a),
        "other_ways": { "heading": machinability::text::t("way.heading"), "ways": ways },
        "analysis": a,
        "cards": cards,
        "faces": faces(brep),
        "reader": reader(brep, step::unit_scale(step_text).unwrap_or(1.0)),
    })
}

/// The mesh of each face for the 3D view: `{id, kind, p, t}`, points and triangles as flat lists.
pub fn faces(brep: &machinability::brep::Brep) -> Vec<Value> {
    brep.faces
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
        .collect()
}

/// What the reader saw: the counts of faces, edges and triangles, the kinds of face and the unit.
pub fn reader(brep: &machinability::brep::Brep, mm_per_unit: f64) -> Value {
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for f in &brep.faces {
        *kinds.entry(f.kind.as_str()).or_default() += 1;
    }
    json!({ "faces": brep.faces.len(), "edges": brep.edges.len(),
            "triangles": step::triangle_count(brep), "kinds": kinds, "mm_per_unit": mm_per_unit })
}
