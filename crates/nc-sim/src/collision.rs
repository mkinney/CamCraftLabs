//! Machine geometry and collision: simple axis-aligned solids checked against one
//! tool and holder envelope. Provenance: our own model and the machine file's sources;
//! no control or CAM product's geometry code is used.

use findings::Severity;

use crate::collision_sample::{sample_step, samples};
use crate::geometry::{Carrier, EPSILON, Geometry};
use crate::issue::{Issue, Outcome, Run};
use crate::machine::{CollisionTool, GeometryFrame, Machine, Solid};
use crate::rules::Cite;
use crate::setup::{BESIDE_PATH, Place, Placer, Setup, tool_change_gaps};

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
    /// What the solid moves with: `table`, `spindle` or `spindle_xy`.
    pub moves_with: &'static str,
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
    /// What was not checked, and why. Hits can be there too: they come from the part
    /// that was checked.
    pub not_simulated: Vec<String>,
    pub issues: Vec<Issue>,
    pub solids: Vec<SolidUse>,
    pub tool: Option<ToolUse>,
    /// `program` or `machine`: what the positions of the solids are measured from.
    pub frame: &'static str,
    /// The work offset that the caller gave, in the machine file's units.
    pub work_offset: Option<[f64; 3]>,
    /// The machine position at the program start that the caller gave, in the same units.
    pub start_position: Option<[f64; 3]>,
    /// The solids that the path was run against; empty when no part of it was checked.
    pub checked_against: Vec<&'static str>,
}

impl Collision {
    /// True when every accepted move was checked against every solid in the machine file.
    pub fn checked(&self) -> bool {
        self.status == Status::Checked
    }
}

/// Checks an accepted run against the machine file alone (no values of the job).
pub fn check(run: &Run, machine: &Machine) -> Collision {
    check_setup(run, machine, &Setup::default())
}

/// Checks an accepted run against the machine file's geometry, with the values of the
/// job. A missing value is a reason for "not simulated", never a guess; the solids that
/// the file has are checked even when another one is missing.
pub fn check_setup(run: &Run, machine: &Machine, setup: &Setup) -> Collision {
    let geometry = &machine.geometry;
    let mut not_simulated = Vec::new();
    let mut issues = Vec::new();
    let mut checked_against = Vec::new();
    let solids: Vec<SolidUse> = machine
        .geometry
        .named()
        .into_iter()
        .map(|(name, solid)| SolidUse {
            name,
            source: solid.source.clone(),
            basis: solid.basis.word(),
            page: solid.page,
            moves_with: solid.moves_with.word(),
        })
        .collect();
    let spec = setup.tool.as_ref().or(machine.collision.as_ref());
    let tool = spec.map(|tool| ToolUse {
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
    if run.outcome == Outcome::Accepted && run.moves.is_empty() {
        not_simulated.push("the program has no move, so nothing was checked".to_string());
    }
    let no_units = run.moves_without_units > 0;
    if no_units {
        not_simulated.push("the program moves before G20 or G21".to_string());
    }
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
    if spec.is_none() {
        not_simulated.push(
            "no tool and holder envelope in the machine file ([collision]) or for the job \
             (--tool-envelope)"
                .to_string(),
        );
    }
    let offset = match geometry.frame {
        GeometryFrame::Program => Some([0.0; 3]),
        GeometryFrame::Machine => setup.work_offset,
    };
    if offset.is_none() {
        not_simulated.push(
            "the geometry is in machine coordinates and the work offset of the job is not \
             known (--work-offset)"
                .to_string(),
        );
    }
    let fits = setup.check(machine);
    not_simulated.extend(tool_change_gaps(run, machine, setup));
    match (fits, spec, offset) {
        (Err(e), _, _) => not_simulated.push(e),
        (Ok(()), Some(spec), Some(offset))
            if run.outcome == Outcome::Accepted && !solids.is_empty() && !no_units =>
        {
            let placer = Placer::new(machine, offset, setup.start, spec);
            let (hits, left, tested) = walk(run, machine, spec, placer);
            if tested {
                checked_against = solids.iter().map(|s| s.name).collect();
            }
            issues = hits;
            not_simulated.extend(left);
        }
        _ => {}
    }
    Collision {
        status: if not_simulated.is_empty() {
            Status::Checked
        } else {
            Status::NotSimulated
        },
        not_simulated,
        issues,
        solids,
        tool,
        frame: geometry.frame.word(),
        work_offset: setup.work_offset,
        start_position: setup.start,
        checked_against,
    }
}

/// Runs the path against the solids: the hits, and what could not be checked (each
/// reason once, with its first line and how many moves have it), and whether any part of
/// the path was checked.
fn walk(
    run: &Run,
    machine: &Machine,
    tool: &CollisionTool,
    mut placer: Placer,
) -> (Vec<Issue>, Vec<String>, bool) {
    let mut issues = Vec::new();
    let mut tested = false;
    let mut left: Vec<(&'static str, usize, usize)> = Vec::new();
    let mut leave = |why: &'static str, line: usize| match left.iter_mut().find(|l| l.0 == why) {
        Some(l) => l.2 += 1,
        None => left.push((why, line, 1)),
    };
    let named = machine.geometry.named();
    // Above this height nothing can be hit. A solid that moves has no such height.
    let top = if named.iter().all(|(_, s)| s.moves_with == Carrier::Table) {
        named.iter().map(|(_, s)| s.z_max).fold(f64::MIN, f64::max)
    } else {
        f64::INFINITY
    };
    let step = sample_step(tool, &machine.geometry);
    for m in &run.moves {
        if (3..6).any(|i| (m.end[i] - m.start[i]).abs() > EPSILON) {
            leave(
                "a move of a rotary axis: the tool pose is not modelled, so nothing after it is checked",
                m.line,
            );
            break;
        }
        if m.beside_path {
            leave(BESIDE_PATH, m.line);
        }
        let points = match placer.place(m) {
            Place::Whole(p) => samples(&p, step).unwrap_or_else(|why| {
                leave(why, m.line);
                vec![p.end]
            }),
            Place::Part { lowest, .. } if lowest.is_some_and(|z| z >= top) => {
                tested = true;
                Vec::new()
            }
            Place::Part { why, end, .. } => {
                leave(why, m.line);
                end.into_iter().collect()
            }
        };
        tested |= !points.is_empty();
        issues.extend(
            points
                .into_iter()
                .find_map(|p| hit(m.line, p, tool, &machine.geometry, machine)),
        );
    }
    let left = left
        .into_iter()
        .map(|(why, line, count)| match count {
            1 => format!("line {line}: {why}"),
            n => format!("line {line} and {} more: {why}", n - 1),
        })
        .collect();
    (issues, left, tested)
}

/// The first hit at one sample point: the tool or holder against a solid fixed in the
/// frame of the geometry, or a solid that moves with the spindle against a fixed one.
/// Solids that move with the spindle keep a fixed place to the tool, so
/// that pair is checked once, when the machine file is read.
fn hit(
    line: usize,
    point: [f64; 3],
    tool: &CollisionTool,
    geometry: &Geometry,
    machine: &Machine,
) -> Option<Issue> {
    let tip = point[2];
    let nose = tip + tool.nose_above_tip();
    let pieces = [
        ("tool", tool.diameter / 2.0, tip, tip + tool.length),
        (
            "holder",
            tool.holder_diameter / 2.0,
            tip + tool.length,
            nose,
        ),
    ];
    let fixed: Vec<(&str, &Solid)> = geometry
        .named()
        .into_iter()
        .filter(|(_, s)| s.moves_with == Carrier::Table)
        .collect();
    for &(name, solid) in &fixed {
        for (piece, radius, z_min, z_max) in pieces {
            if radius <= 0.0 {
                continue;
            }
            if let Some(overlap) = cylinder_overlap(point, solid, radius, z_min, z_max) {
                let what = Meeting {
                    piece,
                    piece_source: &tool.source,
                    moves: "the tool envelope",
                };
                return Some(issue(line, &what, name, solid, overlap, machine));
            }
        }
    }
    for (moving_name, moving) in geometry.named() {
        if moving.moves_with == Carrier::Table {
            continue;
        }
        let placed = placed(moving, point, nose);
        for &(name, solid) in &fixed {
            if let Some(overlap) = box_overlap(&placed, solid) {
                let what = Meeting {
                    piece: moving_name,
                    piece_source: &moving.source,
                    moves: match moving.moves_with {
                        Carrier::SpindleXy => "it moves with the spindle in X and Y",
                        _ => "it moves with the spindle",
                    },
                };
                return Some(issue(line, &what, name, solid, overlap, machine));
            }
        }
    }
    None
}

/// The part that meets a fixed solid, with its own source.
struct Meeting<'a> {
    piece: &'a str,
    piece_source: &'a str,
    moves: &'a str,
}

fn issue(
    line: usize,
    what: &Meeting,
    name: &str,
    solid: &Solid,
    overlap: f64,
    machine: &Machine,
) -> Issue {
    let piece = what.piece;
    let unit = &machine.units;
    let cite = solid.page.map(|page| Cite {
        document: solid.source.clone(),
        page,
        fact: format!("machine-geometry/{name}"),
    });
    let basis = format!(
        "machine geometry {name}: {}; {piece} ({}): {}",
        solid.source, what.moves, what.piece_source
    );
    Issue {
        line,
        block: String::new(),
        rule_id: "NS-COLLISION".to_string(),
        what: format!("line {line}: the {piece} meets the {name}"),
        why: format!(
            "the {piece} at the sampled position overlaps the {name} solid; the geometry \
             source is {} and the {piece} source is {}",
            solid.source, what.piece_source
        ),
        severity: Severity::Unsafe,
        refusal: false,
        measured: Some((
            format!("{piece} overlaps {name} by {overlap:.3} {unit} in Z"),
            "no overlap".to_string(),
        )),
        cite,
        basis: Some(basis),
        basis_page: None, // a solid with a page is cited above
        fix: Some(format!("raise the tool or move the path around the {name}")),
    }
}

/// A solid that moves with the spindle, placed for the tool tip at `point` with the
/// spindle nose at height `nose`.
fn placed(solid: &Solid, point: [f64; 3], nose: f64) -> Solid {
    let dz = match solid.moves_with {
        Carrier::Spindle => nose,
        Carrier::Table | Carrier::SpindleXy => 0.0,
    };
    Solid {
        x_min: solid.x_min + point[0],
        x_max: solid.x_max + point[0],
        y_min: solid.y_min + point[1],
        y_max: solid.y_max + point[1],
        z_min: solid.z_min + dz,
        z_max: solid.z_max + dz,
        ..solid.clone()
    }
}

fn cylinder_overlap(
    point: [f64; 3],
    solid: &Solid,
    radius: f64,
    z_min: f64,
    z_max: f64,
) -> Option<f64> {
    if solid.xy_distance_sq(point[0], point[1]) > radius * radius + EPSILON {
        return None;
    }
    let z_overlap = z_max.min(solid.z_max) - z_min.max(solid.z_min);
    (z_overlap > EPSILON).then_some(z_overlap)
}

fn box_overlap(a: &Solid, b: &Solid) -> Option<f64> {
    let x = a.x_max.min(b.x_max) - a.x_min.max(b.x_min);
    let y = a.y_max.min(b.y_max) - a.y_min.max(b.y_min);
    let z = a.z_max.min(b.z_max) - a.z_min.max(b.z_min);
    (x > EPSILON && y > EPSILON && z > EPSILON).then_some(z)
}
