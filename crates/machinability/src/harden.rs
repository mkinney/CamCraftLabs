//! MACH-HARDEN: shapes that crack or warp in the quench of a steel part hardened after machining.
//! Provenance: MIL-HDBK-727 p. 4-37 and Leed, Tool and Die Making Troubleshooter pp. 92-93
//! (rules.json); the 4 x section ratio and the geometry are our own.

use crate::access::Access;
use crate::brep::{Brep, edge_len};
use crate::corners::is_concave;
use crate::cyl;
use crate::geom::{Mesh, V, add, cross, len, scale};
use crate::holes;
use crate::material::Material;
use crate::rules::{HARD_BLIND, HARD_EDGE, HARD_SECTION, Hit, HitSpec, Rules, hit_with};
use crate::settings::Settings;
use crate::text::{f1, face_near, one_or, tr};
use crate::walls::samples_of;
use findings::Severity;
use std::collections::BTreeMap;

pub const RULE: &str = "MACH-HARDEN";

/// A section that joins one more than this many times as thick is reported (our own choice; the
/// sources give no number).
pub const SECTION_RATIO: f64 = 4.0;

/// The ISO group of the steels (carbon, alloy and tool steels) in materials.json.
const STEEL_GROUP: &str = "P";

/// True when the check runs: the setting is on and the material is a steel.
pub fn applies(s: &Settings, mat: &Material) -> bool {
    s.hardened && mat.group == STEEL_GROUP
}

/// The findings of a part that will be hardened: one for the sharp inside edges, one note for the
/// blind holes and one for the thin sections beside thick ones. None when the check does not apply.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    acc: &Access,
    s: &Settings,
    mat: &Material,
) -> Vec<Hit> {
    if !applies(s, mat) {
        return Vec::new();
    }
    [
        sharp_edges(rules, brep),
        blind_holes(rules, brep),
        sections(rules, brep, mesh, acc),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// An edge shorter than this (mm) is not counted (our own cutoff).
const MIN_EDGE: f64 = 0.5;

/// Two planes whose normals have a sine under this (about 1.1 degrees) are taken as parallel, so
/// the edge between them is not counted (our own cutoff).
const MIN_ANGLE_SIN: f64 = 0.02;

/// Every concave straight edge between two planes, floor edges included: MACH-SHARP-CORNER leaves
/// the floor edges out because a square end mill cuts them, but in the quench they crack.
fn sharp_edges(rules: &Rules, brep: &Brep) -> Option<Hit> {
    let mut faces = Vec::new();
    let mut at = Vec::new();
    for e in &brep.edges {
        let [f1, f2] = match e.faces.as_slice() {
            [a, b] => [*a, *b],
            _ => continue,
        };
        let (Some(a), Some(b)) = (brep.faces.get(f1), brep.faces.get(f2)) else {
            continue;
        };
        if !e.line || a.kind != "plane" || b.kind != "plane" || edge_len(e) < MIN_EDGE {
            continue;
        }
        if len(cross(a.normal, b.normal)) < MIN_ANGLE_SIN || !is_concave(a, b, e.mid) {
            continue;
        }
        for f in [f1, f2] {
            if !faces.contains(&f) {
                faces.push(f);
            }
        }
        at.push(e.mid);
    }
    let first = *at.first()?;
    let n = at.len();
    Some(hit_with(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!(
                one_or(n, "harden.edge.what.one", "harden.edge.what.other"),
                n = n
            ),
            detail: tr!("harden.edge.at", at = rules.at(first)),
            measure: Some((tr!("corner.sharp.measure"), tr!("harden.edge.limit"))),
            extra: tr!("harden.edge.why"),
            faces,
            at: first,
        },
        &[HARD_EDGE],
    ))
}

/// Blind holes, as one note: a through hole lets the quenchant flow and cools evenly.
fn blind_holes(rules: &Rules, brep: &Brep) -> Option<Hit> {
    let blind: Vec<cyl::CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole() && holes::is_blind(brep, g))
        .collect();
    let first = blind.first()?.centre;
    let n = blind.len();
    Some(hit_with(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(Severity::Note),
            what: tr!(
                one_or(n, "harden.blind.what.one", "harden.blind.what.other"),
                n = n
            ),
            detail: tr!("harden.blind.at", at = rules.at(first)),
            measure: None,
            extra: tr!("harden.blind.why"),
            faces: blind.iter().flat_map(|g| g.faces.clone()).collect(),
            at: first,
        },
        &[HARD_BLIND],
    ))
}

/// The section of the part at a surface sample: the material behind the sample, or less where a
/// chord through the middle of it along an axis is shorter.
fn section_at(mesh: &Mesh, p: V, n: V) -> Option<f64> {
    let inward = scale(n, -1.0);
    let (t, _) = mesh.hit(add(p, scale(inward, 1e-3)), inward)?;
    let t = t + 1e-3;
    let q = add(p, scale(inward, t / 2.0));
    let mut best = t;
    for d in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        if let (Some((a, _)), Some((b, _))) = (mesh.hit(q, d), mesh.hit(q, scale(d, -1.0))) {
            best = best.min(a + b);
        }
    }
    Some(best)
}

/// The section behind each face: the area-weighted median of its samples.
pub(crate) fn face_sections(brep: &Brep, mesh: &Mesh, acc: &Access) -> BTreeMap<usize, f64> {
    let mut out = BTreeMap::new();
    for f in &brep.faces {
        let mut v: Vec<(f64, f64)> = samples_of(acc, f.id)
            .into_iter()
            .filter_map(|i| {
                let sm = acc.samples.get(i)?;
                section_at(mesh, sm.p, sm.n).map(|t| (t, sm.w))
            })
            .collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let half = v.iter().map(|x| x.1).sum::<f64>() / 2.0;
        let mut run = 0.0;
        let mut median = v[v.len() - 1].0;
        for (t, w) in &v {
            run += w;
            if run >= half {
                median = *t;
                break;
            }
        }
        out.insert(f.id, median);
    }
    out
}

/// Faces whose section is less than a quarter of the section of a face they share an edge with.
fn sections(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access) -> Option<Hit> {
    let sec = face_sections(brep, mesh, acc);
    // thin face -> (its section, the thick section beside it)
    let mut thin: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for e in &brep.edges {
        let [a, b] = match e.faces.as_slice() {
            [a, b] => [*a, *b],
            _ => continue,
        };
        let (Some(&ta), Some(&tb)) = (sec.get(&a), sec.get(&b)) else {
            continue;
        };
        for (f, t, other) in [(a, ta, tb), (b, tb, ta)] {
            if t > 1e-6 && other > SECTION_RATIO * t {
                let e = thin.entry(f).or_insert((t, other));
                e.1 = e.1.max(other);
            }
        }
    }
    let (&first, &(t, thick)) = thin.iter().min_by(|x, y| x.1.0.total_cmp(&y.1.0))?;
    let n = thin.len();
    let at = brep.faces.get(first).map_or([0.0; 3], |f| brep.centre(f));
    Some(hit_with(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what: tr!(
                one_or(n, "harden.section.what.one", "harden.section.what.other"),
                thin = f1(t),
                thick = f1(thick),
                n = n
            ),
            detail: face_near(first, &rules.at(at)),
            measure: Some((
                tr!("harden.section.measure", ratio = f1(thick / t)),
                tr!("harden.section.limit", limit = SECTION_RATIO),
            )),
            extra: tr!("harden.section.why"),
            faces: thin.keys().copied().collect(),
            at,
        },
        &[HARD_SECTION],
    ))
}

#[cfg(test)]
#[path = "harden_tests.rs"]
mod tests;
