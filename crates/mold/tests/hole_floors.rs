//! Provenance: own geometric regressions for CamCraftLabs#627; DSM Design Guide p. 18.

mod common;

use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{V, add, scale};

fn part(name: &str) -> Brep {
    machinability::reader::load(&common::data(&format!("test-parts/{name}.brep.json")))
        .expect("fixture")
}

fn check(name: &str) -> mold::Check {
    mold::check(name, &part(name), &mold::Settings::default()).expect("check")
}

fn floor(c: &mold::Check) -> &findings::Finding {
    let found: Vec<_> = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-HOLE-FLOOR")
        .collect();
    assert_eq!(found.len(), 1, "{:?}", c.report.findings);
    found[0]
}

#[test]
fn the_four_examples_and_costly_boundary_have_the_requested_severities() {
    let thin = check("floor_thin");
    assert!(
        !thin
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-HOLE-FLOOR")
    );
    let walls: Vec<_> = thin
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-WALL")
        .collect();
    assert_eq!(walls.len(), 1, "{:?}", thin.report.findings);
    assert_eq!(walls[0].severity, Severity::WillFail);
    assert!(walls[0].what.contains("0.50 mm floor"));
    assert!(walls[0].why.text.contains("0.64 mm"));
    let note = check("floor_note");
    let f = floor(&note);
    assert_eq!(f.severity, Severity::Note);
    assert!(
        f.why
            .measured
            .as_deref()
            .is_some_and(|s| s.contains("2.50 mm (25.0%"))
    );
    assert!(
        f.why
            .limit
            .as_deref()
            .is_some_and(|s| s.contains("nominal wall 5.00 mm"))
    );
    assert_eq!(floor(&check("floor_small")).severity, Severity::Note);
    assert!(
        !check("floor_through")
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-HOLE-FLOOR")
    );
    let costly = check("floor_costly");
    assert_eq!(floor(&costly).severity, Severity::Costly);
    assert!(
        floor(&costly)
            .why
            .limit
            .as_deref()
            .is_some_and(|s| s.contains("2.00 mm (0.2 x"))
    );
    assert_eq!(floor(&check("floor_limit")).severity, Severity::Note);
}

#[test]
fn the_finding_has_a_checked_page_fixes_and_marks_the_hole_floor_and_opposite() {
    for name in ["floor_note", "floor_costly", "floor_thin"] {
        let c = check(name);
        let (index, f) = c
            .report
            .findings
            .iter()
            .enumerate()
            .find(|(_, f)| f.what.contains("mm floor"))
            .expect("floor finding");
        f.validate().expect("usable finding");
        // Floor 3, opposite 2, both half cylinders 8 and 9.
        for face in [2, 3, 8, 9] {
            assert!(
                c.marks[index].faces.contains(&face),
                "{name}: {:?}",
                c.marks[index]
            );
        }
        if name != "floor_thin" {
            assert!(
                f.why
                    .source
                    .document
                    .as_deref()
                    .is_some_and(|s| s.contains("DSM"))
            );
            assert_eq!(f.why.source.page, Some(18));
            assert_eq!(f.suggestions.len(), 3);
        }
    }
}

/// Rigid rotation about X, then translation: tests the entire check, not a fabricated group.
fn rotated(b: &mut Brep) -> V {
    let a = 0.71_f64;
    let turn = |[x, y, z]: V| [x, a.cos() * y - a.sin() * z, a.sin() * y + a.cos() * z];
    let point = |p| add(turn(p), [13.0, -9.0, 42.0]);
    for f in &mut b.faces {
        f.normal = turn(f.normal);
        f.axis = f.axis.map(turn);
        f.origin = f.origin.map(point);
        f.vertices.iter_mut().for_each(|p| *p = point(*p));
    }
    for e in &mut b.edges {
        e.a = point(e.a);
        e.b = point(e.b);
        e.mid = point(e.mid);
    }
    turn([0.0, 0.0, 1.0])
}

#[test]
fn a_rotated_hole_is_checked_from_either_pull_sign_but_not_across_the_pull() {
    let mut b = part("floor_costly");
    let pull = rotated(&mut b);
    for sign in [-1.0, 1.0] {
        let s = mold::Settings {
            pull: scale(pull, sign),
            ..mold::Settings::default()
        };
        let c = mold::check("rotated", &b, &s).expect("check");
        assert_eq!(floor(&c).severity, Severity::Costly);
        assert!(floor(&c).what.contains("1.50 mm floor"));
    }
    let s = mold::Settings {
        pull: [1.0, 0.0, 0.0],
        ..mold::Settings::default()
    };
    let c = mold::check("side core", &b, &s).expect("check");
    assert!(
        !c.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-HOLE-FLOOR")
    );
}

#[test]
fn a_counterbore_shoulder_is_not_a_floor_of_the_large_bore() {
    let c = check("pin_blind_counterbore");
    let f = floor(&c);
    assert!(
        f.what.contains("D6.00") && f.what.contains("2.00 mm floor"),
        "{}",
        f.what
    );
}

#[test]
fn a_blended_floor_reached_through_a_nonplanar_face_is_measured() {
    let mut b = part("floor_costly");
    // Replace the sharp floor joint with a conical blend from r=4.5,z=1.5
    // to r=5,z=2. The cylindrical wall ends at z=2; the floor is still z=1.5.
    for p in &mut b.faces[3].vertices {
        p[0] *= 0.9;
        p[1] *= 0.9;
    }
    for f in &mut b.faces[8..10] {
        for p in &mut f.vertices {
            if (p[2] - 1.5).abs() < 1e-6 {
                p[2] = 2.0;
            }
        }
    }
    let blend_id = b.faces.len();
    let mut blend = b.faces[3].clone();
    blend.id = blend_id;
    blend.kind = "cone".into();
    blend.vertices.clear();
    blend.triangles.clear();
    let count = 48;
    for k in 0..count {
        let a = std::f64::consts::TAU * k as f64 / count as f64;
        blend.vertices.push([4.5 * a.cos(), 4.5 * a.sin(), 1.5]);
        blend.vertices.push([5.0 * a.cos(), 5.0 * a.sin(), 2.0]);
    }
    for k in 0..count {
        let (i, j) = (2 * k, 2 * ((k + 1) % count));
        blend.triangles.extend([[i, i + 1, j + 1], [i, j + 1, j]]);
    }
    b.faces.push(blend);
    let mut joints = Vec::new();
    for e in &mut b.edges {
        if e.faces.contains(&3) && e.faces.iter().any(|f| [8, 9].contains(f)) {
            let mut inner = e.clone();
            inner.faces = vec![3, blend_id];
            joints.push(inner);
            e.faces
                .iter_mut()
                .filter(|f| **f == 3)
                .for_each(|f| *f = blend_id);
            e.mid[2] = 2.0;
        }
    }
    b.edges.extend(joints);
    let c = mold::check("blended floor", &b, &mold::Settings::default()).expect("check");
    let f = floor(&c);
    assert_eq!(f.severity, Severity::Costly);
    assert!(f.what.contains("1.50 mm floor"), "{}", f.what);
    let index = c
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == "MOLD-HOLE-FLOOR")
        .expect("floor");
    assert!(c.marks[index].faces.contains(&blend_id));
}

#[test]
fn a_sloped_opposite_face_uses_the_thinnest_sample_not_the_part_bounding_box() {
    let mut b = part("floor_note");
    // The outside bottom rises by x/10. Keep its winding and recompute its normal.
    for p in &mut b.faces[2].vertices {
        p[2] += p[0] / 10.0;
    }
    b.faces[2].normal = machinability::geom::unit([0.1, 0.0, -1.0]);
    let c = mold::check("slope", &b, &mold::Settings::default()).expect("check");
    // Under a radius-5 disc: thickness is in [2.0, 3.0], approaching 2 at +X.
    let measured = floor(&c).why.measured.as_deref().expect("measure");
    let thickness: f64 = measured
        .split_whitespace()
        .nth(1)
        .expect("mm")
        .parse()
        .expect("number");
    assert!((2.0..2.2).contains(&thickness), "{measured}");
}

#[test]
fn cli_json_includes_the_floor_measure_and_marks() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mold"))
        .args([
            "check",
            &common::data("test-parts/floor_note.brep.json"),
            "--format",
            "json",
        ])
        .output()
        .expect("CLI");
    assert!(output.status.success());
    let c: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert!(
        c["report"]["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|f| f["rule_id"] == "MOLD-HOLE-FLOOR" && f["severity"] == "note")
    );
    assert!(
        c["marks"]
            .as_array()
            .expect("marks")
            .iter()
            .any(|m| m["rule_id"] == "MOLD-HOLE-FLOOR")
    );
}

#[test]
fn a_drafted_boss_below_the_floor_keeps_the_thinner_surrounding_samples() {
    for degrees in [0.0_f64, 1.0, 2.0, 3.0, 5.0] {
        let mut b = part("floor_costly");
        let bottom = &mut b.faces[2];
        // Own closed mesh: replace the flat bottom with a square annulus,
        // four drafted boss walls and a bottom cap, preserving outward winding.
        let lower = 2.0 - 10.0 * degrees.to_radians().tan();
        bottom.vertices.extend([
            [-2.0, -2.0, 0.0],
            [-2.0, 2.0, 0.0],
            [2.0, 2.0, 0.0],
            [2.0, -2.0, 0.0],
            [-lower, -lower, -10.0],
            [-lower, lower, -10.0],
            [lower, lower, -10.0],
            [lower, -lower, -10.0],
        ]);
        bottom.triangles.clear();
        for i in 0..4 {
            let j = (i + 1) % 4;
            bottom.triangles.extend([
                [i, j, 4 + j],
                [i, 4 + j, 4 + i],
                [4 + i, 4 + j, 8 + j],
                [4 + i, 8 + j, 8 + i],
            ]);
        }
        bottom.triangles.extend([[8, 9, 10], [10, 11, 8]]);
        let c = mold::check("drafted boss", &b, &mold::Settings::default()).expect("check");
        let f = floor(&c);
        assert_eq!(f.severity, Severity::Costly, "draft {degrees}");
        assert!(
            f.what.contains("1.50 mm floor"),
            "draft {degrees}: {}",
            f.what
        );
    }
}
