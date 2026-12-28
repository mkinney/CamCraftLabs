//! `mold make --process gravity-permanent|zamak-gravity` (CamCraftLabs#235): a permanent mold
//! for gravity pouring, with a flat parting plane at the part's foot and the metal poured from
//! the top. The part is checked by the casting check, scaled by the metal's shrinkage, and cut
//! from a block with a pouring basin (CAST-BASIN), a sprue tapered narrow end down (CAST-SPRUE)
//! whose base, the choke, is sized by Chastain's formula, a sprue well (CAST-WELL), a square
//! runner two thirds above the parting plane with ingates off its top in the ratio 1:2:5
//! (CAST-GATING), runner extensions past the ingates (CAST-RUNNER-END), an open riser on each
//! thick section (CAST-RISER), vents at the parting plane (CAST-VENT) and two dowel holes, and is
//! split at the parting plane. The feed rules and the melt (CAST-MELT) are then checked on it.
//! Provenance: our own code; the numbers and their sources are in data/mold/ and
//! docs/decisions/235-mold-casting.md.

use crate::cast::{CastFacts, MAKE};
use crate::cast_feed;
use crate::cast_findings::{self, FeedCheck};
use crate::cast_junction;
use crate::cast_layout::{self, CastPlan, VENT_DEPTH_MM};
use crate::catalog::{t, tr};
use crate::check::Check;
use crate::data::{crucibles, materials, name_of, names_of, processes};
use crate::fit::MM_PER_IN;
use crate::make::{Cut, Made, MakeSettings, Plan, r4, r4v};
use crate::make_feed::{Seat, Sprue};
use crate::rules::rules;
use crate::shape::Shape;
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, scale, sub};

/// The gravity mold for the part; `check` is its casting check.
pub fn make(file: &str, brep: &Brep, s: &MakeSettings, check: Check) -> Result<Made, String> {
    let facts: CastFacts = check.cast.clone().ok_or(t("make_cast.not_casting"))?;
    if !MAKE.contains(&facts.process.as_str()) {
        // The refusal names the processes as processes.json shows them, not their ids
        // (CamCraftLabs#1503).
        let procs = processes()?;
        return Err(tr!(
            "make_cast.reference",
            process = name_of(&procs, &facts.process),
            choices = names_of(&procs, &MAKE)
        ));
    }
    let rules = rules()?;
    let mats = materials()?;
    let row = mats
        .rows
        .get(&check.material)
        .ok_or(tr!("make_cast.no_material", material = check.material))?;
    let metal = (check.material.as_str(), row);
    let shrink_pct = cast_layout::shrink(s.shrink_pct, metal)?;
    let k = 1.0 + shrink_pct / 100.0;
    let p = check.parting;
    let (lo, hi) = brep.bbox();
    let origin = r4v([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, p]);
    let sc = |q: V| add(origin, scale(sub(q, origin), k));
    let (clo, chi) = (sc(lo), sc(hi));
    let part_mm3 = brep.volume * k.powi(3);
    let (dens, _) = cast_feed::density_lb_in3(row)
        .ok_or(tr!("make_cast.no_density", material = check.material))?;
    let weight_lb = part_mm3 / MM_PER_IN.powi(3) * dens;
    let thinnest = facts
        .thinnest_wall
        .or(check.nominal_wall)
        .ok_or(t("make_cast.no_wall"))?;

    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let w0 = rules.limit("MOLD-BLOCK", "wall_depth_ratio")? * (chi[2] - clo[2]);
    let dowel_mm = rules.limit("MOLD-ALIGN", "dowel_in")? * MM_PER_IN;
    let w = w0.max(3.0 * dowel_mm);
    let lay = cast_layout::layout(
        &rules,
        metal,
        weight_lb,
        thinnest / MM_PER_IN,
        p,
        chi[2] + w0,
    )?;
    let (h, a, z_choke, z_t) = (lay.h, lay.a, lay.z_choke, lay.z_t);
    let basin_d = rules.limit("CAST-BASIN", "depth_in")? * MM_PER_IN;
    let taper = cast_feed::sprue_taper_deg(&rules)?;
    let r_c = (a / std::f64::consts::PI).sqrt();
    let sprue_len = z_t - basin_d - z_choke + 0.5;
    let r_top = r_c + sprue_len * taper.to_radians().tan();
    let ws = (rules.limit("CAST-WELL", "area_choke_ratio")? * a).sqrt();
    let wd = rules.limit("CAST-WELL", "depth_runner_ratio")? * h;
    let ext = rules.limit("CAST-RUNNER-END", "length_in")? * MM_PER_IN;
    let r_bot = z_choke - h;
    let tris = crate::make_checks::tris(brep);
    // The part's -X side at a scaled Y: its foot's scaled X and its scaled height.
    let side = |y: f64| {
        let uy = origin[1] + (y - origin[1]) / k;
        cast_layout::side_at(&tris, lo, hi, uy, p).map(|(x, t)| (sc([x, uy, p])[0], t * k))
    };
    let gates = cast_layout::gates(&rules, a, h, clo, chi, &side)?;
    let (gates_y, gw, gt, gate_ends) = (&gates.ys, gates.width, gates.thick, &gates.ends);
    let cy = (clo[1] + chi[1]) / 2.0;
    // The cross runner stands one runner depth off the part's -X side, so each ingate is as
    // long as the runner is deep (our own choice; Chastain p. 84: "as short as possible").
    let x_r = clo[0] - 1.5 * h;
    let (risers, casting_modulus) = cast_layout::risers(&rules, &facts, k, &sc, z_t)?;
    let riser_hi = risers.iter().fold([f64::MIN; 2], |m, (at, d, _)| {
        [m[0].max(at[0] + d / 2.0), m[1].max(at[1] + d / 2.0)]
    });
    let riser_lo = risers.iter().fold([f64::MAX; 2], |m, (at, d, _)| {
        [m[0].min(at[0] - d / 2.0), m[1].min(at[1] - d / 2.0)]
    });
    // The sprue and well stand on the -X side, clear of the runner, the part and the risers.
    let x_s = (x_r - h / 2.0 - steel - ws / 2.0)
        .min(clo[0] - steel - r_top)
        .min(riser_lo[0] - steel - r_top.max(ws / 2.0));
    let y_s = cy;
    let basin_b = basin_d.max(4.0 * r_top);

    let mut cuts = Vec::new();
    let mut cut = |piece: &str, rule: &str, shape: Shape, start: Option<Shape>| {
        cuts.push(Cut {
            piece: piece.into(),
            rule: rule.into(),
            shape,
            start,
        })
    };
    let zc = [0.0, 0.0, 1.0];
    let bx = |x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64| Shape::Box {
        min: r4v([x0, y0, z0]),
        max: r4v([x1, y1, z1]),
    };
    cut(
        t("make_cast.basin"),
        "CAST-BASIN",
        bx(
            x_s + r_top - basin_b,
            y_s - basin_b / 2.0,
            z_t - basin_d,
            x_s + r_top,
            y_s + basin_b / 2.0,
            z_t + 1.0,
        ),
        None,
    );
    cut(
        t("make_cast.sprue"),
        "CAST-SPRUE",
        Shape::Frustum {
            base: r4v([x_s, y_s, z_choke]),
            axis: zc,
            radius: r4(r_c),
            taper_deg: taper,
            length: r4(sprue_len),
        },
        Some(Shape::Cylinder {
            base: r4v([x_s, y_s, z_choke - 1.0]),
            axis: zc,
            radius: r4(r_c),
            height: 1.0,
        }),
    );
    cut(
        t("make_cast.well"),
        "CAST-WELL",
        bx(
            x_s - ws / 2.0,
            y_s - ws / 2.0,
            z_choke - wd,
            x_s + ws / 2.0,
            y_s + ws / 2.0,
            z_choke,
        ),
        None,
    );
    let y0 = gates_y.iter().fold(f64::MAX, |m, y| m.min(*y)) - gw / 2.0;
    let y1 = gates_y.iter().fold(f64::MIN, |m, y| m.max(*y)) + gw / 2.0;
    cut(
        t("make_cast.from_well"),
        "CAST-GATING",
        bx(
            x_s,
            y_s - h / 2.0,
            r_bot,
            x_r + h / 2.0,
            y_s + h / 2.0,
            z_choke,
        ),
        None,
    );
    cut(
        t("make_cast.runner"),
        "CAST-GATING",
        bx(
            x_r - h / 2.0,
            y0.min(y_s - h / 2.0),
            r_bot,
            x_r + h / 2.0,
            y1.max(y_s + h / 2.0),
            z_choke,
        ),
        None,
    );
    let (ry0, ry1) = (y0.min(y_s - h / 2.0), y1.max(y_s + h / 2.0));
    for (y_a, y_b) in [(ry0 - ext, ry0), (ry1, ry1 + ext)] {
        cut(
            t("make_cast.extension"),
            "CAST-RUNNER-END",
            bx(x_r - h / 2.0, y_a, r_bot, x_r + h / 2.0, y_b, z_choke),
            None,
        );
    }
    for (y, xe) in gates_y.iter().zip(gate_ends) {
        cut(
            t("make_cast.ingate"),
            "CAST-GATING",
            bx(x_r, y - gw / 2.0, p, *xe, y + gw / 2.0, p + gt),
            None,
        );
    }
    for (at, d, hr) in &risers {
        cut(
            t("make_cast.riser"),
            "CAST-RISER",
            Shape::Cylinder {
                base: r4v([at[0], at[1], at[2] - 0.5]),
                axis: zc,
                radius: r4(d / 2.0),
                height: r4(hr + 1.5),
            },
            None,
        );
    }
    let z_b = (clo[2] - w0).min(z_choke - wd - steel);
    let bmin = r4v([
        (clo[0] - w)
            .min(x_s + r_top - basin_b - steel)
            .min(riser_lo[0] - steel),
        (clo[1] - w)
            .min(ry0 - ext - w)
            .min(y_s - basin_b / 2.0 - steel)
            .min(riser_lo[1] - steel),
        z_b,
    ]);
    let bmax = r4v([
        (chi[0] + w).max(riser_hi[0] + steel),
        (chi[1] + w)
            .max(ry1 + ext + w)
            .max(y_s + basin_b / 2.0 + steel)
            .max(riser_hi[1] + steel),
        z_t,
    ]);
    // Vents on the parting plane: from the cavity's +X side and from each runner end to the
    // block's edge (CAST-VENT, Chastain p. 82: "the end of the runner is vented").
    let vw = rules.limit("MOLD-VENT", "width_mm")?;
    let vents = [
        (
            t("make_cast.cavity_vent"),
            chi[0] - 0.5,
            bmax[0] + 1.0,
            cy - vw / 2.0,
            cy + vw / 2.0,
        ),
        (
            t("make_cast.runner_vent"),
            x_r - vw / 2.0,
            x_r + vw / 2.0,
            bmin[1] - 1.0,
            ry0 - ext + 0.5,
        ),
        (
            t("make_cast.runner_vent"),
            x_r - vw / 2.0,
            x_r + vw / 2.0,
            ry1 + ext - 0.5,
            bmax[1] + 1.0,
        ),
    ];
    for (piece, x0, x1, ya, yb) in vents {
        cut(
            piece,
            "CAST-VENT",
            bx(x0, ya, p, x1, yb, p + VENT_DEPTH_MM),
            None,
        );
    }
    for (x, y) in [
        (bmax[0] - dowel_mm, bmax[1] - dowel_mm),
        (bmin[0] + 2.0 * dowel_mm, bmin[1] + dowel_mm),
    ] {
        cut(
            t("make_cast.dowel"),
            "MOLD-ALIGN",
            Shape::Cylinder {
                base: r4v([x, y, z_b - 1.0]),
                axis: zc,
                radius: r4(dowel_mm / 2.0),
                height: r4(z_t - z_b + 2.0),
            },
            None,
        );
    }
    crate::make_checks::dowels_clear(&cuts, (clo, chi))?;

    let feed_volume_mm3 = cast_layout::feed_volume(&cuts);
    // The basin is full when the pour ends: it, the sprue, the casting and the open risers are
    // joined, and the risers stand up to the block's top, so the metal stands at one level in all.
    let melt_mm3 = part_mm3 + feed_volume_mm3 + basin_b * basin_b * basin_d;
    let feed = FeedCheck {
        choke_mm2: a,
        sprue_taper: taper.to_radians().tan(),
        narrow_end_down: true,
        well_mm2: ws * ws,
        well_depth: wd,
        runner_mm2: h * h,
        runner_depth: h,
        gate_mm2: gates_y.len() as f64 * gw * gt,
        basin_depth: basin_d,
        extension: ext,
        casting_modulus,
        riser_moduli: risers
            .iter()
            .map(|(_, d, hr)| cast_feed::riser_modulus(*d, *hr))
            .collect(),
        vents: vents.len(),
        melt_mm3,
    };
    let at = r4v([x_s, y_s, z_choke]);
    let mut all = check.report.findings.clone();
    all.extend(
        cast_findings::feed(&rules, &feed, at)?
            .into_iter()
            .map(|h| h.finding),
    );
    let on_part = cast_layout::contacts(&risers, &gates, (origin, k));
    let planted = cast_junction::contacts(&rules, &Mesh::from_brep(brep), &on_part)?;
    all.extend(planted.into_iter().map(|h| h.finding));
    let crucible = cast_layout::crucible(s)?;
    let melt = cast_findings::melt(
        &rules,
        &mats,
        &crucibles()?,
        metal,
        melt_mm3,
        crucible.as_ref(),
        at,
    )?;
    all.extend(melt.into_iter().map(|h| h.finding));
    for f in &mut all {
        f.location.file.get_or_insert_with(|| file.to_string());
    }
    let notes = cast_layout::notes(&lay, &gates, [basin_d, basin_b], vw);
    let part = std::path::Path::new(file)
        .file_name()
        .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned());
    let plan = Plan {
        part,
        part_body: s.part_body.clone(),
        process: facts.process.clone(),
        mold_material: None,
        machine: String::new(),
        material: check.material.clone(),
        shrink_pct,
        factor: k,
        origin,
        parting: p,
        block_min: bmin,
        block_max: bmax,
        sprue: Sprue {
            entry_mm: 2.0 * r_top,
            taper_per_side_deg: taper,
            seat: Seat::None,
        },
        runner_mm: h,
        runner: None,
        gate: [gt, gw, h],
        gate_place: None,
        gate_type: None,
        gate_sizes: None,
        three_plate: None,
        pins: Vec::new(),
        dowel_mm,
        cuts,
        feed_volume_mm3,
        notes,
        cast: Some(CastPlan {
            process: facts.process.clone(),
            choke: lay.choke,
            weight_lb,
            sprue_height_in: lay.sprue_h_in,
            gates: gates_y.len(),
            gate_mm: [gt, gw],
            feed,
        }),
        layout: None,
    };
    Ok(Made {
        plan,
        report: Report::new(all),
        check,
    })
}
