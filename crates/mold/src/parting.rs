//! The default parting plane of a part whose lower edge is rounded or chamfered
//! (CamCraftLabs#971). `mold check` puts the parting plane at the part's lowest point; when the
//! lower edge of the part is rounded or chamfered, the rounding lies above that plane and curves
//! inward, so the undercut check reports it and the part reads as "cannot be made as designed".
//! A person puts the parting line at the top of the rounding, and the part molds normally. This
//! module moves the default plane there when the only thing under the first vertical wall is that
//! rounding or chamfer: the plane goes to the top of the held faces, and the check reports which
//! height was used and why. A flat-bottomed part with a sharp edge keeps the lowest point, and a
//! real undercut (a side hole, a hook) is not held away by the move: the check runs again at the
//! new height and reports whatever still holds.
//! Provenance: our own geometry.

use crate::catalog::tr;
use crate::sample::Field;
use crate::undercut::{self, runs_along};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, dot};
use serde::Serialize;
use std::collections::BTreeSet;

/// Two heights this close count as the same height (mm; our own choice, the same scale as the
/// undercut check's own steps).
const SAME: f64 = 1e-6;

/// How far a plane's normal may be from along or across the pull and still be a chamfer: a
/// chamfer leans between the bottom and the wall, so its normal is neither square to the pull
/// nor along it (the same scale as [`runs_along`]'s tolerance).
const LEAN: f64 = 1e-3;

/// What the default parting plane was raised over: the height it would have had, the height it
/// has, and the faces of the rounding or chamfer under it.
#[derive(Debug, Clone, Serialize)]
pub struct Raised {
    /// The part's lowest point along the pull, in mm: where the default parting plane stands
    /// without the move.
    pub from: f64,
    /// The height the parting plane was raised to, in mm: the top of the rounding or chamfer.
    pub to: f64,
    /// The faces of the rounding or chamfer under the plane, by id.
    pub faces: Vec<usize>,
}

/// True when face `f` is an edge rounding or a chamfer: a curved face that is not the wall of a
/// hole (a concave cylinder), or a plane that leans between the bottom and the wall. A horizontal
/// plane (a bottom or a ceiling) and a vertical wall are not roundings or chamfers.
fn rounding_or_chamfer(f: &Face, pull: V) -> bool {
    if f.kind == "plane" {
        let d = dot(f.normal, pull).abs();
        return d > LEAN && d < 1.0 - LEAN;
    }
    f.concave != Some(true)
}

/// The parting plane of the check: `given` as it stands, or else the default ([`default`]) from
/// the part's lowest point.
pub fn of(
    brep: &Brep,
    mesh: &machinability::geom::Mesh,
    field: &Field,
    pull: V,
    given: Option<f64>,
) -> (f64, Option<Raised>) {
    if let Some(p) = given {
        return (p, None);
    }
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold(f64::MAX, f64::min);
    default(brep, mesh, field, pull, low)
}

/// The default parting plane for a part whose lowest point along the pull is `low`: the top of
/// its lower edge rounding or chamfer when that is the only thing under the first vertical wall
/// and it holds the part at the default plane, and `low` otherwise. The second result says which
/// height was used and on which faces, when the plane was raised.
pub fn default(
    brep: &Brep,
    mesh: &machinability::geom::Mesh,
    field: &Field,
    pull: V,
    low: f64,
) -> (f64, Option<Raised>) {
    // The first vertical wall: the lowest point any face running along the pull reaches. When a
    // vertical face reaches the bottom, the default stands (a flat-bottomed part, or a hole in
    // the bottom: something other than a rounding is under the first wall).
    let wall = brep
        .faces
        .iter()
        .filter(|f| runs_along(f, pull))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold(f64::MAX, f64::min);
    if wall <= low + SAME {
        return (low, None);
    }
    let held = undercut::held(brep, mesh, field, pull, low);
    let mut faces = BTreeSet::new();
    let mut to = low;
    for (sm, h) in field.samples.iter().zip(&held) {
        if !*h {
            continue;
        }
        let Some(f) = brep.faces.get(sm.face) else {
            continue;
        };
        // A held face above the first vertical wall is not the rounding's business: the check
        // reports it at the raised plane too (a side hole stays found). A held face under the
        // wall must be a rounding or a chamfer, whole under the wall and touching the bottom:
        // anything else is a real undercut and keeps the default plane.
        let heights = f
            .vertices
            .iter()
            .map(|v| dot(*v, pull))
            .fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
        if heights.0 >= wall - SAME {
            continue;
        }
        if !rounding_or_chamfer(f, pull) || heights.1 > wall + SAME || heights.0 > low + SAME {
            return (low, None);
        }
        faces.insert(sm.face);
        to = to.max(heights.1);
    }
    if faces.is_empty() {
        return (low, None);
    }
    (
        to,
        Some(Raised {
            from: low,
            to,
            faces: faces.into_iter().collect(),
        }),
    )
}

/// The note of a raised plane, for the report: which height was used and why.
pub fn raised_note(r: &Raised) -> String {
    tr!(
        "check.parting.raised",
        from = format!("{:.2}", r.from),
        to = format!("{:.2}", r.to),
        faces = r.faces.len()
    )
}
