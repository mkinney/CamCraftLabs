//! Workholding: a part too thin to grip in a vise, and a part with no two parallel faces to
//! clamp on (CamCraftLabs#33, web research pass).
//! Provenance: our own geometry on the B-rep faces; the grip depth and the advice come from the
//! sources named in data/machinability/rules.json (MACH-THIN-PART, MACH-CLAMP).

use crate::brep::{Brep, Face};
use crate::geom::{V, add, cross, dot, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use crate::text::{f2, tr};

fn centre(brep: &Brep) -> V {
    let (lo, hi) = brep.bbox();
    scale(add(lo, hi), 0.5)
}

/// One finding when the part's smallest size is under the grip depth a vise needs.
pub fn thin(rules: &Rules, brep: &Brep, s: &Settings) -> Option<Hit> {
    let (lo, hi) = brep.bbox();
    let size = sub(hi, lo);
    let k = (0..3).min_by(|a, b| size[*a].total_cmp(&size[*b]))?;
    let t = size[k];
    if t <= 0.0 || t >= s.min_grip - 1e-6 {
        return None;
    }
    let faces: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| f.kind == "plane" && f.normal[k].abs() > 0.9999)
        .map(|f| f.id)
        .collect();
    let axis = ["X", "Y", "Z"][k];
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-THIN-PART",
            severity: None,
            what: tr!("grip.what", t = f2(t), axis = axis),
            detail: tr!("place.whole", at = rules.at(centre(brep))),
            measure: Some((
                tr!("wall.thin.measure", t = f2(t)),
                tr!("grip.limit", grip = s.min_grip),
            )),
            extra: tr!("grip.why", grip = s.min_grip, t = f2(t)),
            faces,
            at: centre(brep),
        },
    ))
}

/// The face's vertices in a 2D frame of the plane with normal `n`: (min u, min v, max u, max v).
fn extent(f: &Face, u: V, v: V) -> [f64; 4] {
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in &f.vertices {
        let (a, b) = (dot(*p, u), dot(*p, v));
        r = [r[0].min(a), r[1].min(b), r[2].max(a), r[3].max(b)];
    }
    r
}

/// True when the part has two planar faces that face apart (outward normals opposite), and
/// the area where they overlap, seen along the normal, is at least `grip` by `grip`.
pub fn has_clamp_pair(brep: &Brep, grip: f64) -> bool {
    let planes: Vec<&Face> = brep
        .faces
        .iter()
        .filter(|f| f.kind == "plane" && !f.vertices.is_empty())
        .collect();
    for (i, a) in planes.iter().enumerate() {
        for b in &planes[i + 1..] {
            if dot(a.normal, b.normal) > -0.9999 {
                continue;
            }
            // b must lie behind a (the faces face apart, like the two sides of a block)
            if dot(sub(brep.centre(b), brep.centre(a)), a.normal) > -1e-6 {
                continue;
            }
            let r = if a.normal[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let u = unit(cross(a.normal, r));
            let v = cross(a.normal, u);
            let (ea, eb) = (extent(a, u, v), extent(b, u, v));
            let du = ea[2].min(eb[2]) - ea[0].max(eb[0]);
            let dv = ea[3].min(eb[3]) - ea[1].max(eb[1]);
            if du >= grip - 1e-6 && dv >= grip - 1e-6 {
                return true;
            }
        }
    }
    false
}

/// One finding when no pair of parallel faces can be gripped.
pub fn clamp(rules: &Rules, brep: &Brep, s: &Settings) -> Option<Hit> {
    if has_clamp_pair(brep, s.min_grip) {
        return None;
    }
    let at = centre(brep);
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-CLAMP",
            severity: None,
            what: tr!("clamp.what"),
            detail: tr!("place.whole", at = rules.at(at)),
            measure: Some((tr!("clamp.measure"), tr!("clamp.limit", grip = s.min_grip))),
            extra: String::new(),
            faces: Vec::new(),
            at,
        },
    ))
}
