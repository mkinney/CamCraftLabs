//! MOLD-DRAFT-SHUTOFF (CamCraftLabs#623) on curved and real tessellations: a cone frustum at the
//! limits, the sprue cones of the stored molds (their sliver triangles), a face named twice, and
//! `mold make`, which plans one flat parting plane and so refuses shut-off faces.

mod make_common;

use machinability::brep::{Brep, Face};
use machinability::geom::{cross, len, sub};
use machinability::reader;
use make_common::{data, part, settings};
use mold::make::make;
use mold::{rules, shutoff};

const PULL: [f64; 3] = [0.0, 0.0, 1.0];

/// A cone frustum 10 mm high, radius 20 at the bottom, whose wall leans `deg` from the pull,
/// in `n` facets around, each a quad split into two triangles.
fn cone(deg: f64, n: usize) -> Brep {
    let (r0, h) = (20.0, 10.0);
    let r1 = r0 - h * deg.to_radians().tan();
    let ring = |r: f64, z: f64, k: usize| {
        let t = std::f64::consts::TAU * k as f64 / n as f64;
        [r * t.cos(), r * t.sin(), z]
    };
    let mut f = Face {
        tolerance: 0.0,
        id: 0,
        kind: "cone".into(),
        area: 0.0,
        normal: [1.0, 0.0, 0.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for k in 0..n {
        let (a, b) = (ring(r0, 0.0, k), ring(r0, 0.0, k + 1));
        let (c, d) = (ring(r1, h, k + 1), ring(r1, h, k));
        for t in [[a, b, c], [a, c, d]] {
            f.area += len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
            let at = f.vertices.len();
            f.vertices.extend(t);
            f.triangles.push([at, at + 1, at + 2]);
        }
    }
    Brep {
        volume: 0.0,
        faces: vec![f],
        edges: Vec::new(),
    }
}

fn severities(b: &Brep, faces: &[usize]) -> Vec<findings::Severity> {
    let r = rules::rules().expect("rules");
    shutoff::check(&r, b, faces, PULL)
        .expect("check")
        .iter()
        .map(|h| h.finding.severity)
        .collect()
}

#[test]
fn a_tessellated_cone_at_a_limit_counts_as_at_it() {
    use findings::Severity::{Costly, Note};
    for n in [12, 24, 48, 96] {
        assert_eq!(severities(&cone(5.0, n), &[0]), vec![], "5 deg, {n}");
        assert_eq!(severities(&cone(3.0, n), &[0]), vec![Note], "3 deg, {n}");
        assert_eq!(severities(&cone(4.0, n), &[0]), vec![Note], "4 deg, {n}");
        assert_eq!(
            severities(&cone(2.5, n), &[0]),
            vec![Costly],
            "2.5 deg, {n}"
        );
        assert_eq!(severities(&cone(5.5, n), &[0]), vec![], "5.5 deg, {n}");
    }
}

#[test]
fn sliver_triangles_do_not_decide_the_angle() {
    // The sprue cones of the stored molds, with the half angle of the STEP file beside each.
    for (mold, face, deg) in [
        ("draft-tormach", 7, 1.20),
        ("boss-pim", 5, 1.20),
        ("epoxy-clean", 7, 1.20),
        ("clean-morgan", 7, 1.20),
        ("thick-zamak", 31, 0.46),
        ("thick-permanent", 31, 0.46),
    ] {
        let b = reader::load(&data(&format!("make/{mold}.halves.brep.json"))).expect("mesh");
        let f = b.faces.iter().find(|f| f.id == face).expect("face");
        let a = shutoff::angle_to_pull(f, PULL).expect("angle");
        assert!((a - deg).abs() < 0.05, "{mold} F{face}: {a} against {deg}");
    }
}

#[test]
fn a_face_named_twice_gives_one_finding() {
    assert_eq!(severities(&cone(1.0, 24), &[0, 0]).len(), 1);
}

#[test]
fn mold_make_refuses_a_stepped_parting_line() {
    let mut s = settings("clean", "tormach", "pp", false);
    s.check.shutoff_faces = vec![0];
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("refused");
    assert!(
        e.contains("one flat plane") && e.contains("shut-off faces"),
        "{e}"
    );
    s.check.shutoff_faces.clear();
    assert!(make("clean.brep.json", &part("clean"), &s).is_ok());
}
