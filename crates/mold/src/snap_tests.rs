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

/// The arm's faces F0 to F6 (the root end is joined to the wall and is not a face). `l` is the
/// length L from the root (x = 0) to where the hook starts; the hook is 3 mm long after it, so
/// the free tip is at x = l + 3. `turn` maps (x, y, z) to the part's axes, so that the same arm
/// can lie another way. `x0` is where the broad face F0 starts: it is 0 for an arm alone, and
/// less than 0 when F0 goes on into the wall that the arm stands on.
fn build(l: f64, h: f64, y: f64, w: f64, x0: f64, turn: fn(V) -> V) -> Brep {
    let tip = l + 3.0;
    let t = |p: [f64; 3]| turn(p);
    let rect = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| vec![t(a), t(b), t(c), t(d)];
    let side = |s: f64| {
        [
            [0.0, s, 0.0],
            [tip, s, 0.0],
            [tip, s, h + y],
            [l, s, h + y],
            [l, s, h],
            [0.0, s, h],
        ]
        .map(t)
        .to_vec()
    };
    let side_area = l * h + 3.0 * (h + y);
    let faces = vec![
        plane(
            0,
            t([0.0, 0.0, -1.0]),
            (tip - x0) * w,
            rect([x0, 0.0, 0.0], [tip, 0.0, 0.0], [tip, w, 0.0], [x0, w, 0.0]),
        ),
        plane(
            1,
            t([0.0, 0.0, 1.0]),
            l * w,
            rect([0.0, 0.0, h], [l, 0.0, h], [l, w, h], [0.0, w, h]),
        ),
        plane(
            2,
            t([0.0, 0.0, 1.0]),
            3.0 * w,
            rect(
                [l, 0.0, h + y],
                [tip, 0.0, h + y],
                [tip, w, h + y],
                [l, w, h + y],
            ),
        ),
        plane(
            3,
            t([-1.0, 0.0, 0.0]),
            y * w,
            rect([l, 0.0, h], [l, w, h], [l, w, h + y], [l, 0.0, h + y]),
        ),
        plane(
            4,
            t([1.0, 0.0, 0.0]),
            (h + y) * w,
            rect(
                [tip, 0.0, 0.0],
                [tip, w, 0.0],
                [tip, w, h + y],
                [tip, 0.0, h + y],
            ),
        ),
        plane(5, t([0.0, -1.0, 0.0]), side_area, side(0.0)),
        plane(6, t([0.0, 1.0, 0.0]), side_area, side(w)),
    ];
    Brep {
        volume: l * w * h + 3.0 * w * (h + y),
        faces,
        edges: Vec::new(),
    }
}

fn arm(l: f64, h: f64, y: f64, turn: fn(V) -> V) -> Brep {
    build(l, h, y, W, 0.0, turn)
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
    for (m, _, _) in STRAIN_KEYS {
        let lim = limits(&r, m).expect("limits");
        assert!(lim.is_some_and(|(once, many)| many < once), "{m}: {lim:?}");
    }
}

/// B2 of the review of #652: a limit keyed to an id that no plastic has is dead code.
#[test]
fn every_strain_key_is_a_plastic_of_the_materials_table() {
    let t = crate::data::materials().expect("materials");
    let plastics = crate::material::ids(&t);
    for (m, _, _) in STRAIN_KEYS {
        assert!(
            plastics.iter().any(|p| p == m),
            "{m} is not a plastic of the table"
        );
    }
}

#[test]
fn the_nylons_the_polycarbonate_and_abs_have_their_cited_limits() {
    let r = rules().expect("rules");
    let want = [
        ("abs", 1.8),
        ("pc", 4.0),
        ("pa6", 4.0),
        ("pa66", 4.0),
        ("pa6-gf", 1.5),
        ("pa66-gf", 1.5),
    ];
    for (m, once) in want {
        let lim = limits(&r, m)
            .expect("limits")
            .unwrap_or_else(|| panic!("{m}"));
        assert!(
            (lim.0 - once).abs() < 1e-9 && (lim.1 - 0.6 * once).abs() < 1e-9,
            "{m}: {lim:?}"
        );
    }
    for m in ["pom", "tpu", "pp"] {
        assert_eq!(limits(&r, m).expect("limits"), None, "{m}");
    }
    // The finding names the row of the table that the plastic takes.
    let hits = check(&r, &arm(15.0, 2.0, 1.5, same), &[ALL.to_vec()], "pa66-gf").expect("check");
    let limit = hits[0].finding.why.limit.clone().unwrap_or_default();
    assert!(
        limit.contains("1.5 %") && limit.contains("30 % glass"),
        "{limit}"
    );
}

/// B3: L ends where the hook starts, not at the free tip. The tip is at 22 mm, the hook starts
/// at 19 mm: 1.25 %, over the 1.08 % of repeated use (measured to the tip it was 0.93 %).
#[test]
fn l_ends_where_the_hook_starts_and_not_at_the_free_tip() {
    let b = build(19.0, 2.0, 1.5, W, 0.0, same);
    let a = measure(&b, &ALL).expect("measure");
    assert!((a.length - 19.0).abs() < 1e-9, "{a:?}");
    let r = rules().expect("rules");
    let lim = limits(&r, "abs").expect("limits");
    assert!((a.strain_pct() - 1.2465).abs() < 1e-3, "{a:?}");
    assert_eq!(
        judge(a.strain_pct(), lim),
        (
            Severity::Note,
            "for one assembly only, not for repeated use"
        )
    );
    // The arm lying another way gives the same.
    let turned = measure(&build(19.0, 2.0, 1.5, W, 0.0, turned), &ALL).expect("measure");
    assert!((turned.length - 19.0).abs() < 1e-9, "{turned:?}");
}

/// B4: a broad face that goes on past the root into the wall must not make L longer (it did:
/// the arm of L 15, 2.0 %, was shown as 1.02 % with F0 from x = -6).
#[test]
fn a_broad_face_that_goes_on_into_the_wall_does_not_change_the_arm() {
    let r = rules().expect("rules");
    let lim = limits(&r, "abs").expect("limits");
    for x0 in [0.0, -3.0, -6.0, -30.0] {
        let b = build(15.0, 2.0, 1.5, W, x0, same);
        let a = measure(&b, &ALL).expect("measure");
        assert!((a.length - 15.0).abs() < 1e-9, "x0 {x0}: {a:?}");
        assert!((a.strain_pct() - 2.0).abs() < 1e-9, "x0 {x0}: {a:?}");
        assert_eq!(judge(a.strain_pct(), lim).0, Severity::WillFail, "x0 {x0}");
    }
}

/// N1: a hook longer than half of the arm is measured now (L is the part before the hook).
#[test]
fn a_hook_longer_than_half_the_arm_is_measured() {
    let a = measure(&build(2.0, 2.0, 1.5, 3.0, 0.0, same), &ALL).expect("measure");
    assert!(
        (a.length - 2.0).abs() < 1e-9 && (a.thickness - 2.0).abs() < 1e-9,
        "{a:?}"
    );
}

/// N1: each refused pick names the assumption that failed.
#[test]
fn a_refused_pick_names_the_assumption_that_failed() {
    // A narrow arm: its sides are the broadest faces, so the bend direction is wrong.
    let narrow = build(15.0, 2.0, 1.5, 1.0, 0.0, same);
    let e = measure(&narrow, &ALL).expect_err("narrow");
    assert!(e.contains("wider than it is thick"), "{e}");
    // The two broad faces left out (they belong to the wall): F3 to F6 only.
    let e = measure(&arm(15.0, 2.0, 1.5, same), &[3, 4, 5, 6]).expect_err("no broad faces");
    assert!(
        e.contains("no side face") && e.contains("two broad faces"),
        "{e}"
    );
    // No hook: the reason says what the check assumes.
    let e = measure(&arm(15.0, 2.0, 0.0, same), &ALL).expect_err("no hook");
    assert!(
        e.contains("no hook found") && e.contains("hook must be in the pick"),
        "{e}"
    );
}

/// B5: the panel shows `what`, so the limit must be in it.
#[test]
fn the_what_of_the_finding_has_the_limit() {
    let r = rules().expect("rules");
    let hits = check(&r, &arm(15.0, 2.0, 1.5, same), &[ALL.to_vec()], "abs").expect("check");
    let what = &hits[0].finding.what;
    for want in ["strain 2.00 %", "L 15.0 mm", "1.8 %", "1.08 %"] {
        assert!(what.contains(want), "{want}: {what}");
    }
}

/// An arm from its side outline: (x, z) points, counter-clockwise, 6 mm wide in Y. Each edge is
/// one plane face (a flat edge across Z is a broad face, one across X a step, a slanted edge a
/// slanted face); the two side faces F(n) and F(n+1) hold the whole outline. The root end (the
/// edge that is joined to the wall) is left out of the faces, as for a real arm.
/// Returns the part and the ids of the faces to pick.
fn outline(pts: &[(f64, f64)], wall: usize) -> (Brep, Vec<usize>) {
    let mut faces = Vec::new();
    let n = pts.len();
    for i in 0..n {
        if i == wall {
            continue;
        }
        let ((x0, z0), (x1, z1)) = (pts[i], pts[(i + 1) % n]);
        let e = (x1 - x0).hypot(z1 - z0);
        let normal = [(z1 - z0) / e, 0.0, -(x1 - x0) / e];
        faces.push(plane(
            faces.len(),
            normal,
            e * W,
            vec![[x0, 0.0, z0], [x1, 0.0, z1], [x1, W, z1], [x0, W, z0]],
        ));
    }
    let area = (0..n)
        .map(|i| pts[i].0 * pts[(i + 1) % n].1 - pts[(i + 1) % n].0 * pts[i].1)
        .sum::<f64>()
        / 2.0;
    for (s, ny) in [(0.0, -1.0), (W, 1.0)] {
        faces.push(plane(
            faces.len(),
            [0.0, ny, 0.0],
            area,
            pts.iter().map(|(x, z)| [*x, s, *z]).collect(),
        ));
    }
    let ids = faces.iter().map(|f| f.id).collect();
    (
        Brep {
            volume: area * W,
            faces,
            edges: Vec::new(),
        },
        ids,
    )
}

/// Review of #652 (BLOCKER): a ramp hook, L 15, h 2, Y 1.5, tip at x = 18 as thin as the arm. The
/// thinner end was taken as the root and the measure was L 3 (50 % strain instead of 2 %); it
/// falsely rejected plastics that pass.
#[test]
fn a_ramp_hook_is_measured_from_the_root_to_its_contact_face() {
    let (b, ids) = outline(
        &[
            (0.0, 0.0),
            (18.0, 0.0),
            (18.0, 2.0),
            (15.0, 3.5),
            (15.0, 2.0),
            (0.0, 2.0),
        ],
        5,
    );
    let a = measure(&b, &ids).expect("measure");
    assert!((a.length - 15.0).abs() < 1e-9, "{a:?}");
    assert!((a.thickness - 2.0).abs() < 1e-9, "{a:?}");
    assert!((a.overlap - 1.5).abs() < 1e-9, "{a:?}");
    assert!((a.strain_pct() - 2.0).abs() < 1e-9, "{a:?}");
    // 2 % passes the 4 % of PC (it was 50 %, a false failure) and fails the 1.8 % of ABS.
    let r = rules().expect("rules");
    let pc = check(&r, &b, std::slice::from_ref(&ids), "pc").expect("check");
    assert_eq!(pc[0].finding.severity, Severity::Note);
    let abs = check(&r, &b, &[ids], "abs").expect("check");
    assert_eq!(abs[0].finding.severity, Severity::WillFail);
}

/// The same ramp arm with its root at the other end of the outline gives the same arm.
#[test]
fn a_ramp_arm_lying_the_other_way_gives_the_same_arm() {
    // A plain bar has no hook: refused, not measured.
    let (b, ids) = outline(&[(0.0, 0.0), (18.0, 0.0), (18.0, 2.0), (0.0, 2.0)], 3);
    let e = measure(&b, &ids).expect_err("no hook");
    assert!(e.contains("no hook found"), "{e}");
    // The same arm with the outline starting at the tip.
    let (b, ids) = outline(
        &[
            (18.0, 2.0),
            (15.0, 3.5),
            (15.0, 2.0),
            (0.0, 2.0),
            (0.0, 0.0),
            (18.0, 0.0),
        ],
        3,
    );
    let a = measure(&b, &ids).expect("measure");
    assert!((a.length - 15.0).abs() < 1e-9, "{a:?}");
    assert!((a.overlap - 1.5).abs() < 1e-9, "{a:?}");
}

/// Review of #652 (BLOCKER): the root has fillets that widen it by 0.5 mm on both sides. The
/// measure was L 14, h 2.8, Y 0.5 (1.07 %, "suitable"); the arm is L 11, h 2, Y 0.8: 1.98 %,
/// over the 1.8 % of ABS.
#[test]
fn a_root_fillet_does_not_change_the_arm() {
    let (b, ids) = outline(
        &[
            (0.0, -0.5),
            (0.5, 0.0),
            (14.0, 0.0),
            (14.0, 2.8),
            (11.0, 2.8),
            (11.0, 2.0),
            (0.5, 2.0),
            (0.0, 2.5),
        ],
        7,
    );
    let a = measure(&b, &ids).expect("measure");
    assert!((a.length - 11.0).abs() < 1e-9, "{a:?}");
    assert!((a.thickness - 2.0).abs() < 1e-9, "{a:?}");
    assert!((a.overlap - 0.8).abs() < 1e-9, "{a:?}");
    assert!((a.strain_pct() - 1.983).abs() < 1e-3, "{a:?}");
    let r = rules().expect("rules");
    let hits = check(&r, &b, &[ids], "abs").expect("check");
    assert_eq!(hits[0].finding.severity, Severity::WillFail);
}

/// A root fillet wider than the hook does not become the hook.
#[test]
fn a_root_fillet_bigger_than_the_hook_is_not_taken_for_the_hook() {
    let (b, ids) = outline(
        &[
            (0.0, -1.5),
            (1.5, 0.0),
            (14.0, 0.0),
            (14.0, 2.5),
            (11.0, 2.5),
            (11.0, 2.0),
            (1.5, 2.0),
            (0.0, 3.5),
        ],
        7,
    );
    let a = measure(&b, &ids).expect("measure");
    assert!((a.length - 11.0).abs() < 1e-9, "{a:?}");
    assert!((a.overlap - 0.5).abs() < 1e-9, "{a:?}");
}

/// An outline that cannot be read is refused with its reason, not measured by a guess.
#[test]
fn an_outline_with_hooks_on_both_sides_or_in_the_middle_is_refused() {
    let (b, ids) = outline(
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, -1.0),
            (6.0, -1.0),
            (6.0, 0.0),
            (14.0, 0.0),
            (14.0, 3.0),
            (11.0, 3.0),
            (11.0, 2.0),
            (0.0, 2.0),
        ],
        9,
    );
    let e = measure(&b, &ids).expect_err("both sides");
    assert!(e.contains("both sides"), "{e}");
    // A bump half way along a 14 mm arm: root end not clear.
    let (b, ids) = outline(
        &[
            (0.0, 0.0),
            (14.0, 0.0),
            (14.0, 2.0),
            (8.5, 2.0),
            (8.5, 3.0),
            (5.5, 3.0),
            (5.5, 2.0),
            (0.0, 2.0),
        ],
        7,
    );
    let e = measure(&b, &ids).expect_err("in the middle");
    assert!(e.contains("root end is not clear"), "{e}");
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
