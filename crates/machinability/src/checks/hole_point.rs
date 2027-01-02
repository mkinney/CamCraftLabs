//! MACH-HOLE-POINT: a blind hole that ends in a cone which no common drill leaves
//! (CamCraftLabs#1619). Provenance: our own geometry (cones.rs); the angles of real drills are
//! those of Machinery's Handbook, 31st ed., p. 1063 and of Mitsubishi Materials, named in
//! data/machinability/rules/MACH-HOLE-POINT.json.

use super::Part;
use crate::cones;
use crate::rules::{Hit, HitSpec, hit};
use crate::text::{f0, f1, f2, tr};

const RULE: &str = "MACH-HOLE-POINT";

/// One finding for each such end of a hole.
pub fn run(p: &Part) -> Result<Vec<Hit>, String> {
    let holes = cones::Holes::new(p.brep);
    let mut out = Vec::new();
    for e in cones::ends(p.brep, &holes) {
        if cones::is_drill_point(e.included) {
            continue;
        }
        let d = 2.0 * e.hole.radius;
        let included = f1(e.included);
        let limit = tr!(
            "tip.odd.limit",
            low = f0(cones::POINTS.0),
            high = f0(cones::POINTS.1)
        );
        let face = e.faces.first().and_then(|f| p.brep.faces.get(*f));
        let at = face.map_or(e.hole.centre, |f| p.brep.centre(f));
        out.push(hit(
            p.rules,
            HitSpec {
                rule: RULE,
                severity: None,
                what: tr!("tip.odd.what", d = f2(d), included = included),
                detail: crate::holes::place(d, e.hole.centre),
                measure: Some((tr!("tip.odd.measure", included = included), limit)),
                extra: String::new(),
                faces: e.faces,
                at,
            },
        ));
    }
    Ok(out)
}
