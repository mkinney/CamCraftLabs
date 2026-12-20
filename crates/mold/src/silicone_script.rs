//! The SolidCraft command script of a silicone mold (CamCraftLabs#236). It runs on the part
//! (`solidcraft-cli run mold.json --in part.step --out halves.step`) and uses only the commands
//! of section 6.1 of docs/decisions/226-mold-research.md: `solid.scale`, `solid.box`,
//! `solid.combine`, `solid.cylinder`, `solid.sphere` and `solid.split_body`.
//! Provenance: our own code; the parameters as SolidCraft 0.58.0 documents them.

use crate::catalog::tr;
use crate::make::r4;
use crate::make_script::{MOLD_BODY, cut_steps};
use crate::shape::Shape;
use crate::silicone::SiliconePlan;
use serde_json::{Value, json};

/// The lower half after the split. SolidCraft 0.58.0 keeps the body's name for the piece on the
/// side the plane's normal points to (+Z, the upper half) and names the other piece
/// `<name> (1)`, as in the stored halves of data/mold/make/.
pub const LOWER_BODY: &str = "Mold (1)";

fn scale(plan: &SiliconePlan) -> Value {
    json!({
        "command": "solid.scale",
        "params": {
            "bodies": [plan.part_body],
            "factor": r4(plan.factor),
            "origin": plan.origin,
            "name": tr!("silicone.step.shrink", percent = r4(plan.shrink_pct))
        }
    })
}

/// The whole mold script: `{"note", "commands"}`.
pub fn script(plan: &SiliconePlan) -> Value {
    let (lo, hi) = (plan.block_min, plan.block_max);
    let mut cmds = vec![scale(plan)];
    cmds.push(json!({ "command": "solid.box", "params": {
        "length": r4(hi[0] - lo[0]), "width": r4(hi[1] - lo[1]), "height": r4(hi[2] - lo[2]),
        "corner": lo, "body_name": MOLD_BODY, "name": tr!("silicone.step.block")
    }}));
    cmds.push(json!({ "command": "solid.combine", "params": {
        "target": MOLD_BODY, "tools": [plan.part_body], "operation": "cut", "name": tr!("silicone.step.cavity")
    }}));
    for (i, c) in plan.cuts.iter().enumerate() {
        cmds.extend(cut_steps(i, c));
    }
    cmds.push(json!({ "command": "solid.split_body", "params": {
        "body": MOLD_BODY,
        "plane": { "origin": [0.0, 0.0, plan.parting], "normal": [0.0, 0.0, 1.0] },
        "name": tr!("silicone.step.parting")
    }}));
    for (i, k) in plan.keys.iter().enumerate() {
        let Shape::Sphere { center, radius } = k else {
            continue;
        };
        for (op, body, name) in [
            ("join", LOWER_BODY, tr!("silicone.step.key", n = i + 1)),
            ("cut", MOLD_BODY, tr!("silicone.step.seat", n = i + 1)),
        ] {
            cmds.push(json!({ "command": "solid.sphere", "params": {
                "radius": radius, "center": center, "operation": op,
                "targets": [body], "name": name
            }}));
        }
    }
    json!({
        "note": tr!(
            "silicone.script.mold",
            part = plan.part,
            material = plan.material,
            silicone = plan.mold_material,
            process = plan.process,
            percent = r4(plan.shrink_pct),
            wall = r4(plan.wall_mm),
            z = r4(plan.parting),
            body = plan.part_body,
            upper = MOLD_BODY,
            lower = LOWER_BODY
        ),
        "commands": cmds
    })
}

/// The master: the part scaled as the cavity takes it, for the void check.
pub fn part_script(plan: &SiliconePlan) -> Value {
    json!({
        "note": tr!("silicone.script.part", part = plan.part),
        "commands": [scale(plan)]
    })
}
