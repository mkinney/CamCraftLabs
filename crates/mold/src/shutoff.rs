//! MOLD-DRAFT-SHUTOFF (CamCraftLabs#623): the shut-off faces of a stepped parting line, which
//! the user names, each measured by its angle to the pull. Below the hard limit core and cavity
//! steel rub at each close (costly); up to the wear limit the face molds but wears and starts
//! to flash (a note); the fixes of the rule table design to a larger angle. The check models one
//! flat parting plane, so it finds no step itself: the user marks the step faces (`--shutoff`).
//! Provenance: our own geometry; the limits and their sources (Protolabs, Xometry and two
//! design notes) are in data/mold/rules.json.

use crate::hit::{Hit, HitSpec, hit};
use crate::rules::Rules;
use crate::settings::label;
use findings::Severity;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};

const RULE: &str = "MOLD-DRAFT-SHUTOFF";
/// Triangles smaller than this (mm²) are left out: their normal is noise.
const MIN_AREA: f64 = 1e-9;
/// The share of the face's area that may lean less than the measured angle. A tessellation has
/// sliver triangles whose normal is far from the surface's (on the sprue cones of
/// data/mold/make, 0.1 deg against a true 1.2 deg), so no single triangle decides the angle.
const SHARE_BELOW: f64 = 0.25;
/// The facets of a curved face are chords, and lean less than the surface they span (a 5 deg
/// cone in 24 facets measures 4.96 deg). On such a face an angle this close under a limit
/// counts as at the limit. A flat face is measured exactly and gets no such allowance.
pub const FACET_TOLERANCE_DEG: f64 = 0.25;

/// The angle in degrees between the face and the pull that three quarters of the face's area
/// reaches (an area-weighted lower quartile over its triangles): 0 for a face along the pull,
/// 90 for a face square to it. None for a face with no triangle.
pub fn angle_to_pull(face: &Face, pull: V) -> Option<f64> {
    let p = unit(pull);
    let mut tris: Vec<(f64, f64)> = face
        .triangles
        .iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| face.vertices.get(i).copied());
            let n = cross(sub(b?, a?), sub(c?, a?));
            let area = len(n) / 2.0;
            let deg = dot(unit(n), p).abs().clamp(0.0, 1.0).asin().to_degrees();
            (area > MIN_AREA).then_some((deg, area))
        })
        .collect();
    tris.sort_by(|x, y| x.0.total_cmp(&y.0));
    let total: f64 = tris.iter().map(|t| t.1).sum();
    let mut below = 0.0;
    for (deg, area) in &tris {
        below += area;
        if below >= SHARE_BELOW * total {
            return Some(*deg);
        }
    }
    tris.last().map(|t| t.0)
}

/// How far under a limit the measured angle of `face` may be and still count as at it.
fn tolerance(face: &Face) -> f64 {
    if face.kind == "plane" {
        1e-6
    } else {
        FACET_TOLERANCE_DEG
    }
}

/// One finding for each named shut-off face with less angle than the wear limit. A face named
/// twice is checked once.
pub fn check(rules: &Rules, brep: &Brep, faces: &[usize], pull: V) -> Result<Vec<Hit>, String> {
    let least = rules.limit(RULE, "least_deg")?;
    let wear = rules.limit(RULE, "wear_deg")?;
    let design = rules.limit(RULE, "design_deg")?;
    let mut ids = faces.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let mut out = Vec::new();
    for id in &ids {
        let face = brep
            .faces
            .iter()
            .find(|f| f.id == *id)
            .ok_or(format!("shut-off face F{id} is not a face of the part"))?;
        let Some(a) = angle_to_pull(face, pull) else {
            return Err(format!("shut-off face F{id} has no surface to measure"));
        };
        let tol = tolerance(face);
        if a >= wear - tol {
            continue;
        }
        let costly = a < least - tol;
        let (severity, limit, extra) = if costly {
            (
                None,
                format!("at least {least} deg"),
                format!(
                    "The steel drags on a shut-off under {least} deg. The two design notes give {wear} deg as the floor and about {design} deg as the angle to design to."
                ),
            )
        } else {
            (
                Some(Severity::Note),
                format!("at least {wear} deg"),
                format!(
                    "It molds, but from {least} to {wear} deg the shut-off wears and starts to flash; the two design notes give {wear} deg as the floor and about {design} deg as the angle to design to. That this is a note and not costly is our own choice."
                ),
            )
        };
        let at = brep.centre(face);
        out.push(hit(
            rules,
            HitSpec {
                rule: RULE,
                severity,
                what: format!(
                    "shut-off face F{id} is at {a:.1} deg to the pull {}",
                    label(pull)
                ),
                detail: format!("face F{id} near {}", crate::hit::p3(at)),
                measure: Some((format!("{a:.1} deg"), limit)),
                extra,
                first_fix: None,
                faces: vec![*id],
                at,
            },
        ));
    }
    Ok(out)
}
