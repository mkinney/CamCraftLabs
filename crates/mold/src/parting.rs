//! The default parting plane of a part whose lower edge is rounded or chamfered
//! (CamCraftLabs#971). `mold check` puts the parting plane at the part's lowest point; when the
//! lower edge of the part is rounded or chamfered, the rounding lies above that plane and curves
//! inward, so the undercut check reports it and the part reads as "cannot be made as designed".
//! A person puts the parting line at the top of the rounding, and the part molds normally. This
//! module moves the default plane there when the only thing under the first vertical wall is that
//! rounding or chamfer: the plane goes to the top of the held faces, and the check reports which
//! height was used and why. A flat-bottomed part with a sharp edge keeps the lowest point, also
//! when its walls are drafted and none is vertical ([`CHAMFER`], [`rises_above`]), and a real
//! undercut (a side hole, a hook) is not held away by the move: the check runs again at the new
//! height and reports whatever still holds.
//! Provenance: our own geometry.

use crate::catalog::tr;
use crate::sample::Field;
use crate::topo::{adjacency, connected};
use crate::undercut::{self, runs_along};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
use serde::Serialize;
use std::collections::BTreeSet;

/// Two heights this close count as the same height (mm; our own choice, the same scale as the
/// undercut check's own steps).
const SAME: f64 = 1e-6;

/// A face that leans less than this from horizontal is a bottom or a ceiling, not a chamfer (the
/// sine of the angle, about 0.06 degree: the same scale as [`runs_along`]'s tolerance).
const FLAT: f64 = 1e-3;

/// A straight face that leans less than this from the pull is a drafted wall, not a chamfer (the
/// sine of 15 degrees; our own choice, over the draft of a molded wall and under the 45 degrees
/// of a usual chamfer).
const CHAMFER: f64 = 0.258_819;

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

/// The lowest and the highest point along the pull of the faces `ids`.
fn heights(brep: &Brep, ids: &[usize], pull: V) -> (f64, f64) {
    ids.iter()
        .filter_map(|id| brep.faces.get(*id))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, pull))
        .fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)))
}

/// How far face `f` leans at most: from horizontal, and from the pull, each as the sine of the
/// angle. A plane's own normal is exact; any other face is read from its triangles.
fn lean(f: &Face, pull: V) -> (f64, f64) {
    let of = |n: V| (len(cross(n, pull)), dot(n, pull).abs());
    if f.kind == "plane" {
        return of(unit(f.normal));
    }
    f.triangles
        .iter()
        .filter_map(|t| {
            let a = *f.vertices.get(t[0])?;
            let b = *f.vertices.get(t[1])?;
            let c = *f.vertices.get(t[2])?;
            let n = cross(sub(b, a), sub(c, a));
            (len(n) > 1e-12).then(|| of(unit(n)))
        })
        .fold((0.0, 0.0), |most, l| (most.0.max(l.0), most.1.max(l.1)))
}

/// True when face `f` can be part of an edge rounding or a chamfer: not the wall of a hole (a
/// concave cylinder), not horizontal (a bottom or a ceiling), and not a drafted wall. A plane or
/// a cone is a drafted wall when it leans less than [`CHAMFER`] from the pull. A curved face is
/// one only when it also stands on the bottom (`on_bottom`): the upper part of a rounding that is
/// cut into several faces is as steep as a wall.
fn rounding_or_chamfer(f: &Face, pull: V, on_bottom: bool) -> bool {
    let (from_flat, from_pull) = lean(f, pull);
    let straight = f.kind == "plane" || f.kind == "cone";
    f.concave != Some(true)
        && from_flat > FLAT
        && (from_pull >= CHAMFER || !(straight || on_bottom))
}

/// True when a face next to the faces of `group` goes higher than `top`, the highest point of
/// them all: the wall that the rounding or chamfer leads to. A leaning side that ends at the top
/// of the part, or under a ledge, has none.
fn rises_above(brep: &Brep, adj: &[Vec<usize>], group: &[usize], top: f64, pull: V) -> bool {
    group
        .iter()
        .filter_map(|id| adj.get(*id))
        .flatten()
        .any(|id| heights(brep, &[*id], pull).1 > top + SAME)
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
    let held: BTreeSet<usize> = field
        .samples
        .iter()
        .zip(&held)
        .filter_map(|(sm, h)| h.then_some(sm.face))
        .collect();
    let mut faces = Vec::new();
    for id in held {
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        // A held face above the first vertical wall is not the rounding's business: the check
        // reports it at the raised plane too (a side hole stays found). A held face under the
        // wall must be of a rounding or a chamfer, and whole under the wall: anything else is a
        // real undercut and keeps the default plane.
        let (lo, hi) = heights(brep, &[id], pull);
        if lo >= wall - SAME {
            continue;
        }
        if hi > wall + SAME || !rounding_or_chamfer(f, pull, lo <= low + SAME) {
            return (low, None);
        }
        faces.push(id);
    }
    if faces.is_empty() {
        return (low, None);
    }
    // A rounding can be several faces, one above the other: the joined faces must together stand
    // on the bottom and lead to a wall.
    let adj = adjacency(brep);
    let mut to = low;
    for group in connected(&faces, &adj) {
        let (lo, hi) = heights(brep, &group, pull);
        if lo > low + SAME || !rises_above(brep, &adj, &group, hi, pull) {
            return (low, None);
        }
        to = to.max(hi);
    }
    (
        to,
        Some(Raised {
            from: low,
            to,
            faces,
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
