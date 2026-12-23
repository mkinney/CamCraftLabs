//! MOLD-DRAFT-SHUTOFF (CamCraftLabs#623): the shut-off face of a stepped parting line that the
//! user marks, on a block 80 x 50 x 20 in ABS whose top steps up 6 mm halfway along X. The step
//! face leans from the pull by the angle under test.

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use mold::render_cli::check_option;
use mold::{Settings, check, rules, shutoff};

/// The id of the step face in `stepped`.
const STEP: usize = 3;

fn face(id: usize, normal: V, tris: Vec<[V; 3]>) -> Face {
    let mut f = Face {
        tolerance: 0.0,
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for t in tris {
        f.area += len(cross(sub(t[1], t[0]), sub(t[2], t[0]))) / 2.0;
        let at = f.vertices.len();
        f.vertices.extend(t);
        f.triangles.push([at, at + 1, at + 2]);
    }
    f
}

/// The block with its step face at `deg` from the pull (+Z): the profile in X and Z, counter-
/// clockwise, drawn 50 mm along Y. Face ids: the six sides in profile order, then the two ends.
fn stepped(deg: f64) -> Brep {
    let run = 6.0 * deg.to_radians().tan();
    let prof = [
        (0.0, 0.0),
        (80.0, 0.0),
        (80.0, 20.0),
        (40.0 + run, 20.0),
        (40.0, 14.0),
        (0.0, 14.0),
    ];
    let at = |i: usize, y: f64| {
        let (x, z) = prof[i % prof.len()];
        [x, y, z]
    };
    let mut faces = Vec::new();
    for i in 0..prof.len() {
        let (a, b, c, d) = (at(i, 0.0), at(i + 1, 0.0), at(i + 1, 50.0), at(i, 50.0));
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let n = [dz, 0.0, -dx].map(|v| v / dx.hypot(dz));
        faces.push(face(i, n, vec![[a, d, c], [a, c, b]]));
    }
    // The ends, fanned from (80, 0), which sees the whole profile.
    let fan = |y: f64, flip: bool| -> Vec<[V; 3]> {
        (2..prof.len())
            .map(|k| {
                let (p, q, r) = (at(1, y), at(k, y), at(k + 1, y));
                if flip { [p, r, q] } else { [p, q, r] }
            })
            .collect()
    };
    faces.push(face(6, [0.0, -1.0, 0.0], fan(0.0, false)));
    faces.push(face(7, [0.0, 1.0, 0.0], fan(50.0, true)));
    let area = 80.0 * 14.0 + (40.0 - run / 2.0) * 6.0;
    Brep {
        volume: area * 50.0,
        faces,
        edges: Vec::new(),
    }
}

fn abs(shutoff: &[usize]) -> Settings {
    Settings {
        material: "abs".into(),
        shutoff_faces: shutoff.to_vec(),
        ..Settings::default()
    }
}

fn shutoff_findings(b: &Brep, s: &Settings) -> Vec<findings::Finding> {
    let c = check("stepped", b, s).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "MOLD-DRAFT-SHUTOFF")
        .collect()
}

#[test]
fn the_step_face_is_measured_by_its_angle_to_the_pull() {
    for deg in [1.0, 4.0, 7.0] {
        let b = stepped(deg);
        let a = shutoff::angle_to_pull(&b.faces[STEP], [0.0, 0.0, 1.0]).expect("angle");
        assert!((a - deg).abs() < 1e-9, "{deg}: {a}");
    }
    let flat = shutoff::angle_to_pull(&stepped(1.0).faces[0], [0.0, 0.0, 1.0]);
    assert!(flat.is_some_and(|a| (a - 90.0).abs() < 1e-9), "{flat:?}");
}

#[test]
fn a_step_face_at_one_degree_is_costly_with_its_angle_and_limit() {
    let f = shutoff_findings(&stepped(1.0), &abs(&[STEP]));
    assert_eq!(f.len(), 1, "{f:?}");
    let f = &f[0];
    assert_eq!(f.severity, findings::Severity::Costly);
    assert!(
        f.what.contains("F3") && f.what.contains("1.0 deg"),
        "{}",
        f.what
    );
    assert_eq!(
        (f.why.measured.as_deref(), f.why.limit.as_deref()),
        (Some("1.0 deg"), Some("at least 3 deg"))
    );
    assert!(
        f.suggestions[0].fix.contains("7 deg"),
        "{:?}",
        f.suggestions
    );
    let doc = f.why.source.document.clone().unwrap_or_default();
    assert!(
        doc.contains("PDF p. 1")
            && doc.contains("section Parting lines")
            && !doc.contains("p. section"),
        "{doc}"
    );
}

#[test]
fn a_step_face_at_four_degrees_is_a_note() {
    let f = shutoff_findings(&stepped(4.0), &abs(&[STEP]));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, findings::Severity::Note);
    assert_eq!(
        (f[0].why.measured.as_deref(), f[0].why.limit.as_deref()),
        (Some("4.0 deg"), Some("at least 5 deg"))
    );
}

#[test]
fn a_step_face_at_seven_degrees_and_a_flat_parting_line_pass() {
    assert!(shutoff_findings(&stepped(7.0), &abs(&[STEP])).is_empty());
    // No shut-off face named: a flat parting line, nothing to measure.
    assert!(shutoff_findings(&stepped(1.0), &abs(&[])).is_empty());
}

#[test]
fn a_marked_shut_off_face_is_not_also_a_draft_finding() {
    // At 0.3 deg the step face is under the outside draft limit (0.5 deg) too.
    let in_draft = |c: &mold::Check| {
        marks_of(c, "MOLD-DRAFT")
            .iter()
            .any(|faces| faces.contains(&STEP))
    };
    let unmarked = check("stepped", &stepped(0.3), &abs(&[])).expect("check");
    assert!(in_draft(&unmarked), "unmarked, the step is a draft finding");
    let marked = check("stepped", &stepped(0.3), &abs(&[STEP])).expect("check");
    assert!(!in_draft(&marked));
    let mark = marks_of(&marked, "MOLD-DRAFT-SHUTOFF");
    assert_eq!(mark, vec![vec![STEP]], "the panel marks the shut-off face");
}

#[test]
fn a_marked_textured_face_keeps_its_texture_draft_check() {
    // 0.1 mm of texture on the step face asks more than the shut-off rule's 5 deg.
    let textured = |shutoff: &[usize]| Settings {
        texture_depth: Some(0.1),
        texture_faces: vec![STEP],
        ..abs(shutoff)
    };
    let in_texture = |c: &mold::Check| {
        marks_of(c, "MOLD-DRAFT-TEXTURE")
            .iter()
            .any(|faces| faces.contains(&STEP))
    };
    let unmarked = check("stepped", &stepped(5.5), &textured(&[])).expect("check");
    assert!(in_texture(&unmarked), "unmarked, the texture asks more");
    let marked = check("stepped", &stepped(5.5), &textured(&[STEP])).expect("check");
    assert!(in_texture(&marked), "marked, the texture check stays");
    assert!(marks_of(&marked, "MOLD-DRAFT-SHUTOFF").is_empty());
}

fn marks_of(c: &mold::Check, rule: &str) -> Vec<Vec<usize>> {
    c.marks
        .iter()
        .filter(|m| m.rule_id == rule)
        .map(|m| m.faces.clone())
        .collect()
}

#[test]
fn a_bad_shut_off_face_or_a_casting_process_is_refused() {
    let e = check("stepped", &stepped(1.0), &abs(&[99])).expect_err("no face 99");
    assert!(e.contains("shut-off face F99"), "{e}");
    let cast = Settings {
        process: "gravity-sand".into(),
        material: "aluminium-a356".into(),
        shutoff_faces: vec![STEP],
        ..Settings::default()
    };
    let e = check("stepped", &stepped(1.0), &cast).expect_err("injection only");
    assert!(
        e.contains("shut-off faces") && e.contains("injection"),
        "{e}"
    );
}

#[test]
fn the_cli_reads_the_shut_off_faces() {
    let mut s = Settings::default();
    let args = ["F3,F7".to_string()];
    assert_eq!(
        check_option("--shutoff", &mut args.iter(), &mut s),
        Ok(true)
    );
    assert_eq!(s.shutoff_faces, vec![3, 7]);
    let bad = ["top".to_string()];
    assert!(check_option("--shutoff", &mut bad.iter(), &mut s).is_err());
}

#[test]
fn the_limits_are_in_the_rule_table() {
    let r = rules::rules().expect("rules");
    let l = |k: &str| r.limit("MOLD-DRAFT-SHUTOFF", k).expect(k);
    assert_eq!(
        (l("least_deg"), l("wear_deg"), l("design_deg")),
        (3.0, 5.0, 7.0)
    );
    assert!(
        r.rules["MOLD-DRAFT-SHUTOFF"]
            .numbers
            .contains("our own choice")
    );
}
