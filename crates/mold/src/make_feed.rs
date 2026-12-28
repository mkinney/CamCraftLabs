//! The sizes of the mold pieces of `mold make` (CamCraftLabs#234): sprue and nozzle seat for the
//! machine, runner, gate, vents, ejector pins and dowels. Every number is read from
//! data/mold/rules.json (`limits` of MOLD-SPRUE, MOLD-RUNNER, MOLD-COLD-SLUG, MOLD-GATE,
//! MOLD-VENT, MOLD-EJECT, MOLD-ALIGN, MOLD-BLOCK), materials.json or machines.json, each with its
//! source and page; the few layout choices that no source gives are named where they are made.
//! Provenance: our own code; the numbers are from docs/decisions/226-mold-research.md section 2.2
//! and docs/decisions/234-mold-make.md.

use crate::catalog::{f1, t, tr};
use crate::data::{Row, Table};
use crate::fit::{MM_PER_IN, known, mm};
use crate::make_plan::{Cut, r4, r4v};
use crate::rules::Rules;
use crate::shape::Shape;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use serde::Serialize;

/// How the machine's nozzle meets the mold.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Seat {
    /// A spherical seat for a ball-nosed nozzle: seat radius and depth, mm.
    Ball { radius: f64, depth: f64 },
    /// A conical countersink: half of its included angle and its depth, mm.
    Countersink { half_angle_deg: f64, depth: f64 },
    /// No seat: the nozzle tip enters the sprue hole.
    None,
}

impl Seat {
    pub fn depth(&self) -> f64 {
        match *self {
            Seat::Ball { depth, .. } | Seat::Countersink { depth, .. } => depth,
            Seat::None => 0.0,
        }
    }

    /// The seat's radius where it meets the outer face of the fixed half, for a sprue entry
    /// of radius `entry`.
    pub fn face_radius(&self, entry: f64) -> f64 {
        match *self {
            Seat::Ball { radius, depth } => (2.0 * radius * depth - depth * depth).max(0.0).sqrt(),
            Seat::Countersink {
                half_angle_deg,
                depth,
            } => entry + depth * half_angle_deg.to_radians().tan(),
            Seat::None => entry,
        }
    }
}

/// The sprue: entry diameter at the nozzle, taper per side and the seat.
#[derive(Debug, Clone, Serialize)]
pub struct Sprue {
    pub entry_mm: f64,
    pub taper_per_side_deg: f64,
    pub seat: Seat,
}

fn inch_min(v: &crate::data::Value) -> Option<f64> {
    let x = v.min.or(v.max)?;
    (v.unit.as_deref() == Some("in")).then_some(x * MM_PER_IN)
}

/// Why a machine's data gives no nozzle seat, and which of its sizes is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatLack {
    /// The radius of the nozzle is there, but not the depth of its seat.
    NoDepth,
    /// No seat of any kind: no ball seat, no countersink, and no plain `seat_none`.
    None,
}

/// The nozzle seat of `machine`, from its maker's data alone and never guessed: a ball seat from
/// `nozzle_radius` with `seat_depth`, a countersink from `seat_angle` with `sprue_seat`, or the
/// plain `seat_none` where the nozzle tip enters the sprue hole. [`SeatLack`] says which size is
/// missing when there is no seat.
pub fn seat_of(machine: &Row) -> Result<Seat, SeatLack> {
    if let Some(r) = known(machine, "nozzle_radius").and_then(mm) {
        let depth = known(machine, "seat_depth")
            .and_then(inch_min)
            .ok_or(SeatLack::NoDepth)?;
        Ok(Seat::Ball { radius: r, depth })
    } else if let (Some(a), Some(d)) = (
        known(machine, "seat_angle").and_then(|v| v.max),
        known(machine, "sprue_seat").and_then(inch_min),
    ) {
        Ok(Seat::Countersink {
            half_angle_deg: a / 2.0,
            depth: d,
        })
    } else if known(machine, "seat_none").is_some() {
        Ok(Seat::None)
    } else {
        Err(SeatLack::None)
    }
}

/// True when the machine's data gives a nozzle seat of any kind (never guessed).
pub fn has_seat(machine: &Row) -> bool {
    seat_of(machine).is_ok()
}

/// The names of the machines of `machs` whose data gives a nozzle seat, in the table's order.
pub fn seated(machs: &Table) -> Vec<String> {
    machs
        .rows
        .iter()
        .filter(|(_, r)| r.kind == "machine" && has_seat(r))
        .map(|(_, r)| r.name.clone())
        .collect()
}

/// The sprue and seat for the machine (MOLD-SPRUE and the machine's own sizes); `seated` are the
/// names of [`seated`], which the refusal names when this machine has no seat.
pub fn sprue(rules: &Rules, machine: &Row, seated: &[String]) -> Result<Sprue, String> {
    let entry_mm = match known(machine, "sprue").and_then(mm) {
        Some(d) => d,
        None => {
            let orifice = known(machine, "orifice")
                .and_then(mm)
                .ok_or_else(|| tr!("make.no_orifice", name = &machine.name))?;
            orifice + rules.limit("MOLD-SPRUE", "entry_over_orifice_mm")?
        }
    };
    let taper_per_side_deg = rules.limit("MOLD-SPRUE", "taper_included_deg")? / 2.0;
    let seat = match seat_of(machine) {
        Ok(Seat::Ball { radius, depth }) => Seat::Ball {
            radius: radius + rules.limit("MOLD-SPRUE", "seat_over_nozzle_mm")?,
            depth,
        },
        Ok(seat) => seat,
        Err(SeatLack::NoDepth) => return Err(tr!("make.no_seat_depth", name = &machine.name)),
        Err(SeatLack::None) => {
            return Err(tr!(
                "make.no_seat",
                name = &machine.name,
                list = &seated.join(", ")
            ));
        }
    };
    Ok(Sprue {
        entry_mm,
        taper_per_side_deg,
        seat,
    })
}

/// The sprue (a tapered hole from the seat up to the parting plane `p`) and the nozzle seat in
/// the fixed half's outer face at `z_b`, on the vertical through `at`.
pub fn sprue_cuts(sprue: &Sprue, at: [f64; 2], z_b: f64, p: f64) -> Vec<Cut> {
    let zc = [0.0, 0.0, 1.0];
    let r_e = sprue.entry_mm / 2.0;
    let z_start = z_b + sprue.seat.depth();
    let cut = |piece: &str, shape: Shape, start: Option<Shape>| Cut {
        piece: piece.into(),
        rule: "MOLD-SPRUE".into(),
        shape,
        start,
    };
    let mut out = vec![cut(
        t("make.piece.sprue"),
        Shape::Frustum {
            base: r4v([at[0], at[1], z_start]),
            axis: zc,
            radius: r4(r_e),
            taper_deg: sprue.taper_per_side_deg,
            length: r4(p - z_start),
        },
        Some(Shape::Cylinder {
            base: r4v([at[0], at[1], z_start - 1.0]),
            axis: zc,
            radius: r4(r_e),
            height: 1.0,
        }),
    )];
    match sprue.seat {
        Seat::Ball { radius, depth } => out.push(cut(
            t("make.piece.seat"),
            Shape::Sphere {
                center: r4v([at[0], at[1], z_b - radius + depth]),
                radius: r4(radius),
            },
            None,
        )),
        Seat::Countersink {
            half_angle_deg,
            depth,
        } => out.push(cut(
            t("make.piece.seat"),
            Shape::Frustum {
                base: r4v([at[0], at[1], z_b + depth]),
                axis: [0.0, 0.0, -1.0],
                radius: r4(r_e),
                taper_deg: half_angle_deg,
                length: r4(depth + 1.0),
            },
            Some(Shape::Cylinder {
                base: r4v([at[0], at[1], z_b + depth]),
                axis: zc,
                radius: r4(r_e),
                height: 1.0,
            }),
        )),
        Seat::None => {}
    }
    out
}

/// True for the nozzle seat of [`sprue_cuts`], which the projected area of the feed leaves out.
pub fn is_seat(cut: &Cut) -> bool {
    cut.piece == t("make.piece.seat")
}

/// The runner diameter in mm for a straight runner of `length_mm` (MOLD-RUNNER, Bryce vol. III
/// Table V-1 p. 97): the table's diameter for the next run length at or above it.
pub fn runner_diameter(rules: &Rules, material: &str, length_mm: f64) -> Result<f64, String> {
    let r = |k: &str| rules.limit("MOLD-RUNNER", k);
    let row = match material {
        "pp" | "hdpe" | "ldpe" => [r("pp_pe_3in")?, r("pp_pe_6in")?, r("pp_pe_10in")?],
        "ps" => [r("ps_3in")?, r("ps_6in")?, r("ps_10in")?],
        "abs" => [r("abs_3in")?, r("abs_6in")?, r("abs_10in")?],
        other => return Err(tr!("make.no_runner", id = other)),
    };
    let run_in = length_mm / MM_PER_IN;
    let d_in = match run_in {
        x if x <= 3.0 => row[0],
        x if x <= 6.0 => row[1],
        x if x <= 10.0 => row[2],
        _ => {
            return Err(tr!("make.runner_long", length = f1(run_in)));
        }
    };
    // The runner is straight from the sprue to the gate: no right-angle turn, so the 20 % per
    // turn of the table is applied zero times.
    let turns = 0;
    Ok(d_in * MM_PER_IN * (1.0 + r("turn_growth")?).powi(turns))
}

/// Gate depth, width and land in mm (MOLD-GATE, Bryce vol. III pp. 107-108). An easy-flowing
/// material (a flow-length ratio of 200 or more in materials.json) takes the thin end of the
/// depth range, a stiff one the thick end.
pub fn gate(rules: &Rules, material: &Row, wall: f64, runner: f64) -> Result<[f64; 3], String> {
    let g = |k: &str| rules.limit("MOLD-GATE", k);
    let easy = known(material, "flow_ratio")
        .and_then(|v| v.max)
        .is_some_and(|f| f >= 200.0);
    let depth = wall
        * if easy {
            g("depth_easy_ratio")?
        } else {
            g("depth_stiff_ratio")?
        };
    let width = runner.clamp(
        g("width_min_depths")? * depth,
        g("width_max_depths")? * depth,
    );
    Ok([depth, width, g("land_mm")?])
}

/// Vent depths at the cavity and at the runner end, in mm, from the material (MOLD-VENT).
pub fn vent_depths(material_id: &str, material: &Row) -> Result<(f64, f64), String> {
    let v = |k: &str| {
        known(material, k)
            .and_then(mm)
            .ok_or_else(|| tr!("make.no_vent", key = k, id = material_id))
    };
    Ok((v("vent_cavity")?, v("vent_runner")?))
}

/// The dowel diameter in mm: the machine's own (Tormach) or the small-mold dowel of MOLD-ALIGN.
pub fn dowel(rules: &Rules, machine: &Row) -> Result<f64, String> {
    Ok(match known(machine, "dowels").and_then(mm) {
        Some(d) => d,
        None => rules.limit("MOLD-ALIGN", "dowel_in")? * MM_PER_IN,
    })
}

/// An ejector pin: a point on a flat face of the part that faces the moving half, in the part's
/// frame, and the pin diameter in mm.
#[derive(Debug, Clone, Serialize)]
pub struct Pin {
    pub at: V,
    pub face: usize,
    pub diameter: f64,
}

/// Steel kept between an ejector pin and the edge of its face, mm. Our own choice (no source
/// here gives one): the pin's hole stays wholly on the face.
const PIN_EDGE_MM: f64 = 0.5;

/// One ejector pin per flat face that faces the moving half (+Z, above the parting plane), at
/// the point of the face farthest from its edges, as large as the face allows within the pin
/// sizes of MOLD-EJECT (Menges p. 426), and only where nothing of the part lies above it.
pub fn ejectors(rules: &Rules, brep: &Brep, parting: f64) -> Result<Vec<Pin>, String> {
    let lo = rules.limit("MOLD-EJECT", "pin_min_mm")?;
    let hi = rules.limit("MOLD-EJECT", "pin_max_mm")?;
    let mesh = Mesh::from_brep(brep);
    let mut pins = Vec::new();
    for f in &brep.faces {
        if f.kind != "plane" || f.normal[2] < 0.999 || f.vertices.is_empty() {
            continue;
        }
        let z = f.vertices.iter().map(|v| v[2]).sum::<f64>() / f.vertices.len() as f64;
        if z <= parting + 1e-6 {
            continue;
        }
        let Some((p, room)) = deepest_point(f) else {
            continue;
        };
        let d = ((2.0 * (room - PIN_EDGE_MM)).min(hi) * 2.0).floor() / 2.0;
        if d < lo || mesh.blocked([p[0], p[1], z + 1e-3], [0.0, 0.0, 1.0]) {
            continue;
        }
        pins.push(Pin {
            at: [p[0], p[1], z],
            face: f.id,
            diameter: d,
        });
    }
    Ok(pins)
}

/// The point of a flat face farthest from the face's edges (a grid over the face, 41 x 41), and
/// that distance (the radius of the largest circle round it that stays on the face).
fn deepest_point(f: &machinability::brep::Face) -> Option<([f64; 2], f64)> {
    let pts: Vec<[f64; 2]> = f.vertices.iter().map(|v| [v[0], v[1]]).collect();
    let tris: Vec<[[f64; 2]; 3]> = f
        .triangles
        .iter()
        .filter_map(|t| Some([*pts.get(t[0])?, *pts.get(t[1])?, *pts.get(t[2])?]))
        .collect();
    // Boundary edges: the triangle edges that only one triangle of the face uses.
    let mut edges: Vec<([usize; 2], usize)> = Vec::new();
    for t in &f.triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let k = [a.min(b), a.max(b)];
            match edges.iter_mut().find(|(e, _)| *e == k) {
                Some(e) => e.1 += 1,
                None => edges.push((k, 1)),
            }
        }
    }
    let bounds: Vec<[[f64; 2]; 2]> = edges
        .iter()
        .filter(|(_, n)| *n == 1)
        .filter_map(|(e, _)| Some([*pts.get(e[0])?, *pts.get(e[1])?]))
        .collect();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in &pts {
        (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
    }
    let mut best: Option<([f64; 2], f64)> = None;
    let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let off = |p: [f64; 2]| (p[0] - mid[0]).hypot(p[1] - mid[1]);
    const N: usize = 40;
    for i in 0..=N {
        for j in 0..=N {
            let p = [
                x0 + (x1 - x0) * i as f64 / N as f64,
                y0 + (y1 - y0) * j as f64 / N as f64,
            ];
            if !tris.iter().any(|t| in_tri(p, t)) {
                continue;
            }
            let d = bounds
                .iter()
                .map(|e| seg_dist(p, e[0], e[1]))
                .fold(f64::MAX, f64::min);
            // Of equally deep points, the one nearest the middle of the face.
            if best.is_none_or(|(q, b)| d > b + 1e-6 || (d > b - 1e-6 && off(p) < off(q))) {
                best = Some((p, d));
            }
        }
    }
    best
}

pub(crate) fn in_tri(p: [f64; 2], t: &[[f64; 2]; 3]) -> bool {
    let s =
        |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let (d0, d1, d2) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
    let neg = d0 < -1e-12 || d1 < -1e-12 || d2 < -1e-12;
    let pos = d0 > 1e-12 || d1 > 1e-12 || d2 > 1e-12;
    !(neg && pos)
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((p[0] - a[0] - t * dx).powi(2) + (p[1] - a[1] - t * dy).powi(2)).sqrt()
}
