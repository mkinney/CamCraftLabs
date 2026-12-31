//! `step::read_within` on cones, spheres and tori: every triangle of the fine mesh is as near as
//! asked to the exact surface that the STEP file gives, also on a cone that another face cuts
//! across (a sprue that meets a runner), where the triangles once ran across the cone
//! (CamCraftLabs#668). The surfaces are those of ISO 10303-42: a placement, radii and an angle.

use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use machinability_web::step;
use std::collections::HashMap;
use std::path::Path;

const FINE: f64 = 0.005;

/// A surface of revolution from the file: its kind, placement and two numbers (cone: radius and
/// half angle; torus: the two radii; sphere: radius and 0).
struct Round {
    kind: &'static str,
    o: V,
    axis: V,
    a: f64,
    b: f64,
}

impl Round {
    fn distance(&self, p: V) -> f64 {
        let d = sub(p, self.o);
        let h = dot(d, self.axis);
        let rho = len(sub(d, scale(self.axis, h)));
        match self.kind {
            "cone" => ((rho - self.a - h * self.b.tan()) * self.b.cos()).abs(),
            "torus" => ((rho - self.a).hypot(h) - self.b).abs(),
            _ => (len(d) - self.a).abs(),
        }
    }
}

/// The numbers of a record's arguments that are no `#n` reference, and the references.
fn args(text: &str) -> (Vec<f64>, Vec<u64>) {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || "+-.#".contains(c)));
    let (mut nums, mut refs) = (Vec::new(), Vec::new());
    for w in words.filter(|w| !w.is_empty()) {
        if let Some(id) = w.strip_prefix('#') {
            refs.push(id.parse().expect("a reference"));
        } else if let Ok(x) = w.parse() {
            nums.push(x);
        }
    }
    (nums, refs)
}

/// The cones, spheres and tori of a millimetre STEP file.
fn rounds(text: &str) -> Vec<Round> {
    let records: HashMap<u64, (&str, &str)> = text
        .split(';')
        .filter_map(|r| {
            let (id, rest) = r.trim().strip_prefix('#')?.split_once('=')?;
            let (kind, args) = rest.trim().split_once('(')?;
            Some((id.trim().parse().ok()?, (kind.trim(), args)))
        })
        .collect();
    let vector = |id: u64| -> V {
        let n = args(records[&id].1).0;
        [n[0], n[1], n[2]]
    };
    let mut out = Vec::new();
    for (kind, text) in records.values() {
        let kind = match *kind {
            "CONICAL_SURFACE" => "cone",
            "TOROIDAL_SURFACE" => "torus",
            "SPHERICAL_SURFACE" => "sphere",
            _ => continue,
        };
        let (nums, refs) = args(text);
        let placement = args(records[&refs[0]].1).1;
        out.push(Round {
            kind,
            o: vector(placement[0]),
            axis: unit(vector(placement[1])),
            a: nums[0],
            b: nums.get(1).copied().unwrap_or(0.0),
        });
    }
    out
}

/// The largest distance of a triangle's centre or edge middles from the surface of the face: the
/// surface of its kind that its corners are on.
fn worst(face: &Face, rounds: &[Round]) -> f64 {
    let corners = |r: &Round| {
        face.vertices
            .iter()
            .fold(0.0f64, |m, p| m.max(r.distance(*p)))
    };
    let on = rounds
        .iter()
        .filter(|r| r.kind == face.kind)
        .min_by(|a, b| corners(a).total_cmp(&corners(b)))
        .expect("the surface of the face");
    let mut worst = corners(on);
    for t in &face.triangles {
        let [a, b, c] = t.map(|i| face.vertices[i]);
        let mid = |p: V, q: V| scale(add(p, q), 0.5);
        for p in [
            scale(add(add(a, b), c), 1.0 / 3.0),
            mid(a, b),
            mid(b, c),
            mid(c, a),
        ] {
            worst = worst.max(on.distance(p));
        }
    }
    worst
}

/// Each STEP file of `dir` (under data/) that the reader takes, with its fine mesh.
fn read_all(dir: &str) -> Vec<(String, String, Brep)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(dir);
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).expect("the folder") {
        let path = e.expect("entry").path();
        if path.extension().is_some_and(|x| x == "step") {
            let text = std::fs::read_to_string(&path).expect("text");
            if let Ok(b) = step::read_within(&text, FINE) {
                out.push((path.display().to_string(), text, b));
            }
        }
    }
    out
}

#[test]
fn cones_spheres_and_tori_are_as_near_as_asked() {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut bad = Vec::new();
    for dir in ["mold/make", "mold/test-parts", "mold/solidcraft"] {
        for (name, text, b) in read_all(dir) {
            let rounds = rounds(&text);
            for f in &b.faces {
                if !matches!(f.kind.as_str(), "cone" | "sphere" | "torus") {
                    continue;
                }
                *seen.entry(f.kind.clone()).or_default() += 1;
                let w = worst(f, &rounds);
                if w > FINE * 1.01 {
                    bad.push(format!("{name} face {} ({}): {w:.4} mm", f.id, f.kind));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    assert!(
        seen["cone"] > 20 && seen["sphere"] > 1 && seen["torus"] > 1,
        "{seen:?}"
    );
}
