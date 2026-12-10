//! Undercuts along the pull, and whether each one can be stripped off (MOLD-UNDERCUT,
//! MOLD-STRIP). A sample above the parting plane must leave along the pull, one below it
//! against the pull; a sample that a ray from it meets the part again is held. Connected faces
//! that are held form one undercut. Its per cent undercut, (A - B) / B x 100, is measured as
//! the smallest sideways move (out from the part's axis, or in towards it) that frees each held
//! sample, over the sample's distance from the axis.
//! Provenance: our own ray casting (as MACH-UNDERCUT); the per cent formula and the limits per
//! material are named in data/mold/rules.json and materials.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::Field;
use crate::topo::{adjacency, connected, middle};
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};

/// A normal that leans more than this against the way out is held at once (about 1 degree;
/// closer to the way out, a ray decides).
const FACING: f64 = 0.02;
/// A face counts as held when more than this share of it is held.
const HELD_SHARE: f64 = 0.02;

/// The way out of sample `p`: along the pull above the parting plane, against it below.
pub fn way_out(p: V, pull: V, parting: f64) -> V {
    if dot(p, pull) > parting + 1e-6 {
        pull
    } else {
        scale(pull, -1.0)
    }
}

/// For each sample: true when the mold cannot leave it along its way out.
pub fn held(mesh: &Mesh, field: &Field, pull: V, parting: f64) -> Vec<bool> {
    field
        .samples
        .iter()
        .map(|sm| {
            let out = way_out(sm.p, pull, parting);
            dot(sm.n, out) < -FACING || mesh.blocked(add(sm.p, scale(sm.n, 1e-3)), out)
        })
        .collect()
}

/// The faces that are held over more than HELD_SHARE of their samples.
pub fn held_faces(brep: &Brep, field: &Field, held: &[bool]) -> Vec<usize> {
    let n = brep.faces.len();
    let (mut all, mut bad) = (vec![0usize; n], vec![0usize; n]);
    for (sm, h) in field.samples.iter().zip(held) {
        if sm.face < n {
            all[sm.face] += 1;
            if *h {
                bad[sm.face] += 1;
            }
        }
    }
    (0..n)
        .filter(|&f| all[f] > 0 && bad[f] as f64 > HELD_SHARE * all[f] as f64)
        .collect()
}

/// The part's axis along the pull through the middle of its box: a point on it.
fn axis_point(brep: &Brep) -> V {
    let (lo, hi) = brep.bbox();
    scale(add(lo, hi), 0.5)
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
    let outward = smallest(1.0, reach).map(|h| 100.0 * h / r);
    let inward = smallest(-1.0, r * 0.999)
        .filter(|h| r - h > 1e-6)
        .map(|h| 100.0 * h / (r - h));
    match (outward, inward) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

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
) -> Vec<Hit> {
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
        let limit = format!("under {} % for {id} to strip off", m.strip_pct);
        let strippable = worst.is_some_and(|w| w < m.strip_pct);
        let measured = match worst {
            Some(w) => format!("{w:.2} % undercut"),
            None => "no sideways move frees it".to_string(),
        };
        let place = format!("faces {} near {}", face_list(&group), p3(at));
        let spec = if strippable {
            HitSpec {
                rule: "MOLD-STRIP",
                severity: None,
                what: format!("faces {} hold the part by {measured}", face_list(&group)),
                detail: place,
                measure: Some((measured, limit)),
                extra: format!("{} takes up to {} % (A - B) / B.", m.name, m.strip_pct),
                first_fix: None,
                faces: group,
                at,
            }
        } else {
            HitSpec {
                rule: "MOLD-UNDERCUT",
                severity: Some(Severity::WillFail),
                what: format!(
                    "faces {} cannot leave the mold along the pull",
                    face_list(&group)
                ),
                detail: place,
                measure: Some((measured, limit)),
                extra: format!(
                    "This is more than {} can be stripped over ({} %).",
                    m.name, m.strip_pct
                ),
                first_fix: None,
                faces: group,
                at,
            }
        };
        out.push(hit(rules, spec));
    }
    out
}
