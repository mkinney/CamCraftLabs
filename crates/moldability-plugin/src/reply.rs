//! Versioned plugin replies; provenance: our own contract for CamCraftLabs#984.
use serde_json::{Value, json};

/// Raise on incompatible field/type/meaning changes; document them in a changelog fragment.
pub const SCHEMA: u32 = 1;

/// Versions successful entries, including refusals that returned normally.
pub fn versioned(mut reply: Value) -> Value {
    reply["schema"] = json!(SCHEMA);
    reply
}

/// A fix refused normally, without retaining geometry changes.
pub fn refused(status: &str) -> Value {
    versioned(json!({"applied": false, "status": status}))
}

/// A retained fix, including the new check of the changed design.
pub fn fixed(plan: &crate::fix::Plan, left: usize, status: &str, check: Value) -> Value {
    versioned(json!({
        "applied": true, "findings_fixed": plan.targets,
        "findings_skipped": plan.skipped, "radius": plan.radius,
        "outside_radii": plan.outside, "left_of_this_kind": left,
        "status": status, "check": check,
    }))
}

/// Adds the contract version at the host entry boundary, including panel refusals.
pub fn for_entry(entry: &str, reply: Value) -> Value {
    if matches!(entry, "check" | "check-part" | "fix-draft" | "fix-corners") {
        versioned(reply)
    } else {
        reply
    }
}
