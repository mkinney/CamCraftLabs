//! MACH-NOT-JUDGED: a hole where the mesh of its rim, or of a round edge over it, is too coarse to
//! say anything about the way of its drill (CamCraftLabs#1617, drill_room.rs). It is named, not
//! passed over, and costs nothing.
//! Provenance: our own rule.

use super::Part;
use crate::cyl;
use crate::rules::{Hit, HitSpec, hit};
use crate::text::{f2, tr};

/// The id of the rule: a caller that says "ready" looks for it.
pub const RULE: &str = "MACH-NOT-JUDGED";

/// One finding for each such hole.
pub fn run(p: &Part) -> Result<Vec<Hit>, String> {
    let unjudged = &p.access.unjudged;
    let mut out = Vec::new();
    for g in cyl::groups(p.brep) {
        if !g.faces.iter().any(|f| unjudged.contains(f)) {
            continue;
        }
        let d = 2.0 * g.radius;
        let spec = HitSpec {
            rule: RULE,
            severity: None,
            what: tr!("unjudged.what", d = f2(d)),
            detail: crate::holes::place(d, g.centre),
            measure: None,
            extra: String::new(),
            faces: g.faces,
            at: g.centre,
        };
        let mut found = hit(p.rules, spec);
        found.points = Some(0.0);
        out.push(found);
    }
    Ok(out)
}
