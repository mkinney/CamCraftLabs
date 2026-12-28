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

use crate::catalog::{f1, tr};
use crate::data::{Row, Value, id_in, name_of, names_of, pour_check, silicone_for_metal};
use crate::fit::{MM_PER_IN, Tables, known};
use crate::hit::p3;
use crate::make::{Cut, MakeSettings, r4, r4v};
use crate::make_checks::by_id;
use crate::shape::Shape;
use crate::silicone_core::{self, Side};
use findings::Report;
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
    /// The parting plane; for the open mold the plane of its opening.
    pub parting: f64,
    /// The silicone round the part (RESIN-BOX), mm.
    pub wall_mm: f64,
    pub block_min: V,
    pub block_max: V,
    /// Pour spout, gate, then the vents ([`SiliconePlan::vents`] counts on this order).
    pub cuts: Vec<Cut>,
    /// Spheres centred on the parting plane: joined to the lower half, cut from the upper.
    pub keys: Vec<Shape>,
    /// The one-piece open mold (CamCraftLabs#966): a cylinder open at the part's flat base.
    pub open_mold: bool,
    /// The radius of the open mold's cylindrical block, mm; None for the split block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_radius: Option<f64>,
    /// For a metal: the silicone's rating less the pour temperature, in C.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pour_gap_c: Option<f64>,
    pub notes: Vec<String>,
}

impl SiliconePlan {
    /// How many vents the mold has: the cuts after the spout and the gate.
    pub fn vents(&self) -> usize {
        self.cuts.len().saturating_sub(2)
    }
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
    make_with(file, brep, &by_id(s)?, &Tables::shipped()?)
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
        return Err(tr!("silicone.not_silicone", process = pid));
    }
    if s.check.pull != [0.0, 0.0, 1.0] {
        return Err(tr!("make.opens_z"));
    }
    if s.add_draft {
        return Err(tr!("silicone.no_draft"));
    }
    if !s.machine.is_empty() {
        return Err(tr!("silicone.no_machine"));
    }
    let process = t
        .processes
        .rows
        .get(pid)
        .ok_or_else(|| tr!("make.no_process", process = pid))?;
    let mat_id = match s.check.material.trim() {
        "" => process
            .materials
            .first()
            .cloned()
            .ok_or_else(|| tr!("silicone.takes_none", process = pid))?,
        m => id_in(&t.materials, m),
    };
    let mat = t
        .materials
        .rows
        .get(&mat_id)
        .ok_or_else(|| tr!("silicone.no_material", id = mat_id))?;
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
                None => process
                    .mold_materials
                    .first()
                    .cloned()
                    .ok_or_else(|| tr!("silicone.no_silicone", process = pid))?,
            };
            (id, None)
        }
        k => {
            return Err(tr!("silicone.kind", id = mat_id, kind = k));
        }
    };
    if !process.materials.contains(&mat_id) {
        return Err(tr!(
            "make.takes",
            name = name_of(&t.materials, &mat_id),
            process = &process.name,
            list = names_of(&t.materials, &process.materials)
        ));
    }
    let sil = silicone(process, t, &sil_id)?;
    let sil_shrink = known(sil, "shrink");
    let mat_shrink = known(mat, "shrink");
    let shrink_pct = match s.shrink_pct {
        Some(x) if x.is_finite() && (0.0..10.0).contains(&x) => x,
        Some(x) => {
            return Err(tr!("make.shrink_range", percent = x));
        }
        None => {
            let m = mat_shrink
                .and_then(pct)
                .ok_or_else(|| tr!("silicone.no_shrink", id = mat_id))?;
            m + sil_shrink.and_then(pct).unwrap_or(0.0)
        }
    };
    let k = 1.0 + shrink_pct / 100.0;
    let (lo, hi) = brep.bbox();
    let open = match (s.open_mold, s.check.parting) {
        (false, _) => None,
        (true, None) => Some(silicone_core::open_end(brep)?),
        (true, Some(_)) => return Err(tr!("silicone.open.parting")),
    };
    let p = open.map_or(s.check.parting.unwrap_or(lo[2]), |(z, _)| z);
    if !(p >= lo[2] - 1e-9 && p <= hi[2] + 1e-9) {
        return Err(tr!(
            "silicone.parting_outside",
            z = p,
            low = format!("{:.3}", lo[2]),
            high = format!("{:.3}", hi[2])
        ));
    }
    if open.is_none()
        && let Some(q) = silicone_core::cavity_at_parting(brep, p)?
    {
        return Err(tr!(
            "silicone.core.loose",
            x = f1(q[0]),
            y = f1(q[1]),
            z = f1(p)
        ));
    }
    let origin = r4v([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, p]);
    let sc = |q: V| add(origin, scale(sub(q, origin), k));
    let (clo, chi) = (sc(lo), sc(hi));
    let w = t.rules.limit("RESIN-BOX", "wall_in")? * MM_PER_IN;
    let mut covered = Vec::new();
    let (bmin, bmax, cuts, keys, radius) = if let Some((_, side)) = open {
        // The one-piece open mold (CamCraftLabs#966): a cylinder of silicone about the scaled
        // part, from its flat base to a wall past its other end, which joins the cores.
        let r = silicone_core::block_radius(brep, origin, k, w);
        let (z0, z1) = match side {
            Side::Above => (p, chi[2] + w),
            Side::Below => (clo[2] - w, p),
        };
        (
            r4v([origin[0] - r, origin[1] - r, z0]),
            r4v([origin[0] + r, origin[1] + r, z1]),
            Vec::new(),
            Vec::new(),
            Some(r),
        )
    } else {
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
            .ok_or_else(|| tr!("silicone.no_surface"))?;
        let x_s = clo[0] - w / 2.0;
        let (rs, rg) = (SPOUT_MM / 2.0, GATE_MM / 2.0);
        cuts.push(Cut {
            piece: tr!("silicone.piece.spout"),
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
            piece: tr!("silicone.piece.gate"),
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
        covered = highs
            .covered
            .iter()
            .map(|c| tr!("silicone.covered", at = p3(sc(*c))))
            .collect();
        for (i, h) in highs.vents.iter().enumerate() {
            // A vent on a flat face opens onto the face; one at a peak or dome would touch the
            // cavity in one point only, so it starts below the top, inside the cavity.
            let mut at = r4v(sc(h.at));
            if !h.on_face {
                at[2] = r4(at[2] - VENT_SINK_MM);
            }
            cuts.push(Cut {
                piece: tr!("silicone.piece.vent", n = i + 1),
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
        (bmin, bmax, cuts, keys, None)
    };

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
        open_mold: s.open_mold,
        block_radius: radius,
        pour_gap_c,
        notes: Vec::new(),
    };
    let given = s.shrink_pct.is_some();
    let (report, notes) =
        crate::silicone_findings::findings(file, &plan, t, process, mat, sil, given)?;
    let mut plan = plan;
    plan.notes = notes;
    plan.notes.extend(covered);
    Ok(SiliconeMade { plan, report })
}

/// The silicone `id` of the process.
fn silicone<'a>(process: &Row, t: &'a Tables, id: &str) -> Result<&'a Row, String> {
    if !process.mold_materials.iter().any(|m| m == id) {
        return Err(tr!(
            "make.mold_takes",
            id = id,
            process = process.name,
            list = process.mold_materials.join(", ")
        ));
    }
    t.materials
        .rows
        .get(id)
        .filter(|r| r.kind == "silicone")
        .ok_or_else(|| tr!("silicone.no_row", id = id))
}

fn overlap_xy(a: (V, V), b: (V, V)) -> bool {
    (0..2).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

/// Each key must clear the cavity and every cut, seen along the pull.
fn keys_clear(keys: &[Shape], cuts: &[Cut], cavity: (V, V)) -> Result<(), String> {
    for key in keys {
        let kb = key.bounds();
        if overlap_xy(kb, cavity) || cuts.iter().any(|c| overlap_xy(kb, c.shape.bounds())) {
            return Err(tr!(
                "silicone.key_meets",
                x = f1((kb.0[0] + kb.1[0]) / 2.0),
                y = f1((kb.0[1] + kb.1[1]) / 2.0)
            ));
        }
    }
    Ok(())
}
