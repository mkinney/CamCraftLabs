//! Machine geometry and collision: simple axis-aligned solids checked against one
//! tool and holder envelope. Provenance: our own model and the machine file's sources;
//! no control or CAM product's geometry code is used.

use std::f64::consts::PI;

use findings::Severity;

use crate::issue::{Issue, Move, Outcome, Run};
use crate::machine::{CollisionTool, Machine, Solid};
use crate::motion::plane_axes;
use crate::rules::Cite;

/// More than this many sample points on one move is too coarse to claim a check.
const MAX_SAMPLES: f64 = 8192.0;
/// Touching is not a collision; this is only rounding room.
const EPSILON: f64 = 1e-9;

/// Whether the collision check ran over the whole accepted path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Checked,
    NotSimulated,
}

/// One machine solid used by the check, with its source.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidUse {
    pub name: &'static str,
    pub source: String,
    pub basis: &'static str,
    pub page: Option<u32>,
}

/// The tool and holder envelope used by the check, with its source.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolUse {
    pub source: String,
    pub basis: &'static str,
    pub page: Option<u32>,
    pub diameter: f64,
    pub length: f64,
    pub holder_diameter: f64,
    pub holder_length: f64,
    pub unit: String,
}

/// The result of the collision check for one run.
#[derive(Debug, Clone, PartialEq)]
pub struct Collision {
    pub status: Status,
    pub not_simulated: Vec<String>,
    pub issues: Vec<Issue>,
    pub solids: Vec<SolidUse>,
    pub tool: Option<ToolUse>,
}

impl Collision {
    /// True when every accepted move was checked against every solid in the machine file.
    pub fn checked(&self) -> bool {
        self.status == Status::Checked
    }
}

/// Checks an accepted run against the machine file's geometry. A missing solid or tool
/// value is a reason for "not simulated", never a guess.
pub fn check(run: &Run, machine: &Machine) -> Collision {
    let mut not_simulated = Vec::new();
    let mut issues = Vec::new();
    let solids: Vec<SolidUse> = machine
        .geometry
        .named()
        .into_iter()
        .map(|(name, solid)| SolidUse {
            name,
            source: solid.source.clone(),
            basis: solid.basis.word(),
            page: solid.page,
        })
        .collect();
    let tool = machine.collision.as_ref().map(|tool| ToolUse {
        source: tool.source.clone(),
        basis: tool.basis.word(),
        page: tool.page,
        diameter: tool.diameter,
        length: tool.length,
        holder_diameter: tool.holder_diameter,
        holder_length: tool.holder_length,
        unit: machine.units.clone(),
    });

    match run.outcome {
        Outcome::Accepted => {}
        Outcome::Refused => not_simulated.push("the control refuses the program".to_string()),
        Outcome::NotSimulated => not_simulated.push("the program is not simulated".to_string()),
    }
    let geometry = &machine.geometry;
    for (name, present) in [
        ("table", geometry.table.is_some()),
        ("column", geometry.column.is_some()),
        ("head", geometry.head.is_some()),
        ("enclosure", geometry.enclosure.is_some()),
    ] {
        if !present {
            not_simulated.push(format!("no geometry.{name} in the machine file"));
        }
    }
    if machine.collision.is_none() {
        not_simulated
            .push("no tool and holder envelope in the machine file ([collision])".to_string());
    }

    if !not_simulated.is_empty() {
        return Collision {
            status: Status::NotSimulated,
            not_simulated,
            issues,
            solids,
            tool,
        };
    }

    let Some(spec) = machine.collision.as_ref() else {
        return Collision {
            status: Status::NotSimulated,
            not_simulated,
            issues,
            solids,
            tool: None,
        };
    };
    let step = sample_step(spec, &machine.geometry);
    for m in &run.moves {
        if (3..6).any(|i| (m.end[i] - m.start[i]).abs() > EPSILON) {
            not_simulated.push(format!(
                "line {}: a move of a rotary axis: the tool pose is not modelled",
                m.line
            ));
            break;
        }
        let points = match samples(m, machine, step) {
            Ok(points) => points,
            Err(reason) => {
                not_simulated.push(reason);
                break;
            }
        };
        for point in points {
            if let Some(issue) = hit(m, point, spec, &machine.geometry, machine) {
                issues.push(issue);
                break;
            }
        }
    }

    if not_simulated.is_empty() {
        Collision {
            status: Status::Checked,
            not_simulated,
            issues,
            solids,
            tool,
        }
    } else {
        Collision {
            status: Status::NotSimulated,
            not_simulated,
            issues: Vec::new(),
            solids,
            tool,
        }
    }
}

fn sample_step(tool: &CollisionTool, geometry: &crate::machine::Geometry) -> f64 {
    let mut step = tool.diameter / 2.0;
    if tool.holder_diameter > 0.0 {
        step = step.min(tool.holder_diameter / 2.0);
    }
    for (_, solid) in geometry.named() {
        step = step.min(solid.min_extent() / 2.0);
    }
    step.max(1e-6)
}

fn machine_point(machine: &Machine, move_: &Move, v: [f64; 6]) -> [f64; 3] {
    let k = machine.to_program(move_.inch);
    [v[0] / k, v[1] / k, v[2] / k]
}

fn samples(m: &Move, machine: &Machine, step: f64) -> Result<Vec<[f64; 3]>, String> {
    let start = machine_point(machine, m, m.start);
    let end = machine_point(machine, m, m.end);
    match m.arc {
        None => {
            let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            line_samples(start, end, len, step, m.line)
        }
        Some((centre, ccw)) => {
            let (a1, a2, an, _, _) = plane_axes(m.plane);
            let centre =
                machine_point(machine, m, [centre[0], centre[1], centre[2], 0.0, 0.0, 0.0]);
            let r = (start[a1] - centre[a1]).hypot(start[a2] - centre[a2]);
            if r <= EPSILON {
                return Err(format!("line {}: arc with zero radius", m.line));
            }
            let angle_start = (start[a2] - centre[a2]).atan2(start[a1] - centre[a1]);
            let angle_end = (end[a2] - centre[a2]).atan2(end[a1] - centre[a1]);
            let sweep = if ccw {
                (angle_end - angle_start).rem_euclid(2.0 * PI)
            } else {
                (angle_start - angle_end).rem_euclid(2.0 * PI)
            };
            let sweep = if sweep < 1e-9 { 2.0 * PI } else { sweep };
            let rise = (end[an] - start[an]).abs();
            let len = (r * sweep).hypot(rise);
            let mut out = Vec::new();
            let count = sample_count(len, step, m.line)?;
            for i in 0..=count {
                let t = i as f64 / count as f64;
                let angle = if ccw {
                    angle_start + sweep * t
                } else {
                    angle_start - sweep * t
                };
                let mut point = end;
                point[a1] = centre[a1] + r * angle.cos();
                point[a2] = centre[a2] + r * angle.sin();
                point[an] = start[an] + (end[an] - start[an]) * t;
                out.push(point);
            }
            Ok(out)
        }
    }
}

fn line_samples(
    start: [f64; 3],
    end: [f64; 3],
    len: f64,
    step: f64,
    line: usize,
) -> Result<Vec<[f64; 3]>, String> {
    let count = sample_count(len, step, line)?;
    Ok((0..=count)
        .map(|i| {
            let t = i as f64 / count as f64;
            [
                start[0] + (end[0] - start[0]) * t,
                start[1] + (end[1] - start[1]) * t,
                start[2] + (end[2] - start[2]) * t,
            ]
        })
        .collect())
}

fn sample_count(len: f64, step: f64, line: usize) -> Result<usize, String> {
    let needed = len / step;
    if !needed.is_finite() || needed > MAX_SAMPLES {
        return Err(if line == 0 {
            "a move is too long for the sampled collision check".to_string()
        } else {
            format!("line {line}: the move is too long for the sampled collision check")
        });
    }
    Ok(needed.ceil().max(1.0) as usize)
}

fn hit(
    m: &Move,
    point: [f64; 3],
    tool: &CollisionTool,
    geometry: &crate::machine::Geometry,
    machine: &Machine,
) -> Option<Issue> {
    let tip = point[2];
    let pieces = [
        ("tool", tool.diameter / 2.0, tip, tip + tool.length),
        (
            "holder",
            tool.holder_diameter / 2.0,
            tip + tool.length,
            tip + tool.length + tool.holder_length,
        ),
    ];
    for (name, solid) in geometry.named() {
        for (piece, radius, z_min, z_max) in pieces {
            if radius <= 0.0 {
                continue;
            }
            let Some(overlap) = overlap(point, solid, radius, z_min, z_max) else {
                continue;
            };
            let unit = &machine.units;
            let cite = solid.page.map(|page| Cite {
                document: solid.source.clone(),
                page,
                fact: format!("machine-geometry/{name}"),
            });
            let basis = format!(
                "machine geometry {name}: {}; tool envelope: {}",
                solid.source, tool.source
            );
            return Some(Issue {
                line: m.line,
                block: String::new(),
                rule_id: "NS-COLLISION".to_string(),
                what: format!("line {}: the {piece} meets the {name}", m.line),
                why: format!(
                    "the {piece} cylinder at the sampled position overlaps the {name} solid; \
                     the geometry source is {} and the tool envelope source is {}",
                    solid.source, tool.source
                ),
                severity: Severity::Unsafe,
                refusal: false,
                measured: Some((
                    format!("{piece} overlaps {name} by {overlap:.3} {unit} in Z"),
                    "no overlap".to_string(),
                )),
                cite,
                basis: Some(basis),
                fix: Some(format!("raise the tool or move the path around the {name}")),
            });
        }
    }
    None
}

fn overlap(point: [f64; 3], solid: &Solid, radius: f64, z_min: f64, z_max: f64) -> Option<f64> {
    let dx = (solid.x_min - point[0])
        .max(0.0)
        .max(point[0] - solid.x_max);
    let dy = (solid.y_min - point[1])
        .max(0.0)
        .max(point[1] - solid.y_max);
    if dx * dx + dy * dy > radius * radius + EPSILON {
        return None;
    }
    let z_overlap = z_max.min(solid.z_max) - z_min.max(solid.z_min);
    (z_overlap > EPSILON).then_some(z_overlap)
}
