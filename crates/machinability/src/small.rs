//! Small features: a pocket, slot or engraved line that is narrower than the smallest tool.
//! Provenance: our own geometry on the pocket floors of walls.rs; the limit is the tool set (rules.json, settings).

use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f2, face_near, tr};
use crate::walls::Floor;

/// One finding for each of `floors`, the [`crate::walls::pocket_floors`] of the part, whose width is
/// under the diameter of the smallest tool.
pub fn check(rules: &Rules, floors: &[Floor], s: &Settings) -> Vec<Hit> {
    let tool = 2.0 * s.tool_min_radius;
    floors
        .iter()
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
                    what: tr!(
                        "narrow.what",
                        face = f.face,
                        width = f2(f.width),
                        depth = f2(f.depth)
                    ),
                    detail: face_near(f.face, &p3(f.at)),
                    measure: Some((
                        tr!("narrow.measure", width = f2(f.width)),
                        tr!("narrow.limit", tool = tool),
                    )),
                    extra: tr!("narrow.why", tool = tool, width = f2(f.width)),
                    faces,
                    at: f.at,
                },
            )
        })
        .collect()
}
