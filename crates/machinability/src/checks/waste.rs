//! The share of the stock block that the part keeps (CamCraftLabs#314, MACH-WASTE): the part's
//! volume over the volume of its bounding box, the smallest block it is milled from. Below the
//! limit most of the block becomes chips.
//! Provenance: our own rule; the 15 % limit is the example value of CamCraftLabs#314.

use crate::brep::Brep;
use crate::geom::{add, scale};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};

/// Below this share of the block the part is mostly chips.
pub const MIN_KEPT: f64 = 0.15;

/// The part's volume over the volume of its bounding box (0 to 1); None for a part with no
/// volume or no box.
pub fn kept(brep: &Brep) -> Option<f64> {
    let (lo, hi) = brep.bbox();
    let block = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
    (block > 0.0 && brep.volume > 0.0).then(|| (brep.volume / block).min(1.0))
}

pub fn run(p: &crate::checks::Part) -> Result<Vec<Hit>, String> {
    Ok(check(p.rules, p.brep).into_iter().collect())
}

/// MACH-WASTE when the part keeps less than `MIN_KEPT` of its block.
pub fn check(rules: &Rules, brep: &Brep) -> Option<Hit> {
    let share = kept(brep)?;
    if share >= MIN_KEPT {
        return None;
    }
    let (lo, hi) = brep.bbox();
    let block = (hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2]);
    let at = scale(add(lo, hi), 0.5);
    let pct = share * 100.0;
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-WASTE",
            severity: None,
            what: format!(
                "the part keeps {pct:.0}% of its stock block; {:.0}% becomes chips",
                100.0 - pct
            ),
            detail: format!("whole part, centre {}", p3(at)),
            measure: Some((
                format!(
                    "part {:.0} mm3 of a {:.0} mm3 block: {pct:.1}%",
                    brep.volume, block
                ),
                format!("{:.0}% or more", MIN_KEPT * 100.0),
            )),
            extra: format!(
                "Most of the block becomes chips: {:.0}% of it.",
                100.0 - pct
            ),
            faces: Vec::new(),
            at,
        },
    ))
}
