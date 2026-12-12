//! Operation and tool rules that read the cached path and the tool together
//! (CamCraftLabs#93): the stick-out against a hole's depth (PRJ-TOOL-07), a
//! straight plunge with a tool that does not cut at its centre (PRJ-OPS-06),
//! the same cut twice (PRJ-OPS-07), and the order of the operations on one
//! hole (PRJ-OPS-08). Provenance: our own checks on the project's own data.
//! The layout is read from CamCraft's project file (main `f35e20fa`): the
//! stick-out of a tool is its flutes plus its shank below the holder
//! (`flute_len` + `shank_len`), or the `projection` of its library holder;
//! `center_cutting` is written only when false; a drill operation's cached
//! `cycles` carry `kind`, `xy`, `entry_z` and `bottom_z`.

use std::collections::BTreeMap;

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, number};
use crate::cached::{Opened, inside, path};
use crate::heights::Frames;

const EPS: f64 = 1e-6;

/// Two holes closer than this are one hole, mm.
const SAME_XY: f64 = 1e-3;

/// How far above the bottom of the stock a plunge through it is judged, mm:
/// more than the slack of `inside`.
const SKIN: f64 = 0.1;

/// One operation that posts, with its tool.
pub(crate) struct Op<'a> {
    pub entity: &'a Value,
    pub name: &'a str,
    pub kind: &'a str,
    pub setup: Option<&'a str>,
    pub tool_name: &'a str,
    pub tool: Option<&'a Value>,
}

/// The operations in program order, without the suppressed ones (they are
/// left out of the posted program).
pub(crate) fn in_order<'a>(
    entities: &'a [Value],
    tools: &BTreeMap<&str, &'a Value>,
) -> Vec<Op<'a>> {
    let mut ops: Vec<(u64, Op<'a>)> = entities
        .iter()
        .filter(|e| e["kind"].as_str() == Some("operation") && !suppressed(e))
        .map(|e| {
            let o = &e["operation"];
            let tool_name = o["tool"].as_str().unwrap_or("");
            (
                o["order"].as_u64().unwrap_or(u64::MAX),
                Op {
                    entity: e,
                    name: e["name"].as_str().unwrap_or("(unnamed operation)"),
                    kind: o["params"]
                        .as_object()
                        .and_then(|p| p.keys().next())
                        .map_or("", String::as_str),
                    setup: o["setup"].as_str(),
                    tool_name,
                    tool: tools.get(tool_name).copied(),
                },
            )
        })
        .collect();
    ops.sort_by(|a, b| (a.0, a.1.name).cmp(&(b.0, b.1.name)));
    ops.into_iter().map(|o| o.1).collect()
}

/// True when the project leaves the operation out of the posted program.
pub(crate) fn suppressed(entity: &Value) -> bool {
    entity["operation"]["suppressed"].as_bool() == Some(true)
}

/// True when two setup names are known to be one setup. With one setup or
/// none there is nothing to tell apart; with several, an absent name is not
/// guessed.
pub(crate) fn same_setup(a: Option<&str>, b: Option<&str>, several: bool) -> bool {
    !several || (a.is_some() && a == b)
}

/// The findings of the rules of this module.
pub(crate) fn check(label: &str, ops: &[Op], frames: &Frames, several: bool) -> Vec<Finding> {
    let mut out: Vec<Finding> = ops.iter().filter_map(|o| stick_out(label, o)).collect();
    out.extend(centre_plunge(label, ops, frames));
    out.extend(same_cut(label, ops, several));
    out.extend(hole_order(label, ops, several));
    out
}

/// How far a tool sticks out of its holder, when the project says so.
fn stick(tool: &Value) -> Option<f64> {
    if let Some(p) = number(&tool["holder"], "projection") {
        return Some(p).filter(|p| *p > 0.0);
    }
    // A drawn body or a component stack has its own shape: not read.
    if !tool["body"].is_null() || !tool["assembly"].is_null() {
        return None;
    }
    // CamCraft models no holder when its length is zero.
    number(tool, "holder_len").filter(|l| *l > 0.0)?;
    // A holder no wider than the tool follows it into the hole.
    let wider = number(tool, "holder_d")? > number(tool, "diameter")?;
    let (flute, shank) = (number(tool, "flute_len")?, number(tool, "shank_len")?);
    (wider && flute > 0.0 && shank >= 0.0).then_some(flute + shank)
}

/// One cached drill cycle.
struct Cycle<'a> {
    kind: &'a str,
    xy: [f64; 2],
    entry: f64,
    bottom: f64,
}

fn cycles<'a>(op: &Op<'a>) -> Vec<Cycle<'a>> {
    let Some(list) = op.entity["operation"]["cache"]["cycles"].as_array() else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|c| {
            Some(Cycle {
                kind: c["kind"].as_str()?,
                xy: [c["xy"][0].as_f64()?, c["xy"][1].as_f64()?],
                entry: number(c, "entry_z")?,
                bottom: number(c, "bottom_z")?,
            })
        })
        .collect()
}

/// A hole deeper than its tool sticks out of the holder (PRJ-TOOL-07). A back
/// bore is left out: its depth is not measured from the top of the hole.
fn stick_out(label: &str, op: &Op) -> Option<Finding> {
    let out = stick(op.tool?)?;
    let depth = cycles(op)
        .iter()
        .filter(|c| c.kind != "back_bore")
        .map(|c| c.entry - c.bottom)
        .fold(0.0, f64::max);
    if depth <= out + EPS {
        return None;
    }
    Some(build(label, Spec {
        rule: "PRJ-TOOL-07",
        severity: Severity::WillFail,
        what: format!(
            "operation `{}` goes {depth:.3} deep, but its tool `{}` sticks out only {out:.3}",
            op.name, op.tool_name
        ),
        detail: format!("operation {}, tool {}", op.name, op.tool_name),
        why: "The holder is wider than the hole. When the hole is deeper than the tool sticks out of the holder, the holder strikes the top of the part before the tool reaches the bottom.".into(),
        values: Some((format!("depth {depth:.3}"), format!("stick-out {out:.3}"))),
        fixes: vec![
            ("Set the tool farther out of the holder, or use a longer one.", "A longer stick-out is less stiff: the hole can wander."),
            ("Drill the hole from both sides.", "A second setup, and the two halves can be out of line."),
        ],
    }))
}

/// A straight plunge into solid stock with a tool that does not cut at its
/// centre (PRJ-OPS-06). The path before it must be known whole: the first
/// operation that cannot be read ends the check.
fn centre_plunge(label: &str, ops: &[Op], frames: &Frames) -> Vec<Finding> {
    let Some(block) = frames.block else {
        return Vec::new();
    };
    let mut opened = Opened::default();
    let mut out = Vec::new();
    for op in ops {
        let (Some(tool), Some(path)) = (op.tool, path(op.entity)) else {
            break;
        };
        let Some(r) = number(tool, "diameter")
            .map(|d| d / 2.0)
            .filter(|r| *r > 0.0)
        else {
            break;
        };
        if !path.plain {
            break;
        }
        let blind = tool["center_cutting"].as_bool() == Some(false);
        let mut hit = None;
        for m in path.moves.iter().filter(|m| !m.rapid) {
            let straight = (m.to[0] - m.from[0]).hypot(m.to[1] - m.from[1]) < EPS;
            // The deepest stock on the way: a plunge can end at or below the
            // bottom. What is open there is open all the way up.
            let deep = [m.to[0], m.to[1], m.to[2].max(block.0[2] + SKIN)];
            if blind
                && hit.is_none()
                && m.plunge
                && straight
                && deep[2] < m.from[2]
                && inside(deep, block)
                && !opened.at(deep)
            {
                hit = Some(m.to);
            }
            opened.cut(m.from, m.to, m.arc, r);
        }
        if let Some(p) = hit {
            out.push(build(label, Spec {
                rule: "PRJ-OPS-06",
                severity: Severity::WillFail,
                what: format!("operation `{}` plunges straight into solid stock with `{}`, which does not cut at its centre", op.name, op.tool_name),
                detail: format!("operation {}, tool {}", op.name, op.tool_name),
                why: "A tool with no cutting edge at its centre cannot drill: in a straight plunge the stock under its centre stays, and the tool pushes on it until it breaks.".into(),
                values: Some((
                    format!("plunge to X{:.3} Y{:.3} Z{:.3}", p[0], p[1], p[2]),
                    "a ramp, a helix, a pre-drilled hole or an entry beside the stock".into(),
                )),
                fixes: vec![
                    ("Enter with a ramp or a helix.", "A sloped entry needs room and takes more time."),
                    ("Drill an entry hole first, or use a tool that cuts at its centre.", "One more operation, or another tool."),
                ],
            }));
        }
    }
    out
}

/// Two operations that state the same cut (PRJ-OPS-07): the same tool, source,
/// parameters and area in one setup.
fn same_cut(label: &str, ops: &[Op], several: bool) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, a) in ops.iter().enumerate() {
        let (x, src) = (&a.entity["operation"], &a.entity["operation"]["src"]);
        if src.is_null() {
            continue;
        }
        let twin = ops[i + 1..].iter().find(|b| {
            let y = &b.entity["operation"];
            same_setup(a.setup, b.setup, several)
                && ["tool", "src", "params", "area"]
                    .iter()
                    .all(|k| x[k] == y[k])
        });
        if let Some(b) = twin {
            out.push(build(label, Spec {
                rule: "PRJ-OPS-07",
                severity: Severity::Note,
                what: format!("operations `{}` and `{}` make the same cut twice", a.name, b.name),
                detail: format!("operations {}, {}", a.name, b.name),
                why: "Both operations have the same tool, source, heights, feeds and area, so the second one follows the first one's path where the material is already gone.".into(),
                values: Some(("2 operations with one definition".into(), "1 operation for each cut".into())),
                fixes: vec![("Remove one of them.", "Keep both if the second one is a spring pass on purpose.")],
            }));
        }
    }
    out
}

/// The kinds of a cycle that make the hole itself.
const DRILLS: [&str; 3] = ["drill", "peck", "deep"];

/// A hole that is tapped before it is drilled, or spotted after it
/// (PRJ-OPS-08).
fn hole_order(label: &str, ops: &[Op], several: bool) -> Vec<Finding> {
    let all: Vec<(&Op, Vec<Cycle>)> = ops.iter().map(|o| (o, cycles(o))).collect();
    let at = |c: &Cycle, xy: [f64; 2]| (c.xy[0] - xy[0]).hypot(c.xy[1] - xy[1]) < SAME_XY;
    let mut out = Vec::new();
    for (i, (late, drilled)) in all.iter().enumerate() {
        for (j, (early, first)) in all[..i].iter().enumerate() {
            if !same_setup(early.setup, late.setup, several) {
                continue;
            }
            let hit = first.iter().find_map(|f| {
                let tap = matches!(f.kind, "tap" | "floating_tap");
                let drill = DRILLS.contains(&f.kind);
                let clash = drilled.iter().any(|d| {
                    at(d, f.xy)
                        && ((tap && DRILLS.contains(&d.kind)) || (drill && d.kind == "spot"))
                });
                // The right order may have run already: a drill before the
                // tap, or a spot before the drill. Another setup has its own
                // holes; an operation that names no setup may be in this one.
                let before = all[..j].iter().any(|(o, c)| {
                    (o.setup.is_none() || same_setup(o.setup, early.setup, several))
                        && c.iter().any(|c| {
                            at(c, f.xy)
                                && ((tap && DRILLS.contains(&c.kind))
                                    || (drill && c.kind == "spot"))
                        })
                });
                (clash && !before).then_some((tap, f.xy))
            });
            let Some((tap, xy)) = hit else { continue };
            let (what, why, severity) = if tap {
                (
                    format!(
                        "operation `{}` taps a hole that `{}` drills later",
                        early.name, late.name
                    ),
                    "A tap cuts the thread in a hole that exists: in solid stock it breaks, and a drill after it cuts the thread away.",
                    Severity::WillFail,
                )
            } else {
                (
                    format!(
                        "operation `{}` spots a hole that `{}` has already drilled",
                        late.name, early.name
                    ),
                    "A spot gives the drill its start. After the drill it no longer guides anything; it can only break the edge of the hole.",
                    Severity::Note,
                )
            };
            out.push(build(
                label,
                Spec {
                    rule: "PRJ-OPS-08",
                    severity,
                    what,
                    detail: format!(
                        "operations {}, {}, hole X{:.3} Y{:.3}",
                        early.name, late.name, xy[0], xy[1]
                    ),
                    why: why.into(),
                    values: Some((
                        format!("`{}` before `{}`", early.name, late.name),
                        "spot, then drill, then tap".into(),
                    )),
                    fixes: vec![(
                        "Put the operations on the hole in the order spot, drill, tap.",
                        "The number of tool changes can change.",
                    )],
                },
            ));
        }
    }
    out
}
