//! The short reason of each rule for the tab Fix (CamCraftLabs#1386), for someone who is new to
//! making parts. The whole reason and its source stay the rule's own: **Why?** shows them.
//! Provenance: our own wording of the reasons in data/machinability/rules.

use crate::text::t;

/// The short reason of `rule`; for a rule that has none here, the first sentence of its `why`.
pub fn short(rule: &str, why: &str) -> String {
    let id = match rule {
        "MACH-CLAMP" => "step.why.MACH-CLAMP",
        "MACH-CLOSED-FOLD" => "step.why.MACH-CLOSED-FOLD",
        "MACH-COOLANT" => "step.why.MACH-COOLANT",
        "MACH-DEEP-NARROW" => "step.why.MACH-DEEP-NARROW",
        "MACH-DEEP-RADIUS" => "step.why.MACH-DEEP-RADIUS",
        "MACH-EDGE-CHAMFER" => "step.why.MACH-EDGE-CHAMFER",
        "MACH-EDGE-ROUND" => "step.why.MACH-EDGE-ROUND",
        "MACH-FINISH" => "step.why.MACH-FINISH",
        "MACH-FREEFORM-FINISH" => "step.why.MACH-FREEFORM-FINISH",
        "MACH-HARDEN" => "step.why.MACH-HARDEN",
        "MACH-HOLD" => "step.why.MACH-HOLD",
        "MACH-HOLE-BORE" => "step.why.MACH-HOLE-BORE",
        "MACH-HOLE-CROSS" => "step.why.MACH-HOLE-CROSS",
        "MACH-HOLE-DEEP" => "step.why.MACH-HOLE-DEEP",
        "MACH-HOLE-EDGE" => "step.why.MACH-HOLE-EDGE",
        "MACH-HOLE-SLANTED" => "step.why.MACH-HOLE-SLANTED",
        "MACH-HOLE-SMALL" => "step.why.MACH-HOLE-SMALL",
        "MACH-MATERIAL" => "step.why.MACH-MATERIAL",
        "MACH-NEAR-TRAVEL" => "step.why.MACH-NEAR-TRAVEL",
        "MACH-ODD-ANGLE" => "step.why.MACH-ODD-ANGLE",
        "MACH-SHARP-CORNER" => "step.why.MACH-SHARP-CORNER",
        "MACH-SHEET-BEND" => "step.why.MACH-SHEET-BEND",
        "MACH-SHEET-HOLE" => "step.why.MACH-SHEET-HOLE",
        "MACH-SHEET-PART" => "step.why.MACH-SHEET-PART",
        "MACH-SLOT-DEPTH" => "step.why.MACH-SLOT-DEPTH",
        "MACH-SMALL-FEATURE" => "step.why.MACH-SMALL-FEATURE",
        "MACH-SMALL-RADIUS" => "step.why.MACH-SMALL-RADIUS",
        "MACH-STOCK" => "step.why.MACH-STOCK",
        "MACH-THIN-CYL-WALL" => "step.why.MACH-THIN-CYL-WALL",
        "MACH-THIN-PART" => "step.why.MACH-THIN-PART",
        "MACH-THIN-WALL" => "step.why.MACH-THIN-WALL",
        "MACH-THREAD" => "step.why.MACH-THREAD",
        "MACH-THREAD-ENGAGE" => "step.why.MACH-THREAD-ENGAGE",
        "MACH-TRAVEL" => "step.why.MACH-TRAVEL",
        "MACH-UNDERCUT" => "step.why.MACH-UNDERCUT",
        "MACH-WASTE" => "step.why.MACH-WASTE",
        _ => {
            return match why.split_once(". ") {
                Some((first, _)) => format!("{first}."),
                None => why.to_string(),
            };
        }
    };
    t(id).to_string()
}
