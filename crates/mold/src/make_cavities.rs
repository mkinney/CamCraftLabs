//! `mold make --cavities 2|4` (CamCraftLabs#579): the two-plate mold of `make` with two or four
//! cavities on the naturally balanced runner of `make_runner`. Each cavity gets its edge gate,
//! its vent on the far side and its ejector pins; each junction of the runner gets a cold-slug
//! well one runner diameter long with an ejector under it (MOLD-COLD-SLUG, Jones p. 349); the
//! block holds the layout plus the side wall of MOLD-BLOCK round each cavity (about 1 in of metal
//! on the Morgan press, mHUB). Shot and clamp count every cavity and the whole runner (`fit`),
//! and a layout whose shot, clamp or block does not fit the machine is refused with the reason.
//! Provenance: our own code; the rules and our own picks are in
//! docs/decisions/579-multi-cavity.md.

use crate::check::Check;
use crate::fit::{self, Feed, Flow, Job, Tables};
use crate::make_feed::{self, Sprue};
use crate::make_plan::{Cut, Made, MakeSettings, Plan, r4, r4v};
use crate::make_runner::{self, P, Room, Seg};
use crate::shape::Shape;
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{V, add, scale, sub};

/// A cavity count that `mold make` plans: 1, 2 or 4; more than one only for an injection mold
/// (also cast in epoxy).
pub fn valid(n: u32, process: &str) -> Result<(), String> {
    if ![1, 2, 4].contains(&n) {
        return Err(format!(
            "mold make: {n} cavities: use 1, 2 or 4 (an even count fills a balanced runner)"
        ));
    }
    if n != 1 && process != "injection" && process != crate::epoxy::PROCESS {
        return Err(format!(
            "mold make: several cavities are for an injection mold, not {process}"
        ));
    }
    Ok(())
}

/// Several cavities keep their own gates (each on its side facing the sprue, CamCraftLabs#579):
/// a gate or a cosmetic face from the user (CamCraftLabs#578) has no place there and is refused. A pin
/// gate (CamCraftLabs#608) is at the same place under each cavity, so it takes them.
pub fn gate_choice_fits(s: &MakeSettings) -> Result<(), String> {
    let pin = s.gate == crate::make_gate::GateKind::Pin;
    if s.cavities != 1 && !pin && (s.gate_at.is_some() || !s.cosmetic_faces.is_empty()) {
        return Err("mold make: --gate-at and --cosmetic are for one cavity; a mold with several cavities gates each cavity on its side that faces the sprue".into());
    }
    Ok(())
}

/// What `make` has sized before the cavities are laid out.
pub struct Base<'a> {
    pub file: &'a str,
    pub brep: &'a Brep,
    pub s: &'a MakeSettings,
    pub check: Check,
    pub t: Tables,
    pub epoxy: Option<(String, f64)>,
    /// The plastic's own shrinkage (None without a source) and the shrinkage used, per cent.
    pub shrink: (Option<f64>, f64),
    pub wall: f64,
    pub k: f64,
    pub origin: V,
    /// The part's box after the shrinkage.
    pub bbox: (V, V),
    /// The side wall of MOLD-BLOCK, and the same with room for the dowels.
    pub walls: (f64, f64),
    pub dowel_mm: f64,
    pub sprue: Sprue,
    /// The block's bottom and top, the sprue's radius at the parting plane and its largest.
    pub z: (f64, f64, f64, f64),
}

fn xy(v: V) -> P {
    [v[0], v[1]]
}

pub(crate) fn cut(piece: String, rule: &str, shape: Shape) -> Cut {
    Cut {
        piece,
        rule: rule.into(),
        shape,
        start: None,
    }
}

/// A runner piece as a full-round cylinder on the parting plane `p`.
pub(crate) fn runner(s: &Seg, p: f64) -> Cut {
    let l = s.len().max(1e-9);
    let axis = [(s.b[0] - s.a[0]) / l, (s.b[1] - s.a[1]) / l, 0.0];
    let shape = Shape::Cylinder {
        base: r4v([s.a[0], s.a[1], p]),
        axis: r4v(axis),
        radius: r4(s.d / 2.0),
        height: r4(l + s.ext),
    };
    cut(s.piece.clone(), "MOLD-RUNNER", shape)
}

/// A box on the parting plane from x0 to x1 (either order) across `y` +- `w`/2, `depth` deep.
fn flat(piece: String, rule: &str, x: (f64, f64), y: f64, w: f64, depth: f64, p: f64) -> Cut {
    let shape = Shape::Box {
        min: r4v([x.0.min(x.1), y - w / 2.0, p]),
        max: r4v([x.0.max(x.1), y + w / 2.0, p + depth]),
    };
    cut(piece, rule, shape)
}

/// The mold with `b.s.cavities` (2 or 4) cavities.
pub fn make(b: Base) -> Result<Made, String> {
    let n = b.s.cavities;
    let rules = &b.t.rules;
    let p = b.check.parting;
    let ((clo, chi), (w0, w), (z_b, z_t, r_foot, r_max)) = (b.bbox, b.walls, b.z);
    let mat =
        b.t.materials
            .rows
            .get(&b.check.material)
            .ok_or(format!("mold make: no material {}", b.check.material))?;
    let sc = |q: V| add(b.origin, scale(sub(q, b.origin), b.k));
    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let ratio = rules.limit("MOLD-COLD-SLUG", "length_runner_diameters")?;
    let [gd0, _, land] = make_feed::gate(rules, mat, b.wall, 1.0)?;
    let part_tris = crate::make_checks::tris(b.brep);
    let none = || "mold make: the part has no surface at the parting plane".to_string();
    let edge = |sign: f64| {
        crate::make_checks::edge_point(b.brep, &part_tris, p, p + gd0, sign).ok_or_else(none)
    };
    let (at_minus, at_plus) = (edge(-1.0)?, edge(1.0)?);
    let levels = if n == 4 { 2 } else { 1 };
    let r = |key: &str| rules.limit("MOLD-RUNNER", key);
    let d = make_runner::diameters(b.wall, r("last_over_wall_mm")?, r("last_min_mm")?, levels)?;
    let d1 = d.first().copied().ok_or("mold make: no runner size")?;
    let gate = make_feed::gate(rules, mat, b.wall, d1)?;
    let [gd, gw, _] = gate;
    let centre = make_runner::area_centre(&part_tris)
        .ok_or("mold make: the part has no area on the parting plane")?;
    let room = Room {
        lo: xy(clo),
        hi: xy(chi),
        centre: xy(sc([centre[0], centre[1], p])),
        gate_minus: xy(sc(at_minus)),
        gate_plus: xy(sc(at_plus)),
        land,
        steel,
        gap: w0,
        sprue_r: r_max,
        d: d.clone(),
        well: ratio,
    };
    let tree = make_runner::tree(n, &room)?;
    let lay = &tree.layout;
    let zc = [0.0, 0.0, 1.0];
    let s_xy = lay.sprue;
    let mut cuts = make_feed::sprue_cuts(&b.sprue, s_xy, z_b, p);
    // The sprue's cold slug is caught in a well opposite the sprue, in the moving half.
    let sprue_well = (2.0 * r_foot, 2.0 * r_foot * ratio);
    cuts.push(cut(
        "Cold-slug well over the sprue".into(),
        "MOLD-RUNNER",
        Shape::Cylinder {
            base: r4v([s_xy[0], s_xy[1], p]),
            axis: zc,
            radius: r4(r_foot),
            height: r4(sprue_well.1),
        },
    ));
    cuts.extend(tree.segs.iter().chain(&tree.wells).map(|s| runner(s, p)));
    let (vent_c, vent_r) = make_feed::vent_depths(&b.check.material, mat)?;
    let vl = rules.limit("MOLD-VENT", "land_mm")?;
    let vw = rules.limit("MOLD-VENT", "width_mm")?;
    let relief = rules.limit("MOLD-VENT", "relief_mm")?;
    // Each cavity: its gate on the side that faces the runner, its vent on the far side.
    let mut reliefs = Vec::new();
    for (i, ((o, side), end)) in lay
        .offsets
        .iter()
        .zip(&lay.gate_side)
        .zip(&tree.ends)
        .enumerate()
    {
        let (g, v) = if *side < 0.0 {
            (sc(at_minus), sc(at_plus))
        } else {
            (sc(at_plus), sc(at_minus))
        };
        let (g, v) = (add(g, *o), add(v, *o));
        let x = (end[0] + side * d1 / 2.0, g[0] - side * 0.5);
        cuts.push(flat(
            format!("Gate {}", i + 1),
            "MOLD-GATE",
            x,
            g[1],
            gw,
            gd,
            p,
        ));
        let x = (v[0] + side * 0.5, v[0] - side * vl);
        let piece = format!("Cavity {} vent land", i + 1);
        cuts.push(flat(piece, "MOLD-VENT", x, v[1], vw, vent_c, p));
        reliefs.push((
            format!("Cavity {} vent relief", i + 1),
            v[0] - side * vl,
            -side,
            v[1],
        ));
    }
    for s in &tree.wells {
        let dir = (s.b[0] - s.a[0]).signum();
        let x = (s.b[0] - dir * s.d / 4.0, s.b[0] + dir * vl);
        cuts.push(flat(
            "Runner vent land".into(),
            "MOLD-VENT",
            x,
            s.b[1],
            vw,
            vent_r,
            p,
        ));
        reliefs.push(("Runner vent relief".into(), s.b[0] + dir * vl, dir, s.b[1]));
    }
    // The block: the side wall round each cavity, steel round the feed system.
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    let mut grow = |a: P, z: P| {
        lo = [lo[0].min(a[0]), lo[1].min(a[1])];
        hi = [hi[0].max(z[0]), hi[1].max(z[1])];
    };
    for o in &lay.offsets {
        grow(
            [clo[0] + o[0] - w, clo[1] + o[1] - w],
            [chi[0] + o[0] + w, chi[1] + o[1] + w],
        );
    }
    for c in &cuts {
        let (a, z) = c.shape.bounds();
        grow([a[0] - steel, a[1] - steel], [z[0] + steel, z[1] + steel]);
    }
    let (bmin, bmax) = (r4v([lo[0], lo[1], z_b]), r4v([hi[0], hi[1], z_t]));
    for (piece, x0, dir, y) in reliefs {
        let x1 = if dir > 0.0 {
            bmax[0] + 1.0
        } else {
            bmin[0] - 1.0
        };
        cuts.push(flat(piece, "MOLD-VENT", (x0, x1), y, vw, relief, p));
    }
    let pins = make_feed::ejectors(rules, b.brep, p)?;
    let mut notes = Vec::new();
    if pins.is_empty() {
        notes.push("MOLD-EJECT: no flat face of the part that faces the moving half has room for a pin of the smallest size; the parts are taken out by hand".into());
    }
    for (i, o) in lay.offsets.iter().enumerate() {
        for pin in &pins {
            let at = add(sc(pin.at), *o);
            cuts.push(cut(
                format!("Ejector pin on F{}, cavity {}", pin.face, i + 1),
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
    // An ejector under each cold-slug well, as large as the well allows (MOLD-COLD-SLUG).
    let pin_min = rules.limit("MOLD-EJECT", "pin_min_mm")?;
    let mid = |s: &Seg| [(s.a[0] + s.b[0]) / 2.0, (s.a[1] + s.b[1]) / 2.0];
    let wells =
        std::iter::once((s_xy, sprue_well.0)).chain(tree.wells.iter().map(|s| (mid(s), s.d)));
    for (at, dia) in wells {
        let pin = (dia * 2.0).floor() / 2.0;
        if pin >= pin_min {
            cuts.push(cut(
                "Ejector pin under a cold-slug well".into(),
                "MOLD-COLD-SLUG",
                Shape::Cylinder {
                    base: r4v([at[0], at[1], p]),
                    axis: zc,
                    radius: r4(pin / 2.0),
                    height: r4(z_t + 1.0 - p),
                },
            ));
        }
    }
    let dowel_mm = b.dowel_mm;
    for (x, y) in [
        (bmax[0] - dowel_mm, bmax[1] - dowel_mm),
        (bmin[0] + 2.0 * dowel_mm, bmin[1] + dowel_mm),
    ] {
        cuts.push(cut(
            "Dowel hole".into(),
            "MOLD-ALIGN",
            Shape::Cylinder {
                base: r4v([x, y, z_b - 1.0]),
                axis: zc,
                radius: r4(dowel_mm / 2.0),
                height: r4(z_t - z_b + 2.0),
            },
        ));
    }
    for o in &lay.offsets {
        crate::make_checks::dowels_clear(&cuts, (add(clo, *o), add(chi, *o)))?;
    }
    notes.extend(make_runner::notes(lay, b.wall, r_foot, b.sprue.entry_mm));
    let feed: Vec<&Cut> = cuts
        .iter()
        .filter(|c| ["MOLD-SPRUE", "MOLD-RUNNER", "MOLD-GATE"].contains(&c.rule.as_str()))
        .collect();
    let feed_volume_mm3 = feed.iter().map(|c| c.shape.volume()).sum();
    let feed_area: f64 = feed
        .iter()
        .filter(|c| c.piece != "Nozzle seat")
        .map(|c| c.shape.shadow_z())
        .sum();
    // MOLD-FLOW for the cavity whose gate gives the longer path.
    let reach = |g: V| {
        part_tris
            .iter()
            .flatten()
            .map(|q| machinability::geom::len(sub(*q, g)))
            .fold(0.0, f64::max)
    };
    let flow_gate = if reach(at_plus) > reach(at_minus) {
        at_plus
    } else {
        at_minus
    };
    let job = Job {
        process: b.s.process.clone(),
        material: b.check.material.clone(),
        machine: b.s.machine.clone(),
        pull: b.s.check.pull,
        cavities: n,
        feed: Feed {
            volume_mm3: feed_volume_mm3,
            projected_mm2: feed_area,
        },
        block_mm: Some([bmax[0] - bmin[0], bmax[1] - bmin[1], bmax[2] - bmin[2]]),
        flow: Some(Flow {
            gate: flow_gate,
            wall_mm: b.wall,
        }),
    };
    let fitted = fit::check(&part_tris, &job, &b.t)?;
    if let Some(why) = fit::refusal(&fitted) {
        return Err(format!(
            "mold make: the {n}-cavity layout does not fit the {}: {why}; use fewer cavities",
            b.s.machine
        ));
    }
    let part = std::path::Path::new(b.file)
        .file_name()
        .map_or_else(|| b.file.to_string(), |f| f.to_string_lossy().into_owned());
    let mut plan = Plan {
        part,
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
        runner_mm: d1,
        runner: None,
        gate,
        gate_type: None,
        gate_sizes: None,
        three_plate: None,
        pins,
        dowel_mm,
        cuts,
        feed_volume_mm3,
        notes,
        cast: None,
        gate_place: None,
        layout: Some(tree.layout.clone()),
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
