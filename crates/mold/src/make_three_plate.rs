//! `mold make --gate pin` (CamCraftLabs#608): a three-plate injection mold with one, two or four
//! cavities. From the nozzle up: the sprue plate (seat and sprue), the floating plate (the fixed
//! side of the cavity, with a pin gate and its drop under each cavity) and the moving half. The
//! runner lies on the plane between the sprue plate and the floating plate: one straight
//! full-round runner from the sprue to each drop, all of one length, each running on past its
//! drop as a cold-slug well. The plan gives how far each of the two planes must open.
//! Provenance: our own layout and statics; the sizes are the MOLD-* rules of data/mold/rules.json;
//! our own picks are in docs/decisions/608-three-plate.md.

use crate::catalog::{t, tr};
use crate::fit::{self, Feed, Flow, Job};
use crate::gate_side::SIDES;
use crate::make_cavities::{Base, cut, runner};
use crate::make_feed;
use crate::make_gate::{GateKind, GateSizes};
use crate::make_pin::{self, Drop, START_MM};
use crate::make_plan::{Cut, Made, Plan, r4, r4v};
use crate::make_runner::{self, Seg};
use crate::make_three_parts::{places, stack, vent, words};
use crate::shape::Shape;
use findings::Report;
use machinability::geom::{V, add, scale, sub};

pub use crate::make_three_parts::ThreePlate;

/// The three-plate mold with `b.s.cavities` (1, 2 or 4) cavities.
pub fn make(b: Base) -> Result<Made, String> {
    let n = b.s.cavities;
    let rules = &b.t.rules;
    let p = b.check.parting;
    let ((clo, chi), (w0, w), (.., z_t, _, _)) = (b.bbox, b.walls, b.z);
    let mat =
        b.t.materials
            .rows
            .get(&b.check.material)
            .ok_or_else(|| tr!("make.no_material", id = b.check.material))?;
    let sc = |q: V| add(b.origin, scale(sub(q, b.origin), b.k));
    let tris = crate::make_checks::tris(b.brep);
    let in_part = |q: V| {
        let back = add(b.origin, scale(sub(q, b.origin), 1.0 / b.k));
        crate::make_checks::inside(&tris, back)
    };
    let drop = Drop::new(rules, b.wall, b.sprue.taper_per_side_deg)?;
    let low = clo[2].min(p);
    let place = make_pin::choose(&make_pin::Input {
        brep: b.brep,
        tris: &tris,
        parting: p,
        wall: b.wall,
        low,
        cosmetic: &b.s.cosmetic_faces,
        choice: b.s.gate_at.as_ref(),
        drop,
        sc: &sc,
        in_part: &in_part,
    })?;
    let g = r4v(sc(place.at));
    let st = stack(&b, &drop, g[2], low)?;
    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let ratio = rules.limit("MOLD-COLD-SLUG", "length_runner_diameters")?;
    let foot = drop.radius(g[2] - st.plane);
    // Steel between the sprue's well and a drop, both in the floating plate.
    let least = st.r_foot + steel + foot;
    let (offsets, s_xy) = places(n, [g[0], g[1]], clo, chi, w0, least);
    let gates: Vec<V> = offsets.iter().map(|o| r4v(add(g, *o))).collect();

    let zc = [0.0, 0.0, 1.0];
    let mut cuts = make_feed::sprue_cuts(&b.sprue, s_xy, st.z_b, st.plane);
    cuts.push(cut(
        t("make.piece.sprue.well").into(),
        "MOLD-RUNNER",
        Shape::Cylinder {
            base: r4v([s_xy[0], s_xy[1], st.plane]),
            axis: zc,
            radius: r4(st.r_foot),
            height: r4(st.well),
        },
    ));
    let segs: Vec<Seg> = gates
        .iter()
        .enumerate()
        .map(|(i, q)| Seg {
            piece: tr!("make.piece.runner.pin_gate", n = i + 1),
            a: s_xy,
            b: [q[0], q[1]],
            d: st.d,
            ext: st.d * ratio,
        })
        .collect();
    cuts.extend(segs.iter().map(|s| runner(s, st.plane)));
    for (i, q) in gates.iter().enumerate() {
        // The land is the end of the cone's 1 mm start cylinder; the rest of that cylinder lies
        // in the cavity.
        let z = q[2] - drop.land;
        let mut c = cut(
            tr!("make.piece.pin_gate", n = i + 1),
            "MOLD-GATE-PIN",
            Shape::Frustum {
                base: r4v([q[0], q[1], z]),
                axis: [0.0, 0.0, -1.0],
                radius: r4(drop.orifice / 2.0),
                taper_deg: drop.taper_deg,
                length: r4(z - st.plane),
            },
        );
        c.start = Some(Shape::Cylinder {
            base: r4v([q[0], q[1], z + START_MM]),
            axis: [0.0, 0.0, -1.0],
            radius: r4(drop.orifice / 2.0),
            height: START_MM,
        });
        cuts.push(c);
    }

    let [gd, ..] = make_feed::gate(rules, mat, b.wall, 1.0)?;
    let (vent_c, vent_r) = make_feed::vent_depths(&b.check.material, mat)?;
    let v = |key: &str| rules.limit("MOLD-VENT", key);
    let (vl, vw, relief) = (v("land_mm")?, v("width_mm")?, v("relief_mm")?);
    // Reliefs run out to the block's edge, which is not known yet: name, axis, sign, from, across, Z.
    let mut reliefs = Vec::new();
    let mut cavity_vents = 0;
    for (i, o) in offsets.iter().enumerate() {
        // A gate under the part fills toward every side: a vent on each side that has no other
        // cavity behind it.
        for side in SIDES {
            let out = side.world([-1.0, 0.0, 0.0]);
            let k = usize::from(!side.along_x());
            if out[k] * o[k] < -1e-9 {
                continue;
            }
            let Some(at) = crate::gate_place::vent(b.brep, &tris, p, p + gd, side) else {
                continue;
            };
            let at = add(sc(at), *o);
            let (n, side) = (i + 1, side.label());
            let end = at[k] + out[k] * vl;
            let land = tr!("make.piece.vent.side.land", n = n, side = side);
            let relief = tr!("make.piece.vent.side.relief", n = n, side = side);
            let from = at[k] - out[k] * 0.5;
            cuts.push(vent(land, k, from, end, at[1 - k], vw, p, vent_c));
            reliefs.push((relief, k, out[k], end, at[1 - k], p));
            cavity_vents += 1;
        }
    }
    if cavity_vents == 0 {
        return Err(t("make.no_surface").into());
    }
    for (i, s) in segs.iter().enumerate() {
        let u = [0, 1].map(|k| (s.b[k] - s.a[k]) / s.len().max(1e-9));
        let dir = if u[0] < -1e-6 { -1.0 } else { 1.0 };
        // From a quarter diameter inside the runner's end, out along X past its edge.
        let q = [0, 1].map(|k| s.b[k] + u[k] * (s.ext - s.d / 4.0));
        let edge = (s.d / 4.0 / u[0].abs().max(1e-9)).min(s.d / 2.0 / u[1].abs().max(1e-9));
        let end = q[0] + dir * (edge + vl);
        let land = tr!("make.piece.vent.runner.land", n = i + 1);
        let relief = tr!("make.piece.vent.runner.relief", n = i + 1);
        cuts.push(vent(land, 0, q[0], end, q[1], vw, st.plane, vent_r));
        reliefs.push((relief, 0, dir, end, q[1], st.plane));
    }

    // The block: the side wall round each cavity, steel round the feed system.
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for k in 0..2 {
        for o in &offsets {
            lo[k] = lo[k].min(clo[k] + o[k] - w);
            hi[k] = hi[k].max(chi[k] + o[k] + w);
        }
        for c in &cuts {
            let (a, z) = c.shape.bounds();
            lo[k] = lo[k].min(a[k] - steel);
            hi[k] = hi[k].max(z[k] + steel);
        }
    }
    let (bmin, bmax) = (r4v([lo[0], lo[1], st.z_b]), r4v([hi[0], hi[1], z_t]));
    for (name, k, dir, from, at, z) in reliefs {
        let to = if dir > 0.0 {
            bmax[k] + 1.0
        } else {
            bmin[k] - 1.0
        };
        cuts.push(vent(name, k, from, to, at, vw, z, relief));
    }

    let mut notes = Vec::new();
    let pins = make_feed::ejectors(rules, b.brep, p)?;
    if pins.is_empty() {
        notes.push(t("make.no_pin").into());
    }
    for (i, o) in offsets.iter().enumerate() {
        for pin in &pins {
            let at = add(sc(pin.at), *o);
            cuts.push(cut(
                tr!("make.piece.pin.cavity", face = pin.face, n = i + 1),
                "MOLD-EJECT",
                Shape::Cylinder {
                    base: r4v(at),
                    axis: zc,
                    radius: r4(pin.diameter / 2.0),
                    height: r4(z_t + 1.0 - at[2]),
                },
            ));
        }
    }
    // The two dowels go through all three plates: the floating plate rides on them.
    let dowel_mm = b.dowel_mm;
    for (x, y) in [
        (bmax[0] - dowel_mm, bmax[1] - dowel_mm),
        (bmin[0] + 2.0 * dowel_mm, bmin[1] + dowel_mm),
    ] {
        cuts.push(cut(
            t("make.piece.dowel").into(),
            "MOLD-ALIGN",
            Shape::Cylinder {
                base: r4v([x, y, st.z_b - 1.0]),
                axis: zc,
                radius: r4(dowel_mm / 2.0),
                height: r4(z_t - st.z_b + 2.0),
            },
        ));
    }
    for o in &offsets {
        crate::make_checks::dowels_clear(&cuts, (add(clo, *o), add(chi, *o)))?;
    }

    let clear = rules.limit("MOLD-GATE-PIN", "stroke_clear_mm")?;
    let tip = g[2] - drop.land;
    let three = ThreePlate {
        runner_plane: st.plane,
        sprue_plate_mm: r4(st.plane - st.z_b),
        floating_plate_mm: r4(p - st.plane),
        moving_plate_mm: r4(z_t - p),
        parting_stroke_mm: r4(chi[2] - clo[2] + clear),
        runner_stroke_mm: r4(tip - (st.z_b + b.sprue.seat.depth()) + clear),
        gate_place: place,
        gates,
    };
    let sizes = GateSizes::Pin {
        orifice: drop.orifice,
        land: drop.land,
        drop_taper_per_side_deg: drop.taper_deg,
        drop_length: tip - st.plane,
        drop_foot: 2.0 * foot,
    };
    let flow = segs.first().map_or(0.0, Seg::len);
    notes.extend(words(&three, &drop, &st, flow));

    // MOLD-CLAMP: the melt on the runner plane and the melt in the cavities push on different
    // planes of one stack, so the clamp holds the larger of the two areas, not their sum.
    let area = |c: &&Cut| c.rule == "MOLD-RUNNER";
    let runner_area: f64 = cuts.iter().filter(area).map(|c| c.shape.shadow_z()).sum();
    let part_area = crate::mesh::projected_area(&tris, b.s.check.pull)? * f64::from(n);
    let feed_volume_mm3 = cuts
        .iter()
        .filter(|c| ["MOLD-SPRUE", "MOLD-RUNNER", "MOLD-GATE-PIN"].contains(&c.rule.as_str()))
        .map(|c| c.shape.volume())
        .sum();
    let job = Job {
        process: b.s.process.clone(),
        material: b.check.material.clone(),
        machine: b.s.machine.clone(),
        pull: b.s.check.pull,
        cavities: n,
        feed: Feed {
            volume_mm3: feed_volume_mm3,
            projected_mm2: (runner_area - part_area).max(0.0),
        },
        block_mm: Some([bmax[0] - bmin[0], bmax[1] - bmin[1], bmax[2] - bmin[2]]),
        flow: Some(Flow {
            gate: three.gate_place.at,
            wall_mm: b.wall,
            measured: b.s.check.measured_ratio,
        }),
    };
    let fitted = fit::check(&tris, &job, &b.t)?;
    // Without the ways inside the part, the weld lines come from straight lines from the gate.
    if fitted.melt.is_none() {
        notes.extend(crate::make_three_parts::weld_notes(&b, &three));
    }
    if n != 1
        && let Some(why) = fit::refusal(&fitted)
    {
        return Err(tr!(
            "make.three_plate.no_fit",
            n = n,
            machine = b.s.machine,
            why = why
        ));
    }
    let centre = make_runner::area_centre(&tris).ok_or(t("make.no_area"))?;
    let centre = sc([centre[0], centre[1], p]);
    let layout = (n != 1).then(|| make_runner::Layout {
        cavities: n,
        kind: if n == 2 { "in-line" } else { "X" }.into(),
        // The moves are symmetric, so the mean of the cavities' centres is the part's own.
        force_centre: [centre[0], centre[1]],
        offsets,
        gate_side: Vec::new(),
        sprue: s_xy,
        runner_mm: vec![st.d],
        flow_mm: segs.iter().map(Seg::len).collect(),
        gap_mm: w0,
    });
    let mut plan = Plan {
        part: crate::make_checks::file_name(b.file),
        part_body: b.s.part_body.clone(),
        process: b.s.process.clone(),
        mold_material: b.epoxy.as_ref().map(|e| e.0.clone()),
        machine: b.s.machine.clone(),
        material: b.check.material.clone(),
        shrink_pct: b.shrink.1,
        factor: b.k,
        origin: b.origin,
        parting: p,
        block_min: bmin,
        block_max: bmax,
        sprue: b.sprue.clone(),
        runner_mm: st.d,
        runner: None,
        gate: [drop.orifice, drop.orifice, drop.land],
        gate_place: None,
        gate_type: Some(GateKind::Pin),
        gate_sizes: Some(sizes),
        three_plate: Some(three),
        pins,
        dowel_mm,
        cuts,
        feed_volume_mm3,
        notes,
        cast: None,
        layout,
    };
    let mut all = b.check.report.findings.clone();
    all.extend(fitted.findings);
    plan.notes.extend(fitted.notes);
    if let Some((id, _)) = &b.epoxy {
        let shrink = (b.shrink.0, b.shrink.1, b.s.shrink_pct.is_some());
        let (found, notes) = crate::epoxy::limits(&b.t, &job, id, shrink)?;
        all.extend(found);
        plan.notes.extend(notes);
    }
    Ok(Made {
        plan,
        report: Report::new(all),
        check: b.check,
    })
}
