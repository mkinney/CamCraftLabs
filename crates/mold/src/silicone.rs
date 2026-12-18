//! Silicone molds (CamCraftLabs#236): `mold make --process resin-silicone` (a casting resin) or
//! `--process pewter-silicone` (a low-melting metal). The part is scaled by the shrinkage of the
//! material plus the silicone's, and set in a block of silicone with the RESIN-BOX wall (1/2 in,
//! Smooth-On Mold Star and Mold Max bulletins PDF p. 2) on every side, above and below. The block
//! gets a pour spout that runs down to a gate at the parting plane, so the fill starts at the low
//! point of the cavity, a vent from each high point of the cavity to the top (`silicone_vents`), and is split at
//! the parting plane; half-sphere keys stand on the lower half's parting face and sit in seats in
//! the upper half. A metal goes into silicone only below the silicone's rating
//! (`data::silicone_for_metal`): Zamak is refused until a silicone rated above its melting range
//! is cited. Provenance: our own code; the numbers and their sources are in data/mold/ and
//! docs/decisions/236-mold-silicone-epoxy.md; the sizes no source gives are named below.

use crate::data::{Row, Value, pour_check, silicone_for_metal};
use crate::fit::{MM_PER_IN, Tables, known, sourced};
use crate::make::{Cut, MakeSettings, r4, r4v};
use crate::rules::Rules;
use crate::shape::Shape;
use findings::{Finding, Location, Report, Severity};
use machinability::brep::Brep;
use machinability::geom::{V, add, scale, sub};
use serde::Serialize;

/// The processes whose mold is a silicone block.
pub const PROCESSES: [&str; 2] = ["resin-silicone", "pewter-silicone"];

/// Pour spout diameter, mm. Our own choice: no source here gives one.
pub const SPOUT_MM: f64 = 6.0;
/// Gate diameter from the spout into the cavity, mm. Our own choice: half the spout.
pub const GATE_MM: f64 = 3.0;
/// Vent diameter, mm. Our own choice: no source here gives one.
pub const VENT_MM: f64 = 2.0;
/// How far a vent at a peak or dome starts below the high point, mm, so that it meets the
/// cavity in more than one point. Our own choice, as the gate's 0.5 mm into the cavity.
pub const VENT_SINK_MM: f64 = 0.5;
/// Key radius as a share of the silicone wall. Our own choice: a key in the middle of the wall
/// keeps a quarter of the wall of silicone on each side of it.
pub const KEY_WALL_SHARE: f64 = 0.25;

/// The silicone mold, in the part's frame (mm).
#[derive(Debug, Clone, Serialize)]
pub struct SiliconePlan {
    pub part: String,
    pub part_body: String,
    pub process: String,
    pub material: String,
    /// The silicone, an id of materials.json.
    pub mold_material: String,
    /// The material's shrinkage plus the silicone's, in per cent.
    pub shrink_pct: f64,
    pub factor: f64,
    pub origin: V,
    pub parting: f64,
    /// The silicone round the part (RESIN-BOX), mm.
    pub wall_mm: f64,
    pub block_min: V,
    pub block_max: V,
    /// Pour spout, gate and vents.
    pub cuts: Vec<Cut>,
    /// Spheres centred on the parting plane: joined to the lower half, cut from the upper.
    pub keys: Vec<Shape>,
    /// For a metal: the silicone's rating less the pour temperature, in C.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pour_gap_c: Option<f64>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiliconeMade {
    pub plan: SiliconePlan,
    pub report: Report,
}

/// True when the process is made by this module.
pub fn is_silicone(process: &str) -> bool {
    PROCESSES.contains(&process)
}

/// A shrinkage value in per cent: the middle of its range, from `%` or `in/in`.
fn pct(v: &Value) -> Option<f64> {
    let (lo, hi) = (v.min.or(v.max)?, v.max.or(v.min)?);
    let mid = (lo + hi) / 2.0;
    match v.unit.as_deref() {
        Some("%") => Some(mid),
        Some("in/in") => Some(mid * 100.0),
        _ => None,
    }
}

/// The silicone mold of a part, from the shipped tables.
pub fn make(file: &str, brep: &Brep, s: &MakeSettings) -> Result<SiliconeMade, String> {
    make_with(file, brep, s, &Tables::shipped()?)
}

/// The silicone mold of a part, from the given tables.
pub fn make_with(
    file: &str,
    brep: &Brep,
    s: &MakeSettings,
    t: &Tables,
) -> Result<SiliconeMade, String> {
    let pid = s.process.as_str();
    crate::make_cavities::valid(s.cavities, pid)?;
    if !is_silicone(pid) {
        return Err(format!("mold make: {pid} is not a silicone process"));
    }
    if s.check.pull != [0.0, 0.0, 1.0] {
        return Err(
            "mold make: the mold opens along +Z only; turn the part so that it does".into(),
        );
    }
    if s.add_draft {
        return Err("mold make: --add-draft is for a rigid mold; silicone flexes".into());
    }
    if !s.machine.is_empty() {
        return Err("mold make: --machine is for an injection mold, not a silicone mold".into());
    }
    let process = t
        .processes
        .rows
        .get(pid)
        .ok_or(format!("mold make: no process {pid}"))?;
    let mat_id = match s.check.material.trim() {
        "" => process
            .materials
            .first()
            .cloned()
            .ok_or(format!("mold make: {pid} takes no material"))?,
        m => m.to_ascii_lowercase(),
    };
    let mat = t
        .materials
        .rows
        .get(&mat_id)
        .ok_or(format!("mold make: no material {mat_id} in materials.json"))?;
    let (sil_id, pour_gap_c) = match mat.kind.as_str() {
        "metal" => {
            let (first, gap) = silicone_for_metal(process, &mat_id, mat, &t.materials)?;
            match &s.mold_material {
                None => (first, Some(gap)),
                Some(a) => {
                    let id = a.trim().to_ascii_lowercase();
                    let row = silicone(process, t, &id)?;
                    (id, Some(pour_check(mat, row)?))
                }
            }
        }
        "resin" => {
            let id = match &s.mold_material {
                Some(a) => a.trim().to_ascii_lowercase(),
                None => process.mold_materials.first().cloned().ok_or(format!(
                    "mold make: {pid} has no silicone in processes.json"
                ))?,
            };
            (id, None)
        }
        k => {
            return Err(format!(
                "mold make: a silicone mold takes a casting resin or a metal; {mat_id} is a {k}"
            ));
        }
    };
    if !process.materials.contains(&mat_id) {
        return Err(format!(
            "mold make: {pid} takes {}, not {mat_id}",
            process.materials.join(", ")
        ));
    }
    let sil = silicone(process, t, &sil_id)?;
    let sil_shrink = known(sil, "shrink");
    let mat_shrink = known(mat, "shrink");
    let shrink_pct = match s.shrink_pct {
        Some(x) if x.is_finite() && (0.0..10.0).contains(&x) => x,
        Some(x) => {
            return Err(format!(
                "mold make: shrinkage {x} % is not between 0 and 10"
            ));
        }
        None => {
            let m = mat_shrink.and_then(pct).ok_or(format!(
                "mold make: materials.json gives no shrinkage for {mat_id}; give --shrink PCT"
            ))?;
            m + sil_shrink.and_then(pct).unwrap_or(0.0)
        }
    };
    let k = 1.0 + shrink_pct / 100.0;
    let (lo, hi) = brep.bbox();
    let p = s.check.parting.unwrap_or(lo[2]);
    if !(p >= lo[2] - 1e-9 && p <= hi[2] + 1e-9) {
        return Err(format!(
            "mold make: the parting plane at Z {p} is outside the part (Z {:.3} to {:.3})",
            lo[2], hi[2]
        ));
    }
    let origin = r4v([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, p]);
    let sc = |q: V| add(origin, scale(sub(q, origin), k));
    let (clo, chi) = (sc(lo), sc(hi));
    let w = t.rules.limit("RESIN-BOX", "wall_in")? * MM_PER_IN;
    let bmin = r4v([clo[0] - w, clo[1] - w, clo[2].min(p) - w]);
    let bmax = r4v([chi[0] + w, chi[1] + w, chi[2] + w]);
    let zc = [0.0, 0.0, 1.0];
    let mut cuts = Vec::new();

    // Pour spout in the middle of the -X wall, down to a gate on the parting plane, the low
    // point of the cavity when the plane is at the part's lowest point (RESIN-BOX).
    let tris = crate::make_checks::tris(brep);
    let band = p + (hi[2] - p).min(GATE_MM);
    let g = crate::make_checks::edge_point(brep, &tris, p, band, -1.0)
        .map(sc)
        .ok_or("mold make: the part has no surface at the parting plane; move --parting")?;
    let x_s = clo[0] - w / 2.0;
    let (rs, rg) = (SPOUT_MM / 2.0, GATE_MM / 2.0);
    cuts.push(Cut {
        piece: "Pour spout".into(),
        rule: "RESIN-BOX".into(),
        shape: Shape::Cylinder {
            base: r4v([x_s, g[1], p - rg]),
            axis: zc,
            radius: r4(rs),
            height: r4(bmax[2] + 1.0 - (p - rg)),
        },
        start: None,
    });
    cuts.push(Cut {
        piece: "Gate".into(),
        rule: "RESIN-BOX".into(),
        shape: Shape::Cylinder {
            base: r4v([x_s, g[1], p]),
            axis: [1.0, 0.0, 0.0],
            radius: r4(rg),
            // It reaches 0.5 mm into the cavity so that it meets it (our own choice, as the
            // gate of the injection mold).
            height: r4(g[0] + 0.5 - x_s),
        },
        start: None,
    });

    // Vents at the high points (RESIN-BOX): flat tops, domes, peaks, small pads.
    let highs = crate::silicone_vents::high_points(&t.rules, brep, p)?;
    for (i, h) in highs.vents.iter().enumerate() {
        // A vent on a flat face opens onto the face; one at a peak or dome would touch the
        // cavity in one point only, so it starts below the top, inside the cavity.
        let mut at = r4v(sc(h.at));
        if !h.on_face {
            at[2] = r4(at[2] - VENT_SINK_MM);
        }
        cuts.push(Cut {
            piece: format!("Vent {}", i + 1),
            rule: "RESIN-BOX".into(),
            shape: Shape::Cylinder {
                base: at,
                axis: zc,
                radius: r4(VENT_MM / 2.0),
                height: r4(bmax[2] + 1.0 - at[2]),
            },
            start: None,
        });
    }

    // Keys at three corners of the wall, so the halves close one way only (MOLD-ALIGN).
    let rk = r4(w * KEY_WALL_SHARE);
    let (xl, xh, yl, yh) = (
        clo[0] - w / 2.0,
        chi[0] + w / 2.0,
        clo[1] - w / 2.0,
        chi[1] + w / 2.0,
    );
    let keys: Vec<Shape> = [(xl, yl), (xh, yl), (xl, yh)]
        .iter()
        .map(|&(x, y)| Shape::Sphere {
            center: r4v([x, y, p]),
            radius: rk,
        })
        .collect();
    keys_clear(&keys, &cuts, (clo, chi))?;

    let plan = SiliconePlan {
        part: std::path::Path::new(file)
            .file_name()
            .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned()),
        part_body: s.part_body.clone(),
        process: pid.into(),
        material: mat_id,
        mold_material: sil_id,
        shrink_pct,
        factor: k,
        origin,
        parting: p,
        wall_mm: w,
        block_min: bmin,
        block_max: bmax,
        cuts,
        keys,
        pour_gap_c,
        notes: Vec::new(),
    };
    let given = s.shrink_pct.is_some();
    let (report, notes) =
        crate::silicone_findings::findings(file, &plan, t, process, mat, sil, given)?;
    let mut plan = plan;
    plan.notes = notes;
    for c in &highs.covered {
        let at = sc(*c);
        plan.notes.push(format!(
            "A high point of the cavity at ({:.1}, {:.1}, {:.1}) has part above it, so no vent rises from it: air can be trapped there. Vent it by hand, or turn the part",
            at[0], at[1], at[2]
        ));
    }
    Ok(SiliconeMade { plan, report })
}

/// The silicone `id` of the process.
fn silicone<'a>(process: &Row, t: &'a Tables, id: &str) -> Result<&'a Row, String> {
    if !process.mold_materials.iter().any(|m| m == id) {
        return Err(format!(
            "mold make: --mold-material {id}: {} takes {}",
            process.name,
            process.mold_materials.join(", ")
        ));
    }
    t.materials
        .rows
        .get(id)
        .filter(|r| r.kind == "silicone")
        .ok_or(format!("mold make: materials.json has no silicone {id}"))
}

fn overlap_xy(a: (V, V), b: (V, V)) -> bool {
    (0..2).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

/// Each key must clear the cavity and every cut, seen along the pull.
fn keys_clear(keys: &[Shape], cuts: &[Cut], cavity: (V, V)) -> Result<(), String> {
    for key in keys {
        let kb = key.bounds();
        if overlap_xy(kb, cavity) || cuts.iter().any(|c| overlap_xy(kb, c.shape.bounds())) {
            return Err(format!(
                "mold make: a key at ({:.1}, {:.1}) meets the cavity, the spout or a vent",
                (kb.0[0] + kb.1[0]) / 2.0,
                (kb.0[1] + kb.1[1]) / 2.0
            ));
        }
    }
    Ok(())
}

/// One finding of a rule of the table, located in the part's file.
pub(crate) fn note(
    rules: &Rules,
    file: &str,
    id: &str,
    what: String,
    values: &[&Value],
    detail: &str,
) -> Option<Finding> {
    let rule = rules.rules.get(id)?;
    let mut f = sourced(rules, id, rule, Severity::Note, what, values, true);
    f.location = Location {
        file: Some(file.into()),
        detail: Some(detail.into()),
        ..Location::default()
    };
    Some(f)
}
