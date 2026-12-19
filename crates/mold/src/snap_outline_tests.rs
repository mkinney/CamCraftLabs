//! Tests of MOLD-SNAP on arms built from a side outline: ramps, fillets, steps and grooves.

use super::*;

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

/// Review of #652 (BLOCKER): h was the thinnest gap of any two broad faces. A thick root with a
/// sloped or a square step down to 2 mm was measured as h 2 and shown as good.
#[test]
fn an_arm_that_is_thicker_at_its_root_than_at_its_hook_is_refused() {
    for (step, contact) in [(13.0, 15.0), (16.0, 19.0), (12.0, 15.0)] {
        let (b, ids) = outline(
            &[
                (0.0, 0.0),
                (contact + 3.0, 0.0),
                (contact + 3.0, 3.5),
                (contact, 3.5),
                (contact, 2.0),
                (step, 2.0),
                (12.0, 3.0),
                (0.0, 3.0),
            ],
            7,
        );
        measure(&b, &ids).expect_err("a stepped arm");
    }
}

/// Review of #652 (BLOCKER): a 1 mm groove under the hook gave h 1.0 (1.00 %). It does not face
/// the arm's top, so it does not change h: 2.00 %.
#[test]
fn a_groove_under_the_hook_does_not_change_h() {
    let (b, ids) = outline(
        &[
            (0.0, 0.0),
            (15.5, 0.0),
            (15.6, 1.0),
            (17.4, 1.0),
            (17.5, 0.0),
            (18.0, 0.0),
            (18.0, 3.5),
            (15.0, 3.5),
            (15.0, 2.0),
            (0.0, 2.0),
        ],
        9,
    );
    let a = measure(&b, &ids).expect("measure");
    assert!((a.thickness - 2.0).abs() < 1e-9, "{a:?}");
    assert!((a.strain_pct() - 2.0).abs() < 1e-9, "{a:?}");
}

/// A taper from the root that is longer than h has no one thickness; a shorter one is taken as
/// the root radius.
#[test]
fn a_taper_longer_than_h_is_refused() {
    let tapered = |end: f64| {
        let (b, ids) = outline(
            &[
                (0.0, 0.0),
                (18.0, 0.0),
                (18.0, 3.5),
                (15.0, 3.5),
                (15.0, 2.0),
                (end, 2.0),
                (0.0, 3.0),
            ],
            6,
        );
        measure(&b, &ids)
    };
    let e = tapered(10.0).expect_err("a tapered arm");
    assert!(e.contains("not one value"), "{e}");
    assert!(tapered(1.5).is_ok());
}

/// Review of #652 (BLOCKER): a bevel on the crest of the hook leaves a short contact face, and Y
/// was its height (0.75 mm bevel: 1.00 %, "for repeated use" instead of 2.00 %). The mating edge
/// passes the full height of the hook.
#[test]
fn a_bevel_on_the_crest_of_the_hook_does_not_make_y_smaller() {
    for bevel in [0.3, 0.5, 0.75] {
        // A flat end of the hook, then a lead-in ramp down to the tip.
        for end in [3.5, 2.0] {
            let (b, ids) = outline(
                &[
                    (0.0, 0.0),
                    (18.0, 0.0),
                    (18.0, end),
                    (15.0 + bevel, 3.5),
                    (15.0, 3.5 - bevel),
                    (15.0, 2.0),
                    (0.0, 2.0),
                ],
                6,
            );
            let a = measure(&b, &ids).expect("measure");
            assert!((a.length - 15.0).abs() < 1e-9, "{bevel}: {a:?}");
            assert!((a.overlap - 1.5).abs() < 1e-9, "{bevel}: {a:?}");
            assert!((a.strain_pct() - 2.0).abs() < 1e-9, "{bevel}: {a:?}");
        }
    }
}

/// Review of #652 (P2): a taper of 0.8 degree over the whole arm (h 2.3 at the root, 2.0 at the
/// hook) is near enough to a broad face, and its mean height was taken as its level (h 2.15). It
/// is refused, whatever the order of the faces.
#[test]
fn a_shallow_taper_over_the_whole_arm_is_refused_in_any_face_order() {
    let (b, mut ids) = outline(
        &[
            (0.0, -0.3),
            (21.5, 0.0),
            (24.5, 0.0),
            (24.5, 3.5),
            (21.5, 3.5),
            (21.5, 2.0),
            (0.0, 2.0),
        ],
        6,
    );
    for _ in 0..ids.len() {
        ids.rotate_left(1);
        measure(&b, &ids).expect_err("a tapered arm");
    }
}
