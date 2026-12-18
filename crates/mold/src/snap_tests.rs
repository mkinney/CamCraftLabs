//! Tests of MOLD-SNAP (CamCraftLabs#615) on hand-made arms: a straight arm of thickness h along
//! +X from its root at x = 0 to its tip at x = L, 6 mm wide in Y, with a hook 3 mm long at the
//! tip that stands Y mm out in +Z.

use super::*;
use crate::rules::rules;

const W: f64 = 6.0;

fn plane(id: usize, normal: V, area: f64, vertices: Vec<V>) -> Face {
    Face {
        id,
        kind: "plane".into(),
        area,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles: Vec::new(),
    }
}

/// The arm's faces F0 to F6 (the root end is joined to the wall and is not a face). `turn`
/// maps (x, y, z) to the part's axes, so that the same arm can lie another way.
fn arm(l: f64, h: f64, y: f64, turn: fn(V) -> V) -> Brep {
    let t = |p: [f64; 3]| turn(p);
    let rect = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| vec![t(a), t(b), t(c), t(d)];
    let side = |w: f64| {
        [
            [0.0, w, 0.0],
            [l, w, 0.0],
            [l, w, h + y],
            [l - 3.0, w, h + y],
            [l - 3.0, w, h],
            [0.0, w, h],
        ]
        .map(t)
        .to_vec()
    };
    let side_area = l * h + 3.0 * y;
    let faces = vec![
        plane(
            0,
            t([0.0, 0.0, -1.0]),
            l * W,
            rect([0.0, 0.0, 0.0], [l, 0.0, 0.0], [l, W, 0.0], [0.0, W, 0.0]),
        ),
        plane(
            1,
            t([0.0, 0.0, 1.0]),
            (l - 3.0) * W,
            rect(
                [0.0, 0.0, h],
                [l - 3.0, 0.0, h],
                [l - 3.0, W, h],
                [0.0, W, h],
            ),
        ),
        plane(
            2,
            t([0.0, 0.0, 1.0]),
            3.0 * W,
            rect(
                [l - 3.0, 0.0, h + y],
                [l, 0.0, h + y],
                [l, W, h + y],
                [l - 3.0, W, h + y],
            ),
        ),
        plane(
            3,
            t([-1.0, 0.0, 0.0]),
            y * W,
            rect(
                [l - 3.0, 0.0, h],
                [l - 3.0, W, h],
                [l - 3.0, W, h + y],
                [l - 3.0, 0.0, h + y],
            ),
        ),
        plane(
            4,
            t([1.0, 0.0, 0.0]),
            (h + y) * W,
            rect([l, 0.0, 0.0], [l, W, 0.0], [l, W, h + y], [l, 0.0, h + y]),
        ),
        plane(5, t([0.0, -1.0, 0.0]), side_area, side(0.0)),
        plane(6, t([0.0, 1.0, 0.0]), side_area, side(W)),
    ];
    Brep {
        volume: l * W * h + 3.0 * W * y,
        faces,
        edges: Vec::new(),
    }
}

fn same(p: V) -> V {
    p
}

/// The arm along +Y, bending in X: (x, y, z) -> (z, x, y).
fn turned(p: V) -> V {
    [p[2], p[0], p[1]]
}

const ALL: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];

fn strain_of(l: f64) -> (Arm, f64) {
    let a = measure(&arm(l, 2.0, 1.5, same), &ALL).expect("measure");
    (a, a.strain_pct())
}

#[test]
fn the_arm_is_measured_from_its_faces() {
    for turn in [same as fn(V) -> V, turned] {
        let a = measure(&arm(15.0, 2.0, 1.5, turn), &ALL).expect("measure");
        assert!((a.length - 15.0).abs() < 1e-9, "{a:?}");
        assert!((a.thickness - 2.0).abs() < 1e-9, "{a:?}");
        assert!((a.overlap - 1.5).abs() < 1e-9, "{a:?}");
    }
}

#[test]
fn the_three_lengths_of_the_issue_give_its_strains_and_verdicts_in_abs() {
    let r = rules().expect("rules");
    let lim = limits(&r, "abs").expect("limits");
    assert_eq!(lim.map(|l| l.0), Some(1.8));
    assert!(lim.is_some_and(|l| (l.1 - 1.08).abs() < 1e-9), "{lim:?}");
    // L = 15: 2.0 %, over the 1.8 % of one assembly.
    let (_, s) = strain_of(15.0);
    assert!((s - 2.0).abs() < 1e-9, "{s}");
    assert_eq!(judge(s, lim).0, Severity::WillFail);
    // L = 20: 1.13 %, one assembly only (repeated use 1.08 %).
    let (_, s) = strain_of(20.0);
    assert!((s - 1.125).abs() < 1e-9, "{s}");
    assert_eq!(
        judge(s, lim),
        (
            Severity::Note,
            "for one assembly only, not for repeated use"
        )
    );
    // L = 22: 0.93 %, passes both.
    let (_, s) = strain_of(22.0);
    assert!((s - 0.9297).abs() < 1e-3, "{s}");
    assert_eq!(
        judge(s, lim),
        (Severity::Note, "for one assembly and for repeated use")
    );
}

#[test]
fn a_plastic_with_no_cited_limit_shows_the_strain_and_no_limit() {
    let r = rules().expect("rules");
    for m in ["pp", "hdpe", "ldpe", "ps"] {
        assert_eq!(limits(&r, m).expect("limits"), None, "{m}");
    }
    let hits = check(&r, &arm(15.0, 2.0, 1.5, same), &[ALL.to_vec()], "pp").expect("check");
    assert_eq!(hits.len(), 1);
    let f = &hits[0].finding;
    assert_eq!(f.severity, Severity::Note);
    assert!(f.what.contains("strain 2.00 %"), "{}", f.what);
    assert!(f.what.contains("no strain limit is known"), "{}", f.what);
    assert_eq!(f.why.limit.as_deref(), Some("no cited limit for pp"));
}

#[test]
fn the_finding_shows_l_h_y_strain_and_limit_and_marks_the_arm() {
    let r = rules().expect("rules");
    let hits = check(&r, &arm(15.0, 2.0, 1.5, same), &[ALL.to_vec()], "abs").expect("check");
    let f = &hits[0].finding;
    assert_eq!(f.rule_id, "MOLD-SNAP");
    assert_eq!(f.severity, Severity::WillFail);
    let measured = f.why.measured.clone().unwrap_or_default();
    for want in ["strain 2.00 %", "L 15.0 mm", "h 2.00 mm", "Y 1.50 mm"] {
        assert!(measured.contains(want), "{want}: {measured}");
    }
    let limit = f.why.limit.clone().unwrap_or_default();
    assert!(limit.contains("1.8 % for one assembly"), "{limit}");
    assert!(limit.contains("1.08 % for repeated use"), "{limit}");
    let doc = f.why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("Ticona") && doc.contains("67"), "{doc}");
    assert!(doc.contains("Bayer") && doc.contains("86"), "{doc}");
    assert_eq!(hits[0].faces, ALL.to_vec());
}

#[test]
fn a_bad_pick_is_refused_with_its_reason() {
    let r = rules().expect("rules");
    let b = arm(15.0, 2.0, 1.5, same);
    let e = check(&r, &b, &[vec![0, 99]], "abs").expect_err("no face 99");
    assert!(e.contains("no face F99"), "{e}");
    let e = measure(&b, &[]).expect_err("nothing picked");
    assert!(e.contains("pick the faces"), "{e}");
    // An arm with no hook: as thick at the tip as at the root.
    let e = measure(&arm(15.0, 2.0, 0.0, same), &ALL).expect_err("no hook");
    assert!(e.contains("no hook"), "{e}");
    // One flat face only: no direction along the arm.
    let e = measure(&b, &[0]).expect_err("one face");
    assert!(e.contains("no flat face across"), "{e}");
}

#[test]
fn every_strain_limit_of_the_code_is_in_the_table() {
    let r = rules().expect("rules");
    for (m, _) in STRAIN_KEYS {
        let lim = limits(&r, m).expect("limits");
        assert!(lim.is_some_and(|(once, many)| many < once), "{m}: {lim:?}");
    }
}

#[test]
fn the_part_check_runs_the_picked_arms_and_refuses_a_face_the_part_lacks() {
    let path = format!(
        "{}/../../data/mold/parts/strip.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let s = crate::Settings {
        snap_arms: vec![vec![9999]],
        ..crate::Settings::default()
    };
    let e = crate::check_file(&path, &s).expect_err("no face F9999");
    assert!(e.contains("no face F9999"), "{e}");
    let none = crate::check_file(&path, &crate::Settings::default()).expect("check");
    assert!(none.report.findings.iter().all(|f| f.rule_id != RULE));
}

#[test]
fn snap_arms_are_read_as_face_lists() {
    use crate::settings::parse_snap_arms;
    assert_eq!(
        parse_snap_arms("F3,F4,F5;9,10").expect("arms"),
        vec![vec![3, 4, 5], vec![9, 10]]
    );
    assert!(parse_snap_arms(" ").expect("none").is_empty());
    assert!(parse_snap_arms("F3,x").is_err());
}
