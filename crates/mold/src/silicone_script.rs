//! The SolidCraft command script of a silicone mold (CamCraftLabs#236). It runs on the part
//! (`solidcraft-cli run mold.json --in part.step --out halves.step`) and uses only the commands
//! of section 6.1 of docs/decisions/226-mold-research.md: `solid.scale`, `solid.box`,
//! `solid.combine`, `solid.cylinder`, `solid.sphere` and `solid.split_body`.
//! Provenance: our own code; the parameters as SolidCraft 0.58.0 documents them.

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
            "name": format!("Shrinkage {} %", r4(plan.shrink_pct))
        }
    })
}

/// The whole mold script: `{"note", "commands"}`.
pub fn script(plan: &SiliconePlan) -> Value {
    let (lo, hi) = (plan.block_min, plan.block_max);
    let mut cmds = vec![scale(plan)];
    cmds.push(json!({ "command": "solid.box", "params": {
        "length": r4(hi[0] - lo[0]), "width": r4(hi[1] - lo[1]), "height": r4(hi[2] - lo[2]),
        "corner": lo, "body_name": MOLD_BODY, "name": "Silicone block"
    }}));
    cmds.push(json!({ "command": "solid.combine", "params": {
        "target": MOLD_BODY, "tools": [plan.part_body], "operation": "cut", "name": "Cavity"
    }}));
    for (i, c) in plan.cuts.iter().enumerate() {
        cmds.extend(cut_steps(i, c));
    }
    cmds.push(json!({ "command": "solid.split_body", "params": {
        "body": MOLD_BODY,
        "plane": { "origin": [0.0, 0.0, plan.parting], "normal": [0.0, 0.0, 1.0] },
        "name": "Parting plane"
    }}));
    for (i, k) in plan.keys.iter().enumerate() {
        let Shape::Sphere { center, radius } = k else {
            continue;
        };
        for (op, body, name) in [
            ("join", LOWER_BODY, format!("Key {}", i + 1)),
            ("cut", MOLD_BODY, format!("Key {} seat", i + 1)),
        ] {
            cmds.push(json!({ "command": "solid.sphere", "params": {
                "radius": radius, "center": center, "operation": op,
                "targets": [body], "name": name
            }}));
        }
    }
    json!({
        "note": format!(
            "CamCraftLabs#236 silicone mold for {} ({} in {}, {}, shrinkage {} %, silicone wall {} mm, parting plane at Z {}). Written by mold make; run it on the part: solidcraft-cli run <this file> --in <part.step> --out <halves.step>. The part's body must be named '{}' in SolidCraft. The upper half is '{MOLD_BODY}', the lower half with the keys '{LOWER_BODY}'.",
            plan.part, plan.material, plan.mold_material, plan.process, r4(plan.shrink_pct),
            r4(plan.wall_mm), r4(plan.parting), plan.part_body
        ),
        "commands": cmds
    })
}

/// The master: the part scaled as the cavity takes it, for the void check.
pub fn part_script(plan: &SiliconePlan) -> Value {
    json!({
        "note": format!(
            "CamCraftLabs#236: the part {} scaled as the cavity of the silicone mold takes it (the master; the void check compares the halves with it).",
            plan.part
        ),
        "commands": [scale(plan)]
    })
}
