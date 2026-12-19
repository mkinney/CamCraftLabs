//! Unit tests of the open side of a hole (CamCraftLabs#636): pocket walls, webs, slits and slanted ends.
//! The part builders are those of hole_cross_tests.rs.
use super::*;

/// A D6 hole, 20 deep, with its axis `inside` mm inside the wall (the plane x = 0, material at
/// x < 0) of a pocket `deep` mm deep from the top.
fn hole_at_pocket_wall(inside: f64, deep: f64) -> Vec<Hit> {
    check_part(&hole_with_cut(inside, deep, Cut::Pocket, 0.0))
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    /// A pocket on one side.
    Pocket,
    /// A pocket on each side, the hole in the web between them.
    Web,
    /// A slit along X, narrower than the hole, that opens the same two sides.
    Slit,
}

/// The walls of the cut lean `draft` degrees, so that it is wider at the top; `inside` is measured
/// at half its depth.
fn hole_with_cut(inside: f64, deep: f64, cut: Cut, draft: f64) -> Brep {
    let (r, top) = (3.0_f64, 20.0);
    let g = Bore::z(0.0, 0.0, r);
    let floor = top - deep;
    let (sin, cos) = draft.to_radians().sin_cos();
    // The angle of the edge of the wall at height z.
    let open = |z: f64| {
        let wider = (z - (floor + top) / 2.0) * sin / cos;
        if cut == Cut::Slit {
            let half = (r * r - inside * inside).sqrt() + wider;
            (half / r).clamp(0.0, 1.0).asin()
        } else {
            ((inside - wider) / r).clamp(-1.0, 1.0).acos()
        }
    };
    let zs: Vec<f64> = (0..=N)
        .map(|i| floor + deep * i as f64 / N as f64)
        .collect();
    let mut wall = g.wall(0);
    band(&mut wall, &g.line(|_| 0.0), &g.line(|_| floor));
    // The wall that stays above the floor of the cut, as arcs at each height.
    let arc = |z: f64, half: usize| -> Vec<V> {
        let o = open(z);
        let (from, to) = match (cut, half) {
            (Cut::Pocket, _) => (o, TAU - o),
            (_, 0) => (o, (PI - o).max(o)),
            _ => (PI + o, (TAU - o).max(PI + o)),
        };
        (0..=N)
            .map(|i| g.at(from + (to - from) * i as f64 / N as f64, z))
            .collect()
    };
    for half in 0..if cut == Cut::Pocket { 1 } else { 2 } {
        for z in zs.windows(2) {
            band(&mut wall, &arc(z[0], half), &arc(z[1], half));
        }
    }
    let mut faces = vec![wall];
    let mut edges = Vec::new();
    for out in if cut == Cut::Pocket {
        vec![1.0]
    } else {
        vec![1.0, -1.0]
    } {
        for sign in [1.0, -1.0] {
            let id = faces.len();
            let turn = |z: f64| if out > 0.0 { open(z) } else { PI - open(z) };
            let rim: Vec<V> = zs.iter().map(|z| g.at(sign * turn(*z), *z)).collect();
            let (n, to) = if cut == Cut::Slit {
                ([0.0, -sign * cos, sin], [out * 12.0, 0.0, 0.0])
            } else {
                ([out * cos, 0.0, sin], [0.0, sign * 12.0, 0.0])
            };
            let mut f = face(id, "plane", n);
            f.origin = Some(rim[0]);
            let far: Vec<V> = rim.iter().map(|p| add(*p, to)).collect();
            band(&mut f, &rim, &far);
            faces.push(f);
            edges.push(edge([0, id], &rim));
        }
    }
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

/// The rules that name the ends and the side of a hole, of all findings of the two checks.
fn named(brep: &Brep) -> Vec<String> {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let mesh = Mesh::from_brep(brep);
    let s = crate::settings::Settings::default();
    crate::holes::check(&r, brep, &mesh, &s)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .chain(check(&r, brep, &mesh))
        .map(|h| h.finding.rule_id)
        .filter(|id| id == RULE || id == "MACH-HOLE-SLANTED")
        .collect()
}

#[test]
fn a_hole_with_its_axis_on_a_pocket_wall_is_the_bad_case() {
    // A shallow pocket, and deep ones that leave a whole ring at the bottom only, down to a ring
    // 0.05 mm high.
    for deep in [5.0, 12.0, 18.0, 19.5, 19.6, 19.95] {
        let h = hole_at_pocket_wall(0.0, deep);
        assert_eq!(h.len(), 1, "pocket {deep}: {h:?}");
        let f = &h[0].finding;
        assert!(
            f.what
                .ends_with("D6.00 hole breaks through its side at faces 1, 2"),
            "{}",
            f.what
        );
        assert_eq!(measured(&h[0]), tr!(POINT_IN_OPEN), "pocket {deep}");
    }
}

#[test]
fn a_hole_that_only_nicks_a_pocket_wall_keeps_its_point_in_solid_material() {
    let h = hole_at_pocket_wall(2.0, 12.0);
    assert_eq!(h.len(), 1, "{h:?}");
    assert_eq!(measured(&h[0]), tr!(POINT_IN_SOLID));
    assert!(!h[0].finding.why.text.contains("Bad case"));
}

#[test]
fn a_scallop_with_no_whole_ring_is_not_a_hole() {
    // The pocket goes all the way down: a half round in a wall, as a corner relief is.
    assert!(hole_at_pocket_wall(0.0, 20.0).is_empty());
}

#[test]
fn a_slit_or_keyway_across_the_hole_is_cut_after_it() {
    assert!(check_part(&hole_with_cut(2.0, 12.0, Cut::Slit, 0.0)).is_empty());
}

#[test]
fn a_hole_in_the_web_between_two_pockets_is_open_on_both_sides() {
    let h = check_part(&hole_with_cut(2.0, 12.0, Cut::Web, 0.0));
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].finding.what.contains("breaks through its side"));
    assert_eq!(measured(&h[0]), tr!(POINT_IN_SOLID));
}

#[test]
fn a_pocket_wall_with_draft_opens_the_side_as_a_straight_one_does() {
    for draft in [0.0, 2.0, 5.0, 10.0, 15.0, 30.0] {
        for deep in [5.0, 12.0, 18.0] {
            let part = hole_with_cut(0.0, deep, Cut::Pocket, draft);
            assert_eq!(named(&part), [RULE], "draft {draft}, pocket {deep}");
            let h = check_part(&part);
            assert!(h[0].finding.what.contains("breaks through its side"));
            assert_eq!(
                measured(&h[0]),
                tr!(POINT_IN_OPEN),
                "draft {draft}, pocket {deep}"
            );
        }
    }
}

#[test]
fn draft_does_not_change_a_slit_or_a_web() {
    let slit = hole_with_cut(2.0, 12.0, Cut::Slit, 5.0);
    assert!(check_part(&slit).is_empty());
    let web = hole_with_cut(2.0, 12.0, Cut::Web, 5.0);
    assert_eq!(named(&web), [RULE]);
}

/// A D6 hole from z 0 up to a flat face that leans `lean` degrees from its axis.
fn hole_to_slanted_face(lean: f64, depth: f64) -> Brep {
    let (sin, cos) = lean.to_radians().sin_cos();
    let g = Bore::z(0.0, 0.0, 3.0);
    let top = g.line(|a| depth - 3.0 * a.cos() * cos / sin);
    let low = g.line(|_| 0.0);
    let mut wall = g.wall(0);
    band(&mut wall, &low, &top);
    let mut end = face(1, "plane", [cos, 0.0, sin]);
    let far: Vec<V> = top
        .iter()
        .map(|p| [2.0 * p[0], 2.0 * p[1], 2.0 * p[2] - depth])
        .collect();
    band(&mut end, &top, &far);
    Brep {
        volume: 1.0,
        faces: vec![wall, end],
        edges: vec![edge([0, 1], &top)],
    }
}

#[test]
fn a_hole_that_ends_on_a_slanted_face_is_slanted_only() {
    for lean in [25.0, 40.0, 60.0, 80.0] {
        let part = hole_to_slanted_face(lean, 60.0);
        assert_eq!(named(&part), ["MACH-HOLE-SLANTED"], "{lean} degrees");
    }
}

#[test]
fn a_steep_end_that_takes_most_of_the_wall_is_not_lost() {
    // Too little of the wall is left for MACH-HOLE-SLANTED to see a hole.
    assert_eq!(named(&hole_to_slanted_face(10.0, 20.0)), [RULE]);
}

#[test]
fn the_round_corner_of_a_drafted_pocket_opens_the_side() {
    // The wall of a wide pocket with 5 degrees of draft, as a cone: one finding, at the side.
    let mut part = hole_with_cut(0.0, 12.0, Cut::Pocket, 5.0);
    for f in &mut part.faces[1..] {
        f.kind = "cone".into();
        f.axis = Some([0.0, 0.0, 1.0]);
        f.origin = Some([500.0, 0.0, 0.0]);
    }
    let h = check_part(&part);
    assert_eq!(h.len(), 1, "{h:?}");
    assert!(h[0].finding.what.contains("breaks through its side"));
}
