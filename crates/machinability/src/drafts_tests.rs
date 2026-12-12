//! Unit tests of drafts.rs (CamCraftLabs#426).

use super::*;
use crate::settings::{six_axes, top_only};

/// The outward normal of a wall facing `side` (0 = X, 1 = Y, sign `s`) drafted `deg` towards +Z.
fn wall(side: usize, s: f64, deg: f64) -> V {
    let r = deg.to_radians();
    let mut n = [0.0, 0.0, r.sin()];
    n[side] = s * r.cos();
    n
}

#[test]
fn a_wall_drafted_towards_the_top_is_a_draft_from_the_top() {
    let (deg, d) = draft_of(wall(0, 1.0, 3.0), &top_only()).expect("draft");
    assert!((deg - 3.0).abs() < 1e-9, "{deg}");
    assert_eq!(d, [0.0, 0.0, 1.0]);
    // Each of the four sides.
    for (side, s) in [(0, -1.0), (1, 1.0), (1, -1.0)] {
        assert!(draft_of(wall(side, s, 3.0), &top_only()).is_some());
    }
}

#[test]
fn what_is_not_a_draft() {
    // A wall that leans over (faces down) is no draft from the top, but is one from the bottom.
    let over = wall(0, 1.0, -3.0);
    assert_eq!(draft_of(over, &top_only()), None);
    assert_eq!(
        draft_of(over, &six_axes()).map(|(_, d)| d),
        Some([0.0, 0.0, -1.0])
    );
    // Square to an axis, a tilt past the bound, and a compound tilt.
    assert_eq!(draft_of([1.0, 0.0, 0.0], &top_only()), None);
    assert_eq!(draft_of(wall(0, 1.0, 20.0), &top_only()), None);
    let compound = crate::geom::unit([1.0, 0.05, 0.05]);
    assert_eq!(draft_of(compound, &six_axes()), None);
    // A wall turned about Z (a vertical wall at an angle in plan) faces no tool direction of the
    // top-only setting.
    let turned = crate::geom::unit([1.0, 0.05, 0.0]);
    assert_eq!(draft_of(turned, &top_only()), None);
}

/// A wall drafted towards +Z and turned a little in plan (under the compound limit): its draft is
/// the angle from the tool axis, so 0.9 degrees turned by 0.45 is 0.9, not the 1.006 degrees from
/// +X, and a stock tool is recommended only when it matches that angle.
#[test]
fn every_stock_tool_matches_the_draft_from_the_tool_axis() {
    let rules = crate::rules::rules().expect("rules");
    let s = Settings::default();
    for (draft, turn, rule) in [
        (0.9_f64, 0.45_f64, "MACH-ODD-ANGLE"),
        (0.9, -0.45, "MACH-ODD-ANGLE"),
        (1.0, 0.45, "MACH-DRAFT"),
        (3.0, 0.45, "MACH-DRAFT"),
    ] {
        let (d, t) = (draft.to_radians(), turn.to_radians());
        let n = [d.cos() * t.cos(), d.cos() * t.sin(), d.sin()];
        let (deg, toward) = draft_of(n, &top_only()).expect("draft");
        assert!((deg - draft).abs() < 1e-9, "{draft} turned {turn}: {deg}");
        let g = group(&[face(1, n, deg, toward)], &s).remove(0);
        if let Some(a) = g.stock {
            assert!((a - draft).abs() <= s.draft_tolerance, "{a} for {draft}");
        }
        let h = finding(&rules, g, &s);
        assert_eq!(h.finding.rule_id, rule, "{draft} turned {turn}");
    }
}

#[test]
fn a_stock_angle_matches_within_the_tolerance() {
    assert_eq!(stock_angle(3.0, &STOCK_ANGLES, TOLERANCE_DEG), Some(3.0));
    assert_eq!(stock_angle(1.04, &STOCK_ANGLES, TOLERANCE_DEG), Some(1.0));
    assert_eq!(stock_angle(2.3, &STOCK_ANGLES, TOLERANCE_DEG), None);
    assert_eq!(stock_angle(2.3, &[2.3], TOLERANCE_DEG), Some(2.3));
    assert_eq!(stock_angle(3.0, &[], TOLERANCE_DEG), None);
    assert_eq!(stock_angle(3.0, &[f64::NAN], TOLERANCE_DEG), None);
    assert_eq!(stock_angle(3.0, &[3.0], f64::NAN), None);
    assert_eq!(angles_text(&STOCK_ANGLES), "0.5, 1, 1.5, 2, 3 or 5");
    assert_eq!(angles_text(&[2.0]), "2");
    assert_eq!(angles_text(&[]), "none");
}

fn face(id: usize, normal: V, deg: f64, toward: V) -> Face {
    Face {
        id,
        normal,
        centre: [id as f64, 0.0, 0.0],
        deg,
        toward,
    }
}

/// The merge: the faces of one draft angle and one tool direction are one group, whatever side
/// they face; another angle or another direction is another group.
#[test]
fn walls_of_one_angle_and_direction_merge_into_one_group() {
    let up = [0.0, 0.0, 1.0];
    let down = [0.0, 0.0, -1.0];
    let mut faces = Vec::new();
    // Three faces on each of the four sides, at 3 degrees (the drafted rib).
    for (k, (side, s)) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)]
        .iter()
        .enumerate()
    {
        for j in 0..3 {
            faces.push(face(
                3 * k + j,
                wall(*side, *s, 3.0),
                3.0 + 1e-9 * j as f64,
                up,
            ));
        }
    }
    faces.push(face(12, wall(0, 1.0, 2.3), 2.3, up));
    faces.push(face(13, wall(0, 1.0, -3.0), 3.0, down));
    let g = group(&faces, &Settings::default());
    assert_eq!(g.len(), 3, "{g:?}");
    assert_eq!(g[0].faces, (0..12).collect::<Vec<_>>());
    assert_eq!(g[0].sides.len(), 4);
    assert!((g[0].at[0] - 5.5).abs() < 1e-9, "the centre of its faces");
    assert_eq!((g[1].faces.clone(), g[1].sides.len()), (vec![12], 1));
    assert_eq!((g[2].faces.clone(), g[2].toward), (vec![13], down));
    assert!(group(&[], &Settings::default()).is_empty());
}

/// 1.04 and 1.08 degrees are within the merge tolerance of each other, but only 1.04 is within the
/// tolerance of the 1 degree tool: 1.08 never gets that tool, in either face order.
#[test]
fn a_wall_past_the_tolerance_never_joins_a_stock_tool_finding() {
    let rules = crate::rules::rules().expect("rules");
    let s = Settings::default();
    let up = [0.0, 0.0, 1.0];
    let near = face(1, wall(0, 1.0, 1.04), 1.04, up);
    let past = face(2, wall(0, -1.0, 1.08), 1.08, up);
    for order in [[near, past], [past, near]] {
        let mut got: Vec<(String, Vec<usize>)> = group(&order, &s)
            .into_iter()
            .map(|g| finding(&rules, g, &s))
            .map(|h| (h.finding.rule_id.clone(), h.faces.clone()))
            .collect();
        got.sort();
        assert_eq!(
            got,
            [
                ("MACH-DRAFT".to_string(), vec![1]),
                ("MACH-ODD-ANGLE".to_string(), vec![2])
            ],
            "{order:?}"
        );
    }
}

#[test]
fn a_stock_draft_is_one_note_and_an_odd_draft_one_odd_angle() {
    let rules = crate::rules::rules().expect("rules");
    let s = Settings::default();
    let g = |deg: f64| Group {
        deg,
        stock: stock_angle(deg, &s.draft_angles, s.draft_tolerance),
        toward: [0.0, 0.0, 1.0],
        faces: vec![1, 2, 3],
        sides: vec![wall(0, 1.0, deg), wall(0, -1.0, deg)],
        at: [0.0; 3],
    };
    let h = finding(&rules, g(3.0), &s);
    assert_eq!(h.finding.rule_id, "MACH-DRAFT");
    assert_eq!(h.finding.severity, Severity::Note);
    assert_eq!(
        h.finding.what,
        "Drafted walls: 3.0 deg, 2 sides, 3 faces: a tapered end mill of 3 deg per side from the top"
    );
    assert_eq!(h.faces, [1, 2, 3]);
    let h = finding(&rules, g(2.3), &s);
    assert_eq!(h.finding.rule_id, "MACH-ODD-ANGLE");
    assert!(
        h.finding
            .what
            .contains("drafted walls at 2.3 deg, 2 sides, 3 faces"),
        "{}",
        h.finding.what
    );
    assert!(h.finding.why.text.contains("ball end mill"));
}
