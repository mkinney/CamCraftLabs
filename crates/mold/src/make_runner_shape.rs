//! The runner section of `mold make` (CamCraftLabs#580): full round (cut in both halves, the
//! default), trapezoid or half-round (cut in one chosen half only), each sized for the flow of
//! the full-round runner of MOLD-RUNNER by the hydraulic diameter Dh = 4 A / P.
//! Provenance: our own code. Ranking and shapes: Menges, How to Make Injection Molds, 3rd ed.
//! (Hanser 2001) pp. 151-153, Fig. 5.14; Campo, The Complete Part Design Handbook (Hanser 2006)
//! pp. 646-649, Fig. 10-77; Jones, The Mould Design Guide (Smithers Rapra 2008) pp. 347-352.
//! The hydraulic diameter of a non-round duct is general fluid mechanics (F. M. White, Fluid
//! Mechanics, McGraw-Hill, the chapter on flow in non-circular ducts); using it to match a
//! one-half runner to the round one is our own method, not a rule of the mold books.

use crate::make_plan::{r4, r4v};
use crate::shape::Shape;
use machinability::geom::{V, add, cross, scale, unit};
use serde::Serialize;
use std::f64::consts::PI;

/// Side angle of a trapezoid runner: Menges and Campo give 5-10 deg, Jones 5-15 deg; 7 deg lies
/// in both ranges (the pick of the CamCraftLabs#580 research notes).
pub const TRAPEZOID_SIDE_DEG: f64 = 7.0;

/// The straight foot of a trapezoid runner's cut, mm: the box that the tapered extrude starts
/// from (our own choice; it widens the runner's floor by 2 x 0.1 x tan 7 deg = 0.025 mm).
pub const TRAPEZOID_FOOT_MM: f64 = 0.1;

/// The section of the runner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunnerShape {
    /// Half in each plate (Campo: the best flow; costs a cut in both halves that must match).
    #[default]
    FullRound,
    /// Depth equal to its width on the parting plane (Jones), sides at 7 deg; one half.
    Trapezoid,
    /// The worst pressure loss per volume (Campo Fig. 10-77); Jones: avoid. One half.
    HalfRound,
}

/// The half that a one-half runner is cut in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Half {
    /// The sprue and nozzle side, below the parting plane (-Z).
    Fixed,
    /// The ejector side, above the parting plane (+Z), which opens along the pull.
    Moving,
}

impl Half {
    /// +1 above the parting plane, -1 below it.
    pub fn sign(self) -> f64 {
        match self {
            Half::Fixed => -1.0,
            Half::Moving => 1.0,
        }
    }
}

/// The runner that `mold make` cuts: its section, and the half of a one-half section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Runner {
    pub shape: RunnerShape,
    pub half: Option<Half>,
}

impl Runner {
    /// Reads `--runner` and `--runner-half`. A trapezoid or half-round runner needs its half; a
    /// full-round runner is in both halves and takes none.
    pub fn parse(shape: Option<&str>, half: Option<&str>) -> Result<Runner, String> {
        let shape = match shape.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None | Some("full-round") => RunnerShape::FullRound,
            Some("trapezoid") => RunnerShape::Trapezoid,
            Some("half-round") => RunnerShape::HalfRound,
            Some(other) => {
                return Err(format!(
                    "--runner {other}: use full-round, trapezoid or half-round"
                ));
            }
        };
        let half = match half.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            None => None,
            Some("fixed") => Some(Half::Fixed),
            Some("moving") => Some(Half::Moving),
            Some(other) => return Err(format!("--runner-half {other}: use fixed or moving")),
        };
        Runner::new(shape, half)
    }

    /// The runner, checked: a one-half section has its half, a full-round one has none.
    pub fn new(shape: RunnerShape, half: Option<Half>) -> Result<Runner, String> {
        match (shape, half) {
            (RunnerShape::FullRound, Some(_)) => Err(
                "--runner-half is for a trapezoid or half-round runner: a full-round runner is cut in both halves".into(),
            ),
            (RunnerShape::Trapezoid | RunnerShape::HalfRound, None) => Err(format!(
                "--runner {}: it is cut in one half; give --runner-half fixed|moving",
                name(shape)
            )),
            _ => Ok(Runner { shape, half }),
        }
    }
}

fn name(s: RunnerShape) -> &'static str {
    match s {
        RunnerShape::FullRound => "full-round",
        RunnerShape::Trapezoid => "trapezoid",
        RunnerShape::HalfRound => "half-round",
    }
}

/// A one-half runner section as cut, mm: sized so that its hydraulic diameter is the full-round
/// runner's diameter (`round_mm`, MOLD-RUNNER).
#[derive(Debug, Clone, Serialize)]
pub struct RunnerSection {
    pub shape: RunnerShape,
    pub half: Half,
    pub round_mm: f64,
    /// Width on the parting plane.
    pub width_mm: f64,
    /// Depth into the half, square to the parting plane.
    pub depth_mm: f64,
    /// Width of the trapezoid's floor (the ideal section, without the 0.1 mm foot).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side_deg: Option<f64>,
    pub area_mm2: f64,
    /// Wetted perimeter of the closed channel (the other half's face closes it).
    pub perimeter_mm: f64,
    /// 4 A / P; equal to `round_mm`.
    pub hydraulic_mm: f64,
}

/// The one-half section for a round runner of diameter `d` (None for full round).
pub fn section(r: &Runner, d: f64) -> Result<Option<RunnerSection>, String> {
    if !(d.is_finite() && d > 0.0) {
        return Err(format!("mold make: runner diameter {d} mm is not above 0"));
    }
    let half = match (r.shape, r.half) {
        (RunnerShape::FullRound, _) => return Ok(None),
        (_, Some(h)) => h,
        (s, None) => return Runner::new(s, None).map(|_| None),
    };
    let (width, depth, floor, side, area, perim) = match r.shape {
        RunnerShape::Trapezoid => {
            // Depth = width W (Jones), floor b = W - 2 W tan a; A = W^2 (1 - tan a),
            // P = W + b + 2 W / cos a, so Dh = 2 W (1 - tan a) / (1 - tan a + 1 / cos a).
            let a = TRAPEZOID_SIDE_DEG.to_radians();
            let (t, c) = (a.tan(), a.cos());
            let w = d * (1.0 - t + 1.0 / c) / (2.0 * (1.0 - t));
            let b = w * (1.0 - 2.0 * t);
            let area = w * (w + b) / 2.0;
            (
                w,
                w,
                Some(b),
                Some(TRAPEZOID_SIDE_DEG),
                area,
                w + b + 2.0 * w / c,
            )
        }
        // Radius R: A = pi R^2 / 2, P = pi R + 2 R, so Dh = 2 pi R / (pi + 2).
        _ => {
            let rad = d * (PI + 2.0) / (2.0 * PI);
            (
                2.0 * rad,
                rad,
                None,
                None,
                PI * rad * rad / 2.0,
                (PI + 2.0) * rad,
            )
        }
    };
    Ok(Some(RunnerSection {
        shape: r.shape,
        half,
        round_mm: d,
        width_mm: width,
        depth_mm: depth,
        floor_mm: floor,
        side_deg: side,
        area_mm2: area,
        perimeter_mm: perim,
        hydraulic_mm: 4.0 * area / perim,
    }))
}

/// The runner and cold-slug well from `x0` to `x1` along X at `y`, on the parting plane `p`.
pub fn cut(
    sec: Option<&RunnerSection>,
    d: f64,
    x0: f64,
    x1: f64,
    y: f64,
    p: f64,
) -> Result<Shape, String> {
    let x_axis = [1.0, 0.0, 0.0];
    let Some(s) = sec else {
        return Ok(Shape::Cylinder {
            base: r4v([x0, y, p]),
            axis: x_axis,
            radius: r4(d / 2.0),
            height: r4(x1 - x0),
        });
    };
    let sign = s.half.sign();
    match s.shape {
        RunnerShape::Trapezoid => {
            // The floor box, then each side drafted out to the full width on the parting plane;
            // the ends slope at the same angle, so the runner is full length on the plane.
            let (h, f) = (s.depth_mm, TRAPEZOID_FOOT_MM);
            let g = 2.0 * (h - f) * TRAPEZOID_SIDE_DEG.to_radians().tan();
            let size = [x1 - x0 - g, s.width_mm - g];
            if size[0] <= 0.0 {
                return Err(format!(
                    "mold make: the runner ({:.2} mm) is too short for a trapezoid {:.2} mm deep",
                    x1 - x0,
                    h
                ));
            }
            Ok(Shape::TaperedBox {
                base: r4v([(x0 + x1) / 2.0, y, p + sign * h]),
                axis: [0.0, 0.0, -sign],
                size: size.map(r4),
                flat: f,
                taper_deg: TRAPEZOID_SIDE_DEG,
                length: r4(h),
            })
        }
        _ => Ok(Shape::HalfCylinder {
            base: r4v([x0, y, p]),
            axis: x_axis,
            radius: r4(s.width_mm / 2.0),
            height: r4(x1 - x0),
            side: [0.0, 0.0, sign],
        }),
    }
}

/// What the plan says of a one-half runner.
pub fn notes(sec: &RunnerSection) -> Vec<String> {
    let half = match sec.half {
        Half::Fixed => "the fixed half (the sprue side)",
        Half::Moving => "the moving half",
    };
    let mut out = vec![format!(
        "MOLD-RUNNER: a {} runner {:.2} mm wide and {:.2} mm deep, cut in {half} only, sized so that its hydraulic diameter 4A/P ({:.2} mm) is the {:.2} mm of the full-round runner (our own method). One half is one machining set-up instead of two matched ones (Menges pp. 97-98).",
        name(sec.shape),
        sec.width_mm,
        sec.depth_mm,
        sec.hydraulic_mm,
        sec.round_mm
    )];
    if sec.shape == RunnerShape::HalfRound {
        out.push("MOLD-RUNNER: a half-round runner has the most pressure loss for its volume (Campo Fig. 10-77) and Jones advises against it; use it only when the mold leaves no other choice.".into());
    }
    if sec.half == Half::Fixed {
        out.push("MOLD-RUNNER: Menges (Fig. 5.14) cuts a one-half runner in the moving half, where the ejectors push it out; in the fixed half the ejector under the cold-slug well does not reach it.".into());
    }
    out
}

/// The triangles of a half cylinder or a tapered box for the page picture (None for any other
/// solid): rings of points along the solid, joined side to side, with a fan on each end.
pub fn triangles(shape: &Shape) -> Option<Vec<[V; 3]>> {
    let rings: Vec<Vec<V>> = match *shape {
        Shape::HalfCylinder {
            base,
            axis,
            radius,
            height,
            side,
        } => {
            let v = unit(cross(axis, side));
            let n = 16;
            let ring: Vec<V> = (0..=n)
                .map(|i| {
                    let t = PI * i as f64 / n as f64;
                    add(
                        base,
                        add(scale(v, radius * t.cos()), scale(side, radius * t.sin())),
                    )
                })
                .collect();
            let top = ring.iter().map(|q| add(*q, scale(axis, height))).collect();
            vec![ring, top]
        }
        Shape::TaperedBox {
            base,
            axis,
            size,
            flat,
            taper_deg,
            length,
        } => {
            let rect = |c: V, a: f64, b: f64| -> Vec<V> {
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .map(|(i, j)| add(c, [i * a / 2.0, j * b / 2.0, 0.0]))
                    .collect()
            };
            let g = 2.0 * (length - flat).max(0.0) * taper_deg.to_radians().tan();
            let at = |t: f64| add(base, scale(axis, t));
            vec![
                rect(base, size[0], size[1]),
                rect(at(flat.min(length)), size[0], size[1]),
                rect(at(length), size[0] + g, size[1] + g),
            ]
        }
        _ => return None,
    };
    let mut out = Vec::new();
    for w in rings.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            out.extend([[a[i], a[j], b[j]], [a[i], b[j], b[i]]]);
        }
    }
    for ring in [rings.first(), rings.last()].into_iter().flatten() {
        out.extend((1..ring.len().saturating_sub(1)).map(|i| [ring[0], ring[i], ring[i + 1]]));
    }
    Some(out)
}

/// The size of a half cylinder or a tapered box in words, mm (None for any other solid).
pub fn size(shape: &Shape) -> Option<String> {
    match *shape {
        Shape::HalfCylinder { radius, height, .. } => Some(format!(
            "half-round dia. {:.2}, length {:.2}",
            2.0 * radius,
            height
        )),
        Shape::TaperedBox {
            size,
            flat,
            taper_deg,
            length,
            ..
        } => {
            let g = 2.0 * (length - flat).max(0.0) * taper_deg.to_radians().tan();
            Some(format!(
                "trapezoid {:.2} to {:.2} wide, {:.2} deep, length {:.2}",
                size[1],
                size[1] + g,
                length,
                size[0] + g
            ))
        }
        _ => None,
    }
}
