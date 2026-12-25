//! A part turned about the vertical axis of its setup, and its rating to compare with the straight
//! one (CamCraftLabs#1212).
//! Provenance: our own geometry, against the crate's own analysis.
#![allow(dead_code)]

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::{Analysis, Settings, analyze};
use std::collections::BTreeMap;

/// The point or direction `v` turned `deg` degrees about the Z axis of the file.
pub fn about_z(v: V, deg: f64) -> V {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

/// The part turned `deg` degrees about the Z axis of the file: every point, normal and axis of
/// the B-rep turned with it. The volume, the face areas and the triangle indices do not change.
pub fn turn(b: &Brep, deg: f64) -> Brep {
    let point = |v: V| about_z(v, deg);
    let mut out = b.clone();
    for face in &mut out.faces {
        face.vertices = face.vertices.iter().map(|v| point(*v)).collect();
        face.normal = point(face.normal);
        face.origin = face.origin.map(point);
        face.axis = face.axis.map(point);
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (point(e.a), point(e.b), point(e.mid));
        e.normals = e.normals.map(|ns| [point(ns[0]), point(ns[1])]);
    }
    out
}

/// The findings as a sorted list of rule and severity, and the score.
pub fn signature(a: &Analysis) -> (Vec<(String, u8)>, f64) {
    let mut m: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for f in &a.report.findings {
        m.entry(f.rule_id.clone())
            .or_default()
            .push(f.severity as u8);
    }
    let mut sig: Vec<(String, u8)> = Vec::new();
    for (rule, mut sev) in m {
        sev.sort_unstable();
        sig.extend(sev.into_iter().map(move |s| (rule.clone(), s)));
    }
    sig.sort();
    (sig, a.score)
}

/// The findings of one part turned by `deg`, against the part as stored.
pub fn compare(
    base: &(Vec<(String, u8)>, f64),
    got: &(Vec<(String, u8)>, f64),
    deg: f64,
) -> Option<String> {
    if base.0 == got.0 && (base.1 - got.1).abs() <= 0.05 {
        return None;
    }
    Some(format!(
        "turned {deg} deg: straight {:?} score {:.4}, turned {:?} score {:.4}",
        base.0, base.1, got.0, got.1
    ))
}

pub fn from(directions: &[V]) -> Settings {
    Settings {
        directions: directions.to_vec(),
        ..Settings::default()
    }
}

/// The part turned `deg` degrees and rated, with the tool directions turned with it.
pub fn rated(b: &Brep, directions: &[V], deg: f64) -> Analysis {
    let turned: Vec<V> = directions.iter().map(|d| about_z(*d, deg)).collect();
    analyze("part", &turn(b, deg), &from(&turned)).expect("analysis")
}

pub fn has(a: &Analysis, rule: &str) -> bool {
    a.report.findings.iter().any(|f| f.rule_id == rule)
}
