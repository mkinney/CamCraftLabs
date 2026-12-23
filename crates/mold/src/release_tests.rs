//! Tests of the release test on a few triangles of our own (CamCraftLabs#971).

use super::*;

const UP: V = [0.0, 0.0, 1.0];
const DOWN: V = [0.0, 0.0, -1.0];
/// The normal of a wall along the pull.
const SIDE: V = [1.0, 0.0, 0.0];

/// A level triangle of face `face` at height `z` over the origin, facing `n`.
fn cap(z: f64, face: usize, n: V) -> Tri {
    Tri {
        a: [-1.0, -1.0, z],
        b: [1.0, -1.0, z],
        c: [0.0, 1.0, z],
        n,
        face,
        area: 2.0,
    }
}

fn face(id: usize, kind: &str, normal: V) -> Face {
    Face {
        id,
        kind: kind.into(),
        area: 1.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![],
        triangles: vec![],
    }
}

/// Whether a sample of `first` at the origin (triangle normal `n`) is held going up.
fn holds(first: Face, tris: Vec<Tri>, n: V, spacing: f64) -> bool {
    let brep = Brep {
        volume: 1.0,
        faces: vec![first, face(1, "plane", DOWN)],
        edges: vec![],
    };
    let mesh = Mesh {
        tris,
        ..Mesh::default()
    };
    Release::new(&brep, &mesh, spacing).holds([0.0; 3], n, 0, UP)
}

#[test]
fn a_flat_rim_triangle_does_not_hold_a_wall_along_the_pull() {
    // The wall's own triangle laid flat across its rim faces against the way out.
    let wall = || face(0, "plane", SIDE);
    assert!(!holds(wall(), vec![cap(0.0, 0, DOWN)], DOWN, 1.0));
    // An overhang of another face still holds the wall, also one just above the sample.
    for z in [1.0, 0.0005] {
        assert!(holds(wall(), vec![cap(z, 1, DOWN)], SIDE, 1.0));
    }
}

#[test]
fn a_face_met_from_behind_does_not_block() {
    let wall = face(0, "plane", SIDE);
    assert!(!holds(wall, vec![cap(0.5, 1, UP)], SIDE, 1.0));
}

#[test]
fn the_wall_s_own_triangles_do_not_hold_it() {
    let own = vec![cap(0.5, 0, DOWN), cap(1.5, 0, DOWN)];
    assert!(!holds(face(0, "plane", SIDE), own.clone(), SIDE, 1.0));
    assert!(holds(face(0, "other", SIDE), own, SIDE, 1.0));
}

#[test]
fn an_own_face_hit_nearer_than_the_spacing_holds_when_it_leans_against_the_way_out() {
    let curved = || face(0, "other", SIDE);
    assert!(holds(curved(), vec![cap(0.5, 0, DOWN)], SIDE, 1.0));
    // Met from behind it is the mesh, until it is a spacing away.
    assert!(!holds(curved(), vec![cap(0.5, 0, UP)], SIDE, 1.0));
    assert!(holds(curved(), vec![cap(0.5, 0, UP)], SIDE, 0.4));
}

#[test]
fn a_chord_leans_only_when_the_surface_through_its_corners_does() {
    // Two triangles that share an edge, away from the sample's ray, with given leans.
    let normal = |z: f64| [(1.0 - z * z).sqrt(), 0.0, z];
    let away = |z: f64| Tri {
        a: [9.0, 0.0, 0.0],
        b: [9.0, 1.0, 0.0],
        c: [9.0, 0.0, 1.0],
        n: normal(z),
        face: 0,
        area: 0.5,
    };
    let held = |own: f64, next: f64| {
        let curved = face(0, "other", normal(0.05));
        holds(curved, vec![away(own), away(next)], normal(own), 1.0)
    };
    // A drafted freeform wall: one chord leans 0.03 against the pull, the next 0.13 along it.
    assert!(!held(-0.03, 0.13));
    // A surface that really leans against the pull: the next chord does too.
    assert!(held(-0.03, -0.03));
    assert!(held(-0.5, -0.3));
    // One steep chord alone is the mesh twisting between two rings of a drafted wall.
    assert!(!held(-0.24, 0.24));
}

#[test]
fn a_steep_row_counts_by_itself_and_a_steep_twist_does_not() {
    let normal = |z: f64| [(1.0 - z * z).sqrt(), 0.0, z];
    let tri = |a: V, b: V, c: V, z: f64| Tri {
        a,
        b,
        c,
        n: normal(z),
        face: 0,
        area: 0.5,
    };
    // Around the triangle p, q, r: one in the next row (under p, q) and one on each side.
    let (p, q, r) = ([9.0, 0.0, 0.0], [9.0, 1.0, 0.0], [9.0, 0.5, 1.0]);
    let held = |kind: &str, own: f64, side: f64, row: f64| {
        let tris = vec![
            tri(p, q, r, own),
            tri(p, r, [9.0, -0.5, 1.0], side),
            tri(q, [9.0, 1.5, 1.0], r, side - 0.001),
            tri(q, p, [9.0, 0.5, -1.0], row),
        ];
        holds(face(0, kind, normal(0.05)), tris, normal(own), 1.0)
    };
    // The row leans together, and the next one leans far the other way.
    assert!(held("other", -0.24, -0.23, 0.9));
    assert!(!held("other", -0.15, -0.14, 0.9));
    assert!(!held("other", -0.24, 0.3, 0.3));
    assert!(!held("cone", -0.24, -0.23, 0.9));
}
