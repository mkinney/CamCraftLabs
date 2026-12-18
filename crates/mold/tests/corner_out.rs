//! The outside corner of MOLD-CORNER (CamCraftLabs#614) on the issue's example: an open box
//! 60 x 40 x 20, wall and floor 2, its upright inside corners rounded R1, built here as a
//! B-rep with its mesh. Square outside corners are a finding (3.24 mm across, 1.62 x the wall);
//! outside corners R3 (inside radius + wall, as Round corners leaves them) are not.

#[path = "support/open_box.rs"]
mod open_box;

use machinability::brep::{Brep, Edge};
use machinability::geom::Mesh;
use mold::Settings;
use mold::corner_out::{Frame, behind_edge, right_section, rounded};
use open_box::open_box;
use std::collections::BTreeSet;

fn frame() -> Frame {
    Frame {
        wall: 2.0,
        pull: [0.0, 0.0, 1.0],
        parting: 0.0,
    }
}

/// The MOLD-CORNER findings of the outside corners.
fn outside_findings(b: &Brep) -> Vec<findings::Finding> {
    let c = mold::check("box", b, &Settings::default()).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "MOLD-CORNER" && f.what.contains("outside corner"))
        .collect()
}

#[test]
fn the_section_of_a_right_corner_is_the_wall_when_the_outside_radius_is_inside_plus_wall() {
    assert!((right_section(2.0, 1.0, 0.0) - 3.243).abs() < 1e-3);
    assert!((right_section(2.0, 1.0, 3.0) - 2.0).abs() < 1e-12);
    assert!((right_section(2.0, 0.0, 0.0) - 2.0 * std::f64::consts::SQRT_2).abs() < 1e-12);
}

#[test]
fn square_outside_corners_behind_rounded_inside_corners_are_measured() {
    let b = open_box(1.0, 0.0);
    let corners = rounded(&b, &Mesh::from_brep(&b), &frame(), &BTreeSet::new());
    assert_eq!(corners.len(), 4);
    for c in &corners {
        assert!((c.radius - 1.0).abs() < 1e-9);
        assert_eq!(c.outside.radius, 0.0);
        assert!(c.outside.edge.is_some());
        assert!(
            (c.outside.section - right_section(2.0, 1.0, 0.0)).abs() < 0.01,
            "{c:?}"
        );
    }
}

#[test]
fn the_example_box_with_square_outside_corners_gives_the_finding() {
    let found = outside_findings(&open_box(1.0, 0.0));
    let [f] = found.as_slice() else {
        panic!("{found:#?}");
    };
    assert!(
        f.what
            .starts_with("Corner radius: 4 thick outside corner(s)"),
        "{}",
        f.what
    );
    let measured = f.why.measured.clone().unwrap_or_default();
    assert!(
        measured.contains("3.24 mm (1.62 x wall 2.00 mm)"),
        "{measured}"
    );
    assert!(f.why.limit.clone().unwrap_or_default().contains("R3.00"));
}

#[test]
fn outside_corners_of_inside_radius_plus_wall_give_no_finding() {
    let b = open_box(1.0, 3.0);
    let corners = rounded(&b, &Mesh::from_brep(&b), &frame(), &BTreeSet::new());
    assert_eq!(corners.len(), 4);
    for c in &corners {
        assert!((c.outside.radius - 3.0).abs() < 1e-9);
        assert!((c.outside.section - 2.0).abs() < 0.02, "{c:?}");
    }
    assert!(outside_findings(&b).is_empty());
}

#[test]
fn an_outside_edge_in_the_parting_plane_and_a_joint_are_left_out() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    // The upright outside edges at x = 30 lie in a parting plane across +X at 30.
    let across = Frame {
        pull: [1.0, 0.0, 0.0],
        parting: 30.0,
        ..frame()
    };
    assert_eq!(rounded(&b, &mesh, &across, &BTreeSet::new()).len(), 2);
    // A rounding next to a rib side or a boss is a joint: here the inside wall at x = 28.
    let wall = b
        .faces
        .iter()
        .find(|f| f.kind == "plane" && f.vertices.iter().all(|v| (v[0] - 28.0).abs() < 1e-9))
        .expect("the wall at x = 28")
        .id;
    assert_eq!(
        rounded(&b, &mesh, &frame(), &BTreeSet::from([wall])).len(),
        2
    );
}

#[test]
fn the_sharp_inside_floor_edges_have_their_outside_edge_in_the_parting_plane() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    let floor_edges: Vec<&Edge> = b
        .edges
        .iter()
        .filter(|e| e.a[2] == 2.0 && e.b[2] == 2.0)
        .collect();
    assert!(!floor_edges.is_empty());
    for e in floor_edges {
        assert_eq!(behind_edge(&b, &mesh, e, &frame()), None);
    }
}

#[test]
fn degenerate_input_gives_no_corner_and_no_panic() {
    let b = open_box(1.0, 0.0);
    let mesh = Mesh::from_brep(&b);
    for wall in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        let f = Frame { wall, ..frame() };
        assert!(
            rounded(&b, &mesh, &f, &BTreeSet::new()).is_empty(),
            "{wall}"
        );
        assert!(
            b.edges
                .iter()
                .all(|e| behind_edge(&b, &mesh, e, &f).is_none())
        );
    }
    let zero_pull = Frame {
        pull: [0.0; 3],
        ..frame()
    };
    assert!(rounded(&b, &mesh, &zero_pull, &BTreeSet::new()).is_empty());
    // A negative radius on an inside rounding is no corner.
    let mut bad = b.clone();
    for f in bad.faces.iter_mut().filter(|f| f.concave == Some(true)) {
        f.radius = Some(-1.0);
    }
    assert!(rounded(&bad, &mesh, &frame(), &BTreeSet::new()).is_empty());
    let empty = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    assert!(rounded(&empty, &Mesh::from_brep(&empty), &frame(), &BTreeSet::new()).is_empty());
}

#[test]
fn the_outside_limit_is_marked_as_our_own_choice() {
    let r = mold::rules::rules().expect("rules");
    let m = &r.rules["MOLD-CORNER"];
    assert_eq!(m.limits.get("outside_section_ratio"), Some(&1.25));
    assert!(m.numbers.contains("our own choice"), "{}", m.numbers);
    assert!(m.source.contains("Bayer") && m.source.contains("TDM-1"));
}
