//! The rating does not depend on how the part is turned about the vertical axis of its setup
//! (CamCraftLabs#1212): every stored part, turned 30 and 45 degrees about Z, gets the same rules,
//! the same severities and the same score as the same part lying straight. Provenance: our own
//! geometry over the stored B-reps of `data/`, against the crate's own analysis.

use machinability::{Analysis, Settings, analyze};
use std::collections::BTreeMap;

/// The part turned `deg` degrees about the Z axis of the file: every point, normal and axis of
/// the B-rep turned with it. The volume, the face areas and the triangle indices do not change.
fn turn(b: &machinability::brep::Brep, deg: f64) -> machinability::brep::Brep {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    let point = |v: machinability::geom::V| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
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
fn signature(a: &Analysis) -> (Vec<(String, u8)>, f64) {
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

/// Every `*.brep.json` under `dir`, in order.
fn stored(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            stored(&p, out);
        } else if p.extension().is_some_and(|x| x == "json")
            && p.to_string_lossy().ends_with(".brep.json")
        {
            out.push(p);
        }
    }
}

/// The findings of one part turned by `deg`, against the part as stored.
fn compare(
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

#[test]
fn turned_parts_rate_as_straight() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    stored(&root, &mut paths);
    paths.sort();
    assert!(
        paths.len() >= 100,
        "only {} stored parts under {}",
        paths.len(),
        root.display()
    );
    let s = Settings::default();
    let mut fails: Vec<String> = Vec::new();
    for path in &paths {
        let text =
            std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let b = machinability::brep::Brep::from_json(&text)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let base = signature(&analyze(path.to_string_lossy().as_ref(), &b, &s).expect("analysis"));
        for deg in [30.0, 45.0] {
            let turned = turn(&b, deg);
            let got = signature(
                &analyze(path.to_string_lossy().as_ref(), &turned, &s).expect("analysis"),
            );
            if let Some(why) = compare(&base, &got, deg) {
                fails.push(format!("{}: {why}", path.display()));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
