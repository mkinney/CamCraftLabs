//! Undercuts along the pull, and whether each one can be stripped off (MOLD-UNDERCUT,
//! MOLD-STRIP). A sample above the parting plane must leave along the pull, one below it
//! against the pull; a sample that a ray from it meets the part again is held. Connected faces
//! that are held form one undercut. Its per cent undercut, (A - B) / B x 100, is measured as
//! the smallest sideways move (out from the part's axis, or in towards it) that frees each held
//! sample, over the sample's distance from the axis. An undercut that a side action frees is
//! MOLD-SIDE-ACTION (`side_action`, CamCraftLabs#569).
//! Provenance: our own ray casting (as MACH-UNDERCUT); the per cent formula and the limits per
//! material are named in data/mold/rules.json and materials.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::Field;
use crate::side_action;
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

/// How far from parallel to the way out a plane or a cylinder axis may be and still count as
/// running along it (about 0.06 degree).
const ALONG: f64 = 1e-3;
/// The most hits on a sample's own face that a ray steps past before it gives up and counts the
/// sample as held.
const OWN_HITS: usize = 16;

/// True when face `f` is a plane or a cylinder that runs along `out` (a plane with `out` in it,
/// a cylinder whose axis is `out`): a line along `out` through any of its points stays on it,
/// so the true face can never hold its own points, and its normal is square to `out`. A ray
/// from one of its samples can still meet the face's own triangles where a coarse mesh twists
/// between its edges (a small hole that a reader cuts into few, skewed triangles), and that hit
/// is the mesh, not the part. A triangle of such a face can also lie flat across its rim (three
/// points of the same boundary circle), so its normal faces against the way out; that too is
/// the mesh, not the part.
pub(crate) fn runs_along(f: &machinability::brep::Face, out: V) -> bool {
    match f.kind.as_str() {
        "plane" => dot(f.normal, out).abs() < ALONG,
        "cylinder" => f
            .axis
            .filter(|a| len(*a) > 1e-9)
            .is_some_and(|a| dot(unit(a), out).abs() > 1.0 - ALONG),
        _ => false,
    }
}

/// True when the ray from `o` along `out` meets the part, not counting the triangles of face
/// `own` (when there is one): the ray steps past those and looks on.
fn blocked_by_other(mesh: &Mesh, o: V, out: V, own: Option<usize>) -> bool {
    let Some(own) = own else {
        return mesh.blocked(o, out);
    };
    let mut from = o;
    for _ in 0..OWN_HITS {
        match mesh.hit(from, out) {
            None => return false,
            Some((t, i)) if mesh.tris.get(i).is_some_and(|tri| tri.face == own) => {
                from = add(from, scale(out, t + 1e-6));
            }
            Some(_) => return true,
        }
    }
    true
}

/// True when the mold cannot leave the sample at `p` (mesh normal `n`) along `out`. `own` is the
/// sample's face when that face runs along `out` ([`runs_along`]): then only other faces hold
/// it, and its mesh normal does not (the true normal is square to `out`).
pub(crate) fn held_at(mesh: &Mesh, p: V, n: V, out: V, own: Option<usize>) -> bool {
    (own.is_none() && dot(n, out) < -FACING)
        || blocked_by_other(mesh, add(p, scale(n, 1e-3)), out, own)
}

/// For each sample: true when the mold cannot leave it along its way out ([`held_at`]).
pub fn held(brep: &Brep, mesh: &Mesh, field: &Field, pull: V, parting: f64) -> Vec<bool> {
    field
        .samples
        .iter()
        .map(|sm| {
            let out = way_out(sm.p, pull, parting);
            let own = brep
                .faces
                .get(sm.face)
                .filter(|f| runs_along(f, out))
                .map(|_| sm.face);
            held_at(mesh, sm.p, sm.n, out, own)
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

/// The undercut findings: MOLD-STRIP for an undercut the material strips off, MOLD-SIDE-ACTION
/// for one that a side action of `sides` (unit vectors across the pull) frees, else
/// MOLD-UNDERCUT.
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
        let limit = match (m.strip_pct, &m.strip_open) {
            (Some(p), _) => format!("under {p} % for {id} to strip off"),
            (None, q) => format!(
                "no strippable undercut known for {id} ({})",
                q.as_deref().unwrap_or("no source")
            ),
        };
        let strippable = m.strip_pct.is_some_and(|p| worst.is_some_and(|w| w < p));
        let measured = match worst {
            Some(w) => format!("{w:.2} % undercut"),
            None => "no sideways move frees it".to_string(),
        };
        let place = format!("faces {} near {}", face_list(&group), p3(at));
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
                what: format!("faces {} hold the part by {measured}", face_list(&group)),
                detail: place,
                measure: Some((measured, limit)),
                extra: format!(
                    "{} takes up to {} % (A - B) / B.",
                    m.name,
                    m.strip_pct.unwrap_or(0.0)
                ),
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
                extra: match m.strip_pct {
                    Some(p) => {
                        format!("This is more than {} can be stripped over ({p} %).", m.name)
                    }
                    None => format!(
                        "No checked source gives a strippable undercut for {} ({}), so the check strips nothing.",
                        m.name,
                        m.strip_open.as_deref().unwrap_or("no source")
                    ),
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

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::Tri;

    /// A level triangle of face `face` at height `z` over the origin.
    fn cap(z: f64, face: usize) -> Tri {
        Tri {
            a: [-1.0, -1.0, z],
            b: [1.0, -1.0, z],
            c: [0.0, 1.0, z],
            n: [0.0, 0.0, 1.0],
            face,
            area: 2.0,
        }
    }

    fn mesh(tris: Vec<Tri>) -> Mesh {
        Mesh {
            tris,
            lo: [-1.0, -1.0, 0.0],
            hi: [1.0, 1.0, 2.0],
            index: Default::default(),
        }
    }

    const UP: V = [0.0, 0.0, 1.0];

    const DOWN: V = [0.0, 0.0, -1.0];

    #[test]
    fn a_flat_rim_triangle_does_not_hold_a_wall_along_the_pull() {
        // A triangle of the hole's own face laid flat across its rim: its normal faces down,
        // against the way out, and the ray from below meets only that same triangle.
        let m = mesh(vec![cap(0.0, 1)]);
        assert!(!held_at(&m, [0.0; 3], DOWN, UP, Some(1)));
        // A face that does not run along the pull keeps the normal test.
        assert!(held_at(&m, [0.0; 3], DOWN, UP, None));
    }

    #[test]
    fn a_real_overhang_still_holds_a_wall_along_the_pull() {
        let m = mesh(vec![cap(0.0, 1), cap(1.0, 3)]);
        assert!(held_at(&m, [0.0; 3], DOWN, UP, Some(1)));
    }

    #[test]
    fn another_face_just_above_the_sample_blocks_its_ray() {
        // No edge tolerance: a cap of another face 0.5 µm above the sample blocks its ray.
        let near = mesh(vec![cap(0.0005, 2)]);
        assert!(blocked_by_other(&near, [0.0; 3], UP, Some(1)));
    }

    #[test]
    fn the_wall_s_own_triangles_do_not_hold_it() {
        let m = mesh(vec![cap(0.5, 1), cap(1.5, 1)]);
        assert!(!blocked_by_other(&m, [0.0; 3], UP, Some(1)));
        assert!(blocked_by_other(&m, [0.0; 3], UP, None));
    }
}
