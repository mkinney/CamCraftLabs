//! The undercut findings (MOLD-UNDERCUT, MOLD-STRIP, MOLD-SIDE-ACTION) from the held samples of
//! [`undercut`](crate::undercut). Connected faces that are held form one undercut. Its per cent
//! undercut, (A - B) / B x 100, is the smallest sideways move (out from the part's axis, or in
//! towards it) that frees each held sample, over the sample's distance from the axis; a move
//! whose per cent reaches [`PCT_SANITY`] is not a measure and does not count (CamCraftLabs#971).
//! An undercut that a side action frees is MOLD-SIDE-ACTION (`side_action`, CamCraftLabs#569).
//! Provenance: our own ray casting (as MACH-UNDERCUT); the per cent formula and the limits per
//! material are named in data/mold/rules.json and materials.json.

use crate::catalog::{f2, faces_near, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::Field;
use crate::side_action;
use crate::topo::{adjacency, connected, middle};
use crate::undercut::{held_faces, way_out};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};

/// The part's axis along the pull through the middle of its box: a point on it.
fn axis_point(brep: &Brep) -> V {
    let (lo, hi) = brep.bbox();
    scale(add(lo, hi), 0.5)
}

/// A freeing move whose per cent reaches this is not a measure (our own sanity bound): the per
/// cent grows past reason only when the sample sits near the part's axis or the move has to run
/// almost to it, so it does not count and the finding then says no sideways move frees it.
const PCT_SANITY: f64 = 1000.0;

/// Whether a per cent is a measure: under [`PCT_SANITY`] as the report shows it, with two
/// decimals, so that 999.996 does not read as 1000.00.
fn is_measure(pct: &f64) -> bool {
    (pct * 100.0).round() / 100.0 < PCT_SANITY
}

/// Per cent undercut of one held sample (None when no sideways move frees it).
fn strip_pct(mesh: &Mesh, p: V, n: V, out: V, pull: V, c: V, reach: f64) -> Option<f64> {
    let d = sub(p, c);
    let side = sub(d, scale(pull, dot(d, pull)));
    let r = len(side);
    if r < 1e-6 {
        return None;
    }
    let u = unit(side);
    let start = add(p, scale(n, 1e-3));
    let free = |h: f64| !mesh.blocked(add(start, scale(u, h)), out);
    let smallest = |sign: f64, top: f64| -> Option<f64> {
        let free_at = |h: f64| free(sign * h);
        if top <= 0.0 || !free_at(top) {
            return None;
        }
        let (mut lo, mut hi) = (0.0, top);
        for _ in 0..30 {
            let mid = (lo + hi) / 2.0;
            if free_at(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        Some(hi)
    };
    let outward = smallest(1.0, reach)
        .map(|h| 100.0 * h / r)
        .filter(is_measure);
    let inward = smallest(-1.0, r * 0.999)
        .filter(|h| r - h > 1e-6)
        .map(|h| 100.0 * h / (r - h))
        .filter(is_measure);
    match (outward, inward) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The undercut findings: MOLD-STRIP for an undercut the material strips off, MOLD-SIDE-ACTION
/// for one that a side action of `sides` frees, else MOLD-UNDERCUT.
#[allow(clippy::too_many_arguments)]
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    held: &[bool],
    pull: V,
    parting: f64,
    mat: (&str, &Material),
    sides: &[V],
) -> Result<Vec<Hit>, String> {
    let adj = adjacency(brep);
    let faces = held_faces(brep, field, held);
    let c = axis_point(brep);
    let (lo, hi) = brep.bbox();
    let reach = len(sub(hi, lo)) + 1.0;
    let mut out = Vec::new();
    for group in connected(&faces, &adj) {
        let mut worst: Option<f64> = Some(0.0);
        let mut points = Vec::new();
        for (i, sm) in field.samples.iter().enumerate() {
            if !held[i] || !group.contains(&sm.face) {
                continue;
            }
            points.push(sm.p);
            let way = way_out(sm.p, pull, parting);
            let pct = strip_pct(mesh, sm.p, sm.n, way, pull, c, reach);
            worst = match (worst, pct) {
                (Some(w), Some(p)) => Some(w.max(p)),
                _ => None,
            };
        }
        let at = middle(&points);
        let (id, m) = mat;
        // No strip limit from a source: nothing is stripped (the stricter reading).
        let source = m.strip_open.clone().unwrap_or_else(|| tr!("source.none"));
        let limit = match m.strip_pct {
            Some(p) => tr!("undercut.limit", percent = p, material = id),
            None => tr!("undercut.no_limit", material = id, source = source),
        };
        let strippable = m.strip_pct.is_some_and(|p| worst.is_some_and(|w| w < p));
        let measured = match worst {
            Some(w) => tr!("undercut.measure", percent = f2(w)),
            None => tr!("undercut.no_way"),
        };
        let place = faces_near(&group, at);
        let slide = if strippable {
            None
        } else {
            side_action::spec(rules, brep, mesh, field, held, &group, sides, at, &measured)?
        };
        let spec = if let Some(slide) = slide {
            slide
        } else if strippable {
            HitSpec {
                rule: "MOLD-STRIP",
                severity: None,
                what: tr!(
                    "undercut.strip.what",
                    faces = face_list(&group),
                    held = measured
                ),
                detail: place,
                measure: Some((measured, limit)),
                extra: tr!(
                    "undercut.strip.why",
                    material = m.name,
                    percent = m.strip_pct.unwrap_or(0.0)
                ),
                first_fix: None,
                faces: group,
                at,
            }
        } else {
            HitSpec {
                rule: "MOLD-UNDERCUT",
                severity: Some(Severity::WillFail),
                what: tr!("undercut.held.what", faces = face_list(&group)),
                detail: place,
                measure: Some((measured, limit)),
                extra: match m.strip_pct {
                    Some(p) => tr!("undercut.held.why", material = m.name, percent = p),
                    None => tr!("undercut.no_source.why", material = m.name, source = source),
                },
                first_fix: None,
                faces: group,
                at,
            }
        };
        out.push(hit(rules, spec));
    }
    Ok(out)
}
