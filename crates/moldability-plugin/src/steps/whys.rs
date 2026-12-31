//! The short reason of each rule for the tab Fix (CamCraftLabs#1386), for someone who is new to
//! molding. The whole reason and its source stay the rule's own: **Why?** shows them.
//! Provenance: our own wording of the reasons in data/mold/rules.

use crate::text::t;
use machinability::text::full_stop;

/// A plain name for a rule whose title does not say what is wrong to someone who is new.
pub fn title(rule: &str) -> Option<&'static str> {
    Some(t(match rule {
        "MOLD-CORNER" => "step.title.mold-corner",
        "MOLD-DRAFT" => "step.title.mold-draft",
        "MOLD-HINGE" => "step.title.mold-hinge",
        "MOLD-HOLE-FLOOR" => "step.title.mold-hole-floor",
        "MOLD-THREAD" => "step.title.mold-thread",
        "MOLD-UNDERCUT" => "step.title.mold-undercut",
        "MOLD-WALL" => "step.title.mold-wall",
        _ => return None,
    }))
}

/// The short reason of `rule`; for a rule that has none here, the first sentence of its `why`.
/// MOLD-SHOT refuses in both directions: `shot_under` is a shot below the machine's range.
pub fn short(rule: &str, why: &str, shot_under: bool) -> String {
    let id = match rule {
        "CAST-CORED-HOLE" => "step.why.cast-cored-hole",
        "CAST-DRAFT" => "step.why.cast-draft",
        "CAST-DRAFT-SAND" => "step.why.cast-draft-sand",
        "CAST-FILLET" => "step.why.cast-fillet",
        "CAST-JUNCTION" => "step.why.cast-junction",
        "CAST-WALL" => "step.why.cast-wall",
        "MOLD-BOSS" => "step.why.mold-boss",
        "MOLD-BOSS-GAP" => "step.why.mold-boss-gap",
        "MOLD-CLAMP" => "step.why.mold-clamp",
        "MOLD-CORE-PIN" => "step.why.mold-core-pin",
        "MOLD-CORNER" => "step.why.mold-corner",
        "MOLD-DRAFT" => "step.why.mold-draft",
        "MOLD-DRAFT-SHUTOFF" => "step.why.mold-draft-shutoff",
        "MOLD-DRAFT-TEXTURE" => "step.why.mold-draft-texture",
        "MOLD-FLOW" => "step.why.mold-flow",
        "MOLD-GUSSET" => "step.why.mold-gusset",
        "MOLD-HINGE" => "step.why.mold-hinge",
        "MOLD-HOLE-EDGE" => "step.why.mold-hole-edge",
        "MOLD-HOLE-FLOOR" => "step.why.mold-hole-floor",
        "MOLD-RIB" => "step.why.mold-rib",
        "MOLD-RIB-TIP" => "step.why.mold-rib-tip",
        "MOLD-SHOT" if shot_under => "step.why.mold-shot-small",
        "MOLD-SHOT" => "step.why.mold-shot",
        "MOLD-SIDE-ACTION" => "step.why.mold-side-action",
        "MOLD-SIZE" => "step.why.mold-size",
        "MOLD-SNAP" => "step.why.mold-snap",
        "MOLD-SNAP-ROOT" => "step.why.mold-snap-root",
        "MOLD-STRIP" => "step.why.mold-strip",
        "MOLD-THICK" => "step.why.mold-thick",
        "MOLD-THREAD" => "step.why.mold-thread",
        "MOLD-UNDERCUT" => "step.why.mold-undercut",
        "MOLD-WALL" => "step.why.mold-wall",
        "MOLD-WALL-UNIFORM" => "step.why.mold-wall-uniform",
        "MOLD-WALL-VAR" => "step.why.mold-wall-var",
        "ROTO-ANGLE" => "step.why.roto-angle",
        "ROTO-BOSS" => "step.why.roto-boss",
        "ROTO-CORNER" => "step.why.roto-corner",
        "ROTO-PASSAGE" => "step.why.roto-passage",
        "ROTO-WALL" => "step.why.roto-wall",
        "RUBBER-CORNER" => "step.why.rubber-corner",
        "RUBBER-HOLE" => "step.why.rubber-hole",
        "RUBBER-KNIFE-EDGE" => "step.why.rubber-knife-edge",
        "RUBBER-PARTING-EDGE" => "step.why.rubber-parting-edge",
        "RUBBER-UNDERCUT" => "step.why.rubber-undercut",
        _ => {
            let stop = full_stop();
            // Japanese and Chinese write no space after the stop.
            let space = if stop == '。' { "" } else { " " };
            return match why.split_once(&format!("{stop}{space}")) {
                Some((first, _)) => format!("{first}{stop}"),
                None => why.to_string(),
            };
        }
    };
    t(id).to_string()
}
