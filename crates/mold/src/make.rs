//! `mold make` (CamCraftLabs#234): a two-plate injection mold with a flat parting plane, as a
//! plan of solids that `make_script` writes as a SolidCraft command script. The part is checked
//! first (the part check of CamCraftLabs#232; its offered draft can go into the script), scaled
//! by the material's shrinkage about the middle of its footprint on the parting plane, and cut
//! from a block sized by MOLD-BLOCK and the machine; the block gets the sprue and nozzle seat for
//! the machine, a full-round runner on the parting plane (or a trapezoid or half-round one in one
//! half, CamCraftLabs#580, `make_runner_shape`) with a cold-slug well at its end, a gate of the
//! chosen type (edge by default; fan, tab or tunnel, CamCraftLabs#577) placed from the part
//! (`gate_place`, CamCraftLabs#578), vents at the far side of the cavity and at the runner end,
//! ejector pin holes
//! through the moving half and two dowel holes, and is split at the parting plane into the two
//! halves. Shot, clamp, flow and size of the result are checked by `fit` (CamCraftLabs#233).
//! With the process `epoxy-tooling` (CamCraftLabs#236) the same mold is cast in an epoxy: the
//! epoxy's cure shrinkage is added and its limits are findings (`epoxy`).
//! Provenance: our own code; the numbers and their sources are in data/mold/ and
//! docs/decisions/234-mold-make.md and 236-mold-silicone-epoxy.md.

use crate::data::{machines, materials, processes};
use crate::fit::{self, Feed, Flow, Job, Tables, known};
use crate::make_feed::{self, Sprue};
use crate::make_runner_shape::{self, Runner};
use crate::rules::rules;
use crate::shape::Shape;
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{V, add, len, scale, sub};

pub use crate::make_plan::{Cut, Made, MakeSettings, Plan, r4, r4v};

/// The mold for the part, with the full-round runner.
pub fn make(file: &str, brep: &Brep, s: &MakeSettings) -> Result<Made, String> {
    make_with(file, brep, s, &Runner::default())
}

/// The mold for the part with the given runner section (CamCraftLabs#580, `make_runner_shape`).
pub fn make_with(file: &str, brep: &Brep, s: &MakeSettings, run: &Runner) -> Result<Made, String> {
    let pull = s.check.pull;
    crate::rotational::refuse_make(&s.process)?;
    crate::rotational::refuse_make(&s.check.process)?;
    crate::make_gate::refuse(s.gate, false)?;
    if !s.check.side_actions.is_empty() {
        return Err("mold make draws no slide: a mold for a part with a side action (MOLD-SIDE-ACTION) is not planned".into());
    }
    if len(sub(machinability::geom::unit(pull), [0.0, 0.0, 1.0])) > 1e-9 {
        return Err(
            "mold make: the mold opens along +Z only; turn the part so that it does".into(),
        );
    }
    crate::make_cavities::valid(s.cavities, &s.process)?;
    crate::make_cavities::gate_choice_fits(s)?;
    // The balanced layout of CamCraftLabs#579 is built for the edge gate only (merge of #577 and #579).
    if s.cavities != 1 && s.gate != crate::make_gate::GateKind::Edge {
        return Err(format!(
            "mold make: --cavities {} takes the edge gate only; --gate {} is for one cavity",
            s.cavities,
            s.gate.name()
        ));
    }
    // The multi-cavity layout (CamCraftLabs#579) cuts a full-round runner in both halves only.
    if s.cavities != 1 && *run != Runner::default() {
        return Err(format!(
            "mold make: --runner trapezoid|half-round is for one cavity (--cavities 1); --cavities {} has a full-round runner",
            s.cavities
        ));
    }
    // A runner in one half (CamCraftLabs#580) meets the edge gate only: the fan, tab and tunnel
    // cuts of CamCraftLabs#577 lie in the moving half.
    if *run != Runner::default() && s.gate != crate::make_gate::GateKind::Edge {
        return Err(format!(
            "mold make: --runner trapezoid|half-round takes the edge gate only; --gate {} has a full-round runner",
            s.gate.name()
        ));
    }
    let check = crate::check(file, brep, &s.check)?;
    if check.cast.is_some() {
        crate::make_gate::refuse(s.gate, true)?;
        if *run != Runner::default() {
            return Err("mold make: --runner is for an injection mold".into());
        }
        return crate::cast_make::make(file, brep, s, check);
    }
    if s.crucible.is_some() || s.crucible_cm3.is_some() {
        return Err("mold make: a crucible is for a gravity mold (--process)".into());
    }
    let rules = rules()?;
    let (mats, machs, procs) = (materials()?, machines()?, processes()?);
    // An epoxy tool (CamCraftLabs#236): the epoxy and its cure shrinkage.
    let epoxy = crate::epoxy::select(s, &check.material, &procs, &mats)?;
    let mat = mats
        .rows
        .get(&check.material)
        .ok_or(format!("mold make: no material {}", check.material))?;
    let machine = machs
        .rows
        .get(&s.machine)
        .filter(|r| r.kind == "machine")
        .ok_or(format!(
            "mold make: machine '{}': use one of {}",
            s.machine,
            machs.rows.keys().cloned().collect::<Vec<_>>().join(", ")
        ))?;
    let plastic_pct = known(mat, "shrink")
        .filter(|v| v.unit.as_deref() == Some("%"))
        .map(|v| {
            let (lo, hi) = (
                v.min.or(v.max).unwrap_or(0.0),
                v.max.or(v.min).unwrap_or(0.0),
            );
            (lo + hi) / 2.0
        });
    let shrink_pct = match s.shrink_pct {
        Some(x) if x.is_finite() && (0.0..10.0).contains(&x) => x,
        Some(x) => {
            return Err(format!(
                "mold make: shrinkage {x} % is not between 0 and 10"
            ));
        }
        // An epoxy tool adds the epoxy's own cure shrinkage (MOLD-SHRINK, Bryce vol. II p. 27).
        None => {
            plastic_pct.ok_or(format!("mold make: no shrinkage for {}", check.material))?
                + epoxy.as_ref().map_or(0.0, |e| e.1)
        }
    };
    let wall = check.nominal_wall.ok_or(
        "mold make: the part check measured no wall, so the gate cannot be sized".to_string(),
    )?;
    let k = 1.0 + shrink_pct / 100.0;
    let p = check.parting;
    let (lo, hi) = brep.bbox();
    let origin = r4v([(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, p]);
    let sc = |q: V| add(origin, scale(sub(q, origin), k));
    let sc_back = |q: V| add(origin, scale(sub(q, origin), 1.0 / k));
    let (clo, chi) = (sc(lo), sc(hi));
    let mut notes = Vec::new();

    // Steel round the cavity (MOLD-BLOCK): 1.5 x the depth, at least the machine's own.
    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let metal = known(machine, "metal_round_cavity")
        .and_then(fit::mm)
        .unwrap_or(0.0);
    let w0 = (rules.limit("MOLD-BLOCK", "wall_depth_ratio")? * (chi[2] - clo[2])).max(metal);
    let dowel_mm = make_feed::dowel(&rules, machine)?;
    // A dowel sits one diameter in from the block's edges, so the side wall holds three
    // diameters (our own layout choice; MOLD-ALIGN says only "close to the edge").
    let w = w0.max(3.0 * dowel_mm);

    let sprue: Sprue = make_feed::sprue(&rules, &s.machine, machine)?;
    let seat_depth = sprue.seat.depth();
    let z_b = clo[2] - w0.max(seat_depth + steel);
    let z_t = chi[2] + w0;
    let r_e = sprue.entry_mm / 2.0;
    let z_start = z_b + seat_depth;
    let tan = sprue.taper_per_side_deg.to_radians().tan();
    let r_foot = r_e + (p - z_start) * tan;
    let r_max = r_foot.max(sprue.seat.face_radius(r_e));
    // Two or four cavities with a balanced runner (CamCraftLabs#579) have their own layout.
    if s.cavities != 1 {
        let t = Tables {
            rules,
            processes: procs,
            materials: mats,
            machines: machs,
        };
        let (shrink, z) = ((plastic_pct, shrink_pct), (z_b, z_t, r_foot, r_max));
        let base = crate::make_cavities::Base {
            file,
            brep,
            s,
            check,
            t,
            epoxy,
            shrink,
            wall,
            k,
            origin,
            bbox: (clo, chi),
            walls: (w0, w),
            dowel_mm,
            sprue,
            z,
        };
        return crate::make_cavities::make(base);
    }

    // The gate where the part says (CamCraftLabs#578), the cavity vent across from it. The layout
    // is drawn in the frame turned so that the gate's side is -X (`fr.local`), then turned back.
    let [gd, _, land] = make_feed::gate(&rules, mat, wall, 1.0)?;
    let part_tris = crate::make_checks::tris(brep);
    let gp = crate::gate_place::choose(&crate::gate_place::Input {
        brep,
        tris: &part_tris,
        parting: p,
        depth: gd,
        wall,
        flow_limit: known(mat, "flow_ratio").and_then(|v| v.max.or(v.min)),
        cosmetic: &s.cosmetic_faces,
        choice: s.gate_at.as_ref(),
    })?;
    let (fr, at_gate) = (gp.chosen.side, gp.chosen.at);
    let at_vent = crate::gate_place::vent(brep, &part_tris, p, p + gd, fr.opposite())
        .ok_or("mold make: the part has no surface at the parting plane")?;
    let (g, v) = (fr.local(sc(at_gate)), fr.local(sc(at_vent)));
    let (wlo, whi) = (clo, chi);
    let (clo, chi) = fr.local_box(wlo, whi);
    // The runner is as long for each gate type as for the edge gate (CamCraftLabs#577): a gate
    // that reaches farther from the part moves the sprue with it.
    let (x_re, x_s) = (g[0] - land, g[0] - steel - r_max);
    let d_r = make_feed::runner_diameter(&rules, &check.material, x_re - x_s)?;
    let well = d_r * rules.limit("MOLD-COLD-SLUG", "length_runner_diameters")?;
    let gate = make_feed::gate(&rules, mat, wall, d_r)?;
    let in_part = |q: V| crate::make_checks::inside(&part_tris, sc_back(fr.world(q)));
    let at = crate::make_gate::GateIn {
        g,
        parting: p,
        wall,
        runner: d_r,
        edge: gate,
        material: &check.material,
        half_span: chi[1] - clo[1],
        in_part: &in_part,
    };
    let lay = crate::make_gate::layout(s.gate, &rules, &at)?;
    let (x_re, x_s) = (g[0] - lay.reach, x_s - (lay.reach - land));
    let x_we = x_s - well;
    let (vent_c, vent_r) = make_feed::vent_depths(&check.material, mat)?;
    let vl = rules.limit("MOLD-VENT", "land_mm")?;
    let vw = rules.limit("MOLD-VENT", "width_mm")?;
    let relief = rules.limit("MOLD-VENT", "relief_mm")?;

    let bmin = [
        (clo[0] - w).min(x_s - r_max - steel).min(x_we - vl - steel),
        (clo[1] - w).min(g[1] - r_max - steel),
        z_b,
    ];
    let bmax = [chi[0] + w, (chi[1] + w).max(g[1] + r_max + steel), z_t];
    let (bmin, bmax) = (r4v(bmin), r4v(bmax));

    let zc = [0.0, 0.0, 1.0];
    let mut cuts = Vec::new();
    let mut cut = |piece: &str, rule: &str, shape: Shape, start: Option<Shape>| {
        cuts.push(Cut {
            piece: piece.into(),
            rule: rule.into(),
            shape: shape.mapped(|q| fr.world(q)),
            start: start.map(|s| s.mapped(|q| fr.world(q))),
        })
    };
    for c in make_feed::sprue_cuts(&sprue, [x_s, g[1]], z_b, p) {
        cut(&c.piece, &c.rule, c.shape, c.start);
    }
    // Full round in both halves, or a one-half section of the same flow (CamCraftLabs#580).
    let section = make_runner_shape::section(run, d_r)?;
    let runner = make_runner_shape::cut(section.as_ref(), d_r, x_we, x_re, g[1], p)?;
    cut("Runner and cold-slug well", "MOLD-RUNNER", runner, None);
    notes.extend(section.iter().flat_map(make_runner_shape::notes));
    // The gate is in the half of the runner, so that the two meet (CamCraftLabs#580): a runner in
    // the fixed half has its edge gate below the parting plane (a one-half runner takes the edge
    // gate only). A full-round runner uses both halves; its gate stays on the moving side.
    let fixed = matches!(
        section.as_ref().map(|s| s.half),
        Some(make_runner_shape::Half::Fixed)
    );
    for mut c in lay.cuts {
        if fixed && let Shape::Box { min, max } = &mut c.shape {
            (min[2], max[2]) = (r4(p - gd), r4(p));
        }
        cut(&c.piece, &c.rule, c.shape, c.start);
    }
    for (piece, x0, x1, y, depth) in [
        ("Cavity vent land", v[0] - 0.5, v[0] + vl, v[1], vent_c),
        ("Cavity vent relief", v[0] + vl, bmax[0] + 1.0, v[1], relief),
        (
            "Runner vent land",
            x_we - vl,
            x_we + d_r / 4.0,
            g[1],
            vent_r,
        ),
        ("Runner vent relief", bmin[0] - 1.0, x_we - vl, g[1], relief),
    ] {
        cut(
            piece,
            "MOLD-VENT",
            Shape::Box {
                min: r4v([x0, y - vw / 2.0, p]),
                max: r4v([x1, y + vw / 2.0, p + depth]),
            },
            None,
        );
    }
    let pins = make_feed::ejectors(&rules, brep, p)?;
    if pins.is_empty() {
        notes.push("MOLD-EJECT: no flat face of the part that faces the moving half has room for a pin of the smallest size; the part is taken out by hand".into());
    }
    for pin in &pins {
        let at = fr.local(sc(pin.at));
        cut(
            &format!("Ejector pin on F{}", pin.face),
            "MOLD-EJECT",
            Shape::Cylinder {
                base: r4v(at),
                axis: zc,
                radius: r4(pin.diameter / 2.0),
                height: r4(z_t + 1.0 - at[2]),
            },
            None,
        );
    }
    // An ejector under the cold-slug well, as large as the runner allows (MOLD-COLD-SLUG).
    let well_pin = (d_r * 2.0).floor() / 2.0;
    if well_pin >= rules.limit("MOLD-EJECT", "pin_min_mm")? {
        cut(
            "Ejector pin under the cold-slug well",
            "MOLD-COLD-SLUG",
            Shape::Cylinder {
                base: r4v([x_s - well / 2.0, g[1], p]),
                axis: zc,
                radius: r4(well_pin / 2.0),
                height: r4(z_t + 1.0 - p),
            },
            None,
        );
    }
    // Two dowels at opposite corners, the second moved one diameter along X so that the
    // halves close one way only (MOLD-ALIGN).
    for (x, y) in [
        (bmax[0] - dowel_mm, bmax[1] - dowel_mm),
        (bmin[0] + 2.0 * dowel_mm, bmin[1] + dowel_mm),
    ] {
        cut(
            "Dowel hole",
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
    crate::make_checks::dowels_clear(&cuts, (wlo, whi))?;
    if 2.0 * r_foot < wall + rules.limit("MOLD-SPRUE", "foot_over_wall_mm")? {
        notes.push(format!(
            "MOLD-SPRUE: the sprue foot ({:.2} mm) is less than the wall + 1 mm ({:.2} mm); a longer fixed half or a larger taper opens it",
            2.0 * r_foot,
            wall + 1.0
        ));
    }
    notes.push(format!("MOLD-VENT: one cavity vent at the {} side, across from the gate (its place and why are in gate_place and the MOLD-GATE note), and one at the runner end; move them if the last place to fill is elsewhere.", fr.opposite().label()));
    notes.push(lay.note);
    // The feed: sprue, runner and well, and the gate of each type (MOLD-GATE, MOLD-GATE-*).
    let feed: Vec<&Cut> = cuts
        .iter()
        .filter(|c| {
            ["MOLD-SPRUE", "MOLD-RUNNER"].contains(&c.rule.as_str())
                || c.rule.starts_with("MOLD-GATE")
        })
        .collect();
    let feed_volume_mm3 = feed.iter().map(|c| c.shape.volume()).sum();
    let feed_area: f64 = feed
        .iter()
        .filter(|c| c.piece != "Nozzle seat")
        .map(|c| c.shape.shadow_z())
        .sum();
    // The file name only: a script or a stored plan carries no local folder.
    let part = std::path::Path::new(file)
        .file_name()
        .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned());
    let gate_found = crate::gate_weld::findings(&rules, &gp)?;
    let (bmin, bmax) = fr.world_box(bmin, bmax);
    let plan = Plan {
        part,
        part_body: s.part_body.clone(),
        process: s.process.clone(),
        mold_material: epoxy.as_ref().map(|e| e.0.clone()),
        machine: s.machine.clone(),
        material: check.material.clone(),
        shrink_pct,
        factor: k,
        origin,
        parting: p,
        block_min: bmin,
        block_max: bmax,
        sprue,
        runner_mm: d_r,
        runner: section,
        gate: lay.channel,
        gate_place: Some(gp),
        gate_type: Some(s.gate),
        gate_sizes: Some(lay.sizes),
        pins,
        dowel_mm,
        cuts,
        feed_volume_mm3,
        notes,
        cast: None,
        layout: None,
    };
    let job = Job {
        process: s.process.clone(),
        material: check.material.clone(),
        machine: s.machine.clone(),
        pull,
        cavities: 1,
        feed: Feed {
            volume_mm3: feed_volume_mm3,
            projected_mm2: feed_area,
        },
        block_mm: Some([bmax[0] - bmin[0], bmax[1] - bmin[1], bmax[2] - bmin[2]]),
        flow: Some(Flow {
            gate: at_gate,
            wall_mm: wall,
        }),
    };
    let tables = Tables {
        rules,
        processes: procs,
        materials: mats,
        machines: machs,
    };
    let fitted = fit::check(&part_tris, &job, &tables)?;
    let mut all = check.report.findings.clone();
    all.extend(gate_found);
    all.extend(fitted.findings);
    let mut plan = plan;
    plan.notes.extend(fitted.notes);
    // The epoxy's limits (CamCraftLabs#236), read against the same rows as the fit.
    if let Some((id, _)) = &epoxy {
        let shrink = (plastic_pct, shrink_pct, s.shrink_pct.is_some());
        let (found, notes) = crate::epoxy::limits(&tables, &job, id, shrink)?;
        all.extend(found);
        plan.notes.extend(notes);
    }
    Ok(Made {
        plan,
        report: Report::new(all),
        check,
    })
}
