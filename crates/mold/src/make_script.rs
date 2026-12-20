//! The SolidCraft command script of `mold make` (CamCraftLabs#234). It runs on the part's
//! design or STEP (`solidcraft-cli run mold.json --in part.step --out halves.step`) and uses only
//! the commands of section 6.1 of docs/decisions/226-mold-research.md: `solid.draft` (the
//! optional draft of the part check), `solid.scale`, `solid.box`, `solid.combine`,
//! `solid.cylinder`, `solid.sphere`, `solid.extrude` (a tapered extrude from the face of a
//! cylinder, for the sprue and a countersunk seat) and `solid.split_body`; a mold with two or
//! four cavities (CamCraftLabs#579) also `solid.move`, to place the part at each cavity.
//! Provenance: our own code; the parameters as SolidCraft 0.58.0 documents them.

use crate::catalog::{t, tr};
use crate::make::{Cut, Plan};
use crate::make_gate::GateKind;
use crate::shape::Shape;
use serde_json::{Value, json};

/// The commands that a mold script may use (research file section 6.1).
pub const COMMANDS: [&str; 8] = [
    "solid.draft",
    "solid.scale",
    "solid.box",
    "solid.combine",
    "solid.cylinder",
    "solid.sphere",
    "solid.extrude",
    "solid.split_body",
];

/// The commands that only a mold with two or four cavities adds (CamCraftLabs#579), also of
/// section 6.1. The Moldability plugin's Make mold makes one cavity, so it does not ask for them.
pub const CAVITY_COMMANDS: [&str; 1] = ["solid.move"];

/// The name of the block (and of the halves' parent body) in SolidCraft.
pub const MOLD_BODY: &str = "Mold";

fn r4(x: f64) -> f64 {
    let r = (x * 1e4).round() / 1e4;
    if r == 0.0 { 0.0 } else { r }
}

fn deg(x: f64) -> String {
    format!("{} deg", r4(x))
}

/// The draft and scale steps: the part as the cavity takes it.
fn part_steps(plan: &Plan, draft: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = draft
        .and_then(|d| d["commands"].as_array())
        .cloned()
        .unwrap_or_default();
    out.push(json!({
        "command": "solid.scale",
        "params": {
            "bodies": [plan.part_body],
            "factor": r4(plan.factor),
            "origin": plan.origin,
            "name": tr!("make.step.shrink", percent = r4(plan.shrink_pct))
        }
    }));
    out
}

/// The commands of one cut. A tapered solid is a 1 mm cylinder (its `start`) whose end face is
/// extruded with a taper and joined to it, then cut from the block.
pub(crate) fn cut_steps(i: usize, c: &Cut) -> Vec<Value> {
    let cut = |command: &str, mut params: Value| {
        params["operation"] = json!("cut");
        params["targets"] = json!([MOLD_BODY]);
        params["name"] = json!(c.piece);
        json!({ "command": command, "params": params })
    };
    match &c.shape {
        Shape::Box { min, max } => vec![cut(
            "solid.box",
            json!({
                "length": r4(max[0] - min[0]),
                "width": r4(max[1] - min[1]),
                "height": r4(max[2] - min[2]),
                "corner": min,
            }),
        )],
        Shape::Cylinder {
            base,
            axis,
            radius,
            height,
        } => vec![cut(
            "solid.cylinder",
            json!({ "radius": radius, "height": height, "base": base, "axis": axis }),
        )],
        Shape::Sphere { center, radius } => vec![cut(
            "solid.sphere",
            json!({ "radius": radius, "center": center }),
        )],
        Shape::Frustum {
            base,
            axis,
            radius,
            taper_deg,
            length,
        } => {
            let tool = format!("Tool {i}");
            let (start_base, start_axis) = match &c.start {
                Some(Shape::Cylinder { base, axis, .. }) => (*base, *axis),
                _ => (
                    [base[0] - axis[0], base[1] - axis[1], base[2] - axis[2]],
                    *axis,
                ),
            };
            vec![
                json!({ "command": "solid.cylinder", "params": {
                    "radius": radius, "height": 1.0, "base": start_base, "axis": start_axis,
                    "body_name": tool, "name": tr!("make.step.start", piece = c.piece)
                }}),
                json!({ "command": "solid.extrude", "params": {
                    "face": base, "face_body": tool, "distance": length,
                    "taper": deg(*taper_deg), "direction": "positive",
                    "operation": "join", "targets": [tool], "name": c.piece
                }}),
                json!({ "command": "solid.combine", "params": {
                    "target": MOLD_BODY, "tools": [tool], "operation": "cut",
                    "name": tr!("make.step.cut", piece = c.piece)
                }}),
            ]
        }
        Shape::HalfCylinder { .. } | Shape::TaperedBox { .. } => one_half_steps(i, c),
    }
}

/// A one-half runner (CamCraftLabs#580) as a tool body cut from the block. A half cylinder is a
/// whole cylinder with the other half's side boxed off it; a tapered box is a straight box (its
/// foot) whose end face is extruded with the side taper. Neither tool crosses the parting plane.
fn one_half_steps(i: usize, c: &Cut) -> Vec<Value> {
    let tool = format!("Tool {i}");
    let mut out = match c.shape {
        Shape::HalfCylinder {
            base,
            axis,
            radius,
            height,
            side,
        } => {
            let whole = Shape::Cylinder {
                base,
                axis,
                radius,
                height,
            };
            let (mut lo, mut hi) = whole.bounds();
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k] - 1.0, hi[k] + 1.0);
                if side[k] > 0.5 {
                    hi[k] = base[k];
                } else if side[k] < -0.5 {
                    lo[k] = base[k];
                }
            }
            vec![
                json!({ "command": "solid.cylinder", "params": {
                    "radius": radius, "height": height, "base": base, "axis": axis,
                    "body_name": tool, "name": c.piece
                }}),
                json!({ "command": "solid.box", "params": {
                    "length": r4(hi[0] - lo[0]), "width": r4(hi[1] - lo[1]),
                    "height": r4(hi[2] - lo[2]), "corner": lo.map(r4), "operation": "cut",
                    "targets": [tool], "name": tr!("make.step.other_half", piece = c.piece)
                }}),
            ]
        }
        Shape::TaperedBox {
            base,
            axis,
            size,
            flat,
            taper_deg,
            length,
        } => {
            let face = [base[0], base[1], r4(base[2] + axis[2] * flat)];
            vec![
                json!({ "command": "solid.box", "params": {
                    "length": size[0], "width": size[1], "height": r4(flat),
                    "corner": [r4(base[0] - size[0] / 2.0), r4(base[1] - size[1] / 2.0),
                               base[2].min(face[2])],
                    "body_name": tool, "name": tr!("make.step.foot", piece = c.piece)
                }}),
                json!({ "command": "solid.extrude", "params": {
                    "face": face, "face_body": tool, "distance": r4(length - flat),
                    "taper": deg(taper_deg), "direction": "positive",
                    "operation": "join", "targets": [tool], "name": c.piece
                }}),
            ]
        }
        _ => return Vec::new(),
    };
    out.push(json!({ "command": "solid.combine", "params": {
        "target": MOLD_BODY, "tools": [tool], "operation": "cut",
        "name": tr!("make.step.cut", piece = c.piece)
    }}));
    out
}

/// The cavities of a mold with several (CamCraftLabs#579): the part is moved to each cavity in
/// turn and cut from the block, kept for the next one until the last.
fn cavity_steps(body: &str, offsets: &[[f64; 3]]) -> Vec<Value> {
    let mut out = Vec::new();
    let mut at = [0.0; 3];
    for (i, o) in offsets.iter().enumerate() {
        let step = [r4(o[0] - at[0]), r4(o[1] - at[1]), r4(o[2] - at[2])];
        at = *o;
        out.push(json!({ "command": "solid.move", "params": {
            "bodies": [body], "translate": step, "name": tr!("make.step.place", n = i + 1)
        }}));
        out.push(json!({ "command": "solid.combine", "params": {
            "target": MOLD_BODY, "tools": [body], "operation": "cut",
            "keep_tools": i + 1 < offsets.len(), "name": tr!("make.step.cavity.number", n = i + 1)
        }}));
    }
    out
}

/// The whole mold script: `{"note", "commands"}`.
pub fn script(plan: &Plan, draft: Option<&Value>) -> Value {
    let (lo, hi) = (plan.block_min, plan.block_max);
    let mut cmds = part_steps(plan, draft);
    cmds.push(json!({ "command": "solid.box", "params": {
        "length": r4(hi[0] - lo[0]), "width": r4(hi[1] - lo[1]), "height": r4(hi[2] - lo[2]),
        "corner": lo, "body_name": MOLD_BODY, "name": t("make.step.block")
    }}));
    match plan.layout.as_ref().filter(|l| l.offsets.len() > 1) {
        Some(l) => cmds.extend(cavity_steps(&plan.part_body, &l.offsets)),
        None => cmds.push(json!({ "command": "solid.combine", "params": {
            "target": MOLD_BODY, "tools": [plan.part_body], "operation": "cut", "name": t("make.step.cavity")
        }})),
    }
    for (i, c) in plan.cuts.iter().enumerate() {
        cmds.extend(cut_steps(i, c));
    }
    // A three-plate mold (CamCraftLabs#608): the sprue plate comes off first. The upper piece of a
    // split keeps the body's name, so the parting plane then splits the rest.
    if let Some(three) = &plan.three_plate {
        cmds.push(json!({ "command": "solid.split_body", "params": {
            "body": MOLD_BODY,
            "plane": { "origin": [0.0, 0.0, three.runner_plane], "normal": [0.0, 0.0, 1.0] },
            "name": t("make.step.runner_plane")
        }}));
    }
    cmds.push(json!({ "command": "solid.split_body", "params": {
        "body": MOLD_BODY,
        "plane": { "origin": [0.0, 0.0, plan.parting], "normal": [0.0, 0.0, 1.0] },
        "name": t("make.step.parting")
    }}));
    json!({
        "note": tr!(
            "make.script.mold",
            mold = kind(plan),
            details = details(plan).join(", "),
            percent = r4(plan.shrink_pct),
            z = r4(plan.parting),
            body = plan.part_body
        ),
        "commands": cmds
    })
}

/// What mold the script makes, for its note.
fn kind(plan: &Plan) -> String {
    let part = &plan.part;
    let three = plan.three_plate.is_some();
    match (&plan.cast, &plan.mold_material) {
        (Some(_), _) => tr!("make.script.gravity", part = part),
        (None, Some(epoxy)) if three => {
            tr!("make.script.three_plate.epoxy", epoxy = epoxy, part = part)
        }
        (None, Some(epoxy)) => tr!("make.script.two_plate.epoxy", epoxy = epoxy, part = part),
        (None, None) if three => tr!("make.script.three_plate", part = part),
        (None, None) => tr!("make.script.two_plate", part = part),
    }
}

/// The material, and the gate and the cavities when they are not the plain ones: a gate other than
/// the edge gate (CamCraftLabs#577), more than one cavity (CamCraftLabs#579).
fn details(plan: &Plan) -> Vec<String> {
    let material = &plan.material;
    let mut out = vec![if plan.cast.is_some() {
        tr!(
            "make.script.by",
            material = material,
            process = plan.process
        )
    } else {
        tr!(
            "make.script.on",
            material = material,
            machine = plan.machine
        )
    }];
    if let Some(g) = plan.gate_type.filter(|g| *g != GateKind::Edge) {
        out.push(tr!("make.script.gate", gate = g.name()));
    }
    if let Some(l) = &plan.layout {
        out.push(tr!("make.script.cavities", n = l.cavities, kind = l.kind));
    }
    out
}

/// The part as the cavity takes it (draft and shrinkage only), for the void check.
pub fn part_script(plan: &Plan, draft: Option<&Value>) -> Value {
    json!({
        "note": tr!(
            "make.script.part",
            issue = if plan.cast.is_some() { 235 } else { 234 },
            part = plan.part
        ),
        "commands": part_steps(plan, draft)
    })
}
