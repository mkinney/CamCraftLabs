//! Small features: a pocket, slot or engraved line that is narrower than the smallest tool.
//! Provenance: our own geometry on the pocket floors of walls.rs; the limit is the tool set (rules.json, settings).

use crate::access::Access;
use crate::brep::Brep;
use crate::geom::Mesh;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::walls::pocket_floors;

/// One finding for each floor whose width is under the diameter of the smallest tool.
pub fn check(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    let tool = 2.0 * s.tool_min_radius;
    pocket_floors(brep, mesh, acc, s)
        .into_iter()
        .filter(|f| f.width < tool - 1e-6)
        .map(|f| {
            let mut faces = vec![f.face];
            for w in &f.walls {
                if !faces.contains(w) {
                    faces.push(*w);
                }
            }
            hit(
                rules,
                HitSpec {
                    rule: "MACH-SMALL-FEATURE",
                    severity: None,
                    what: format!(
                        "pocket, slot or engraving (floor face {}) is {:.2} mm wide and {:.2} mm deep",
                        f.face, f.width, f.depth
                    ),
                    detail: format!("face {} near {}", f.face, p3(f.at)),
                    measure: Some((
                        format!("width {:.2} mm", f.width),
                        format!("{tool} mm or more (the smallest tool)"),
                    )),
                    extra: format!(
                        "The smallest tool in the set is {tool} mm in diameter; this feature is {:.2} mm wide.",
                        f.width
                    ),
                    faces,
                    at: f.at,
                },
            )
        })
        .collect()
}
