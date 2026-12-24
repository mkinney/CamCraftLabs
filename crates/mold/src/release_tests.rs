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

// --- CamCraftLabs#1169: a tangent rounding's rim chord, and a groove that is no rounding.

const R: f64 = 10.0;

/// A convex cylinder of radius [`R`] about z, with a rim vertex at (R, 0, 0).
fn wall() -> Face {
    Face {
        id: 0,
        kind: "cylinder".into(),
        area: 1.0,
        normal: [1.0, 0.0, 0.0],
        origin: Some([0.0, 0.0, 0.0]),
        axis: Some(UP),
        radius: Some(R),
        concave: Some(false),
        tolerance: 0.0,
        vertices: vec![[R, 0.0, 0.0], [R, 0.0, 20.0]],
        triangles: vec![],
    }
}

/// A rounding face of the given `concave` that shares the wall's rim vertex (reach, 0, 0); its
/// mid normal is `normal`.
fn rounding(id: usize, concave: Option<bool>, normal: V, reach: f64) -> Face {
    Face {
        id,
        kind: "torus".into(),
        area: 1.0,
        normal,
        origin: Some([0.0, 0.0, 0.0]),
        axis: Some(UP),
        radius: Some(2.0),
        concave,
        tolerance: 0.0,
        vertices: vec![[reach, 0.0, 0.0], [reach - 2.0, 0.0, 2.0]],
        triangles: vec![],
    }
}

fn brep_of(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 1.0,
        faces,
        edges: vec![],
    }
}

#[test]
fn a_rounding_tangent_to_a_convex_cylinder_is_marked() {
    // The rounding shares the cylinder's rim vertex and reaches its radius: a tangent rounding.
    let b = brep_of(vec![wall(), rounding(1, Some(false), [1.0, 0.0, 0.0], R)]);
    let t = tangent_roundings(&b);
    assert!(t[1], "a tangent convex rounding is marked");
    assert!(!t[0], "the cylinder itself is no rounding");
    // A rounding known to be concave (a groove) is no rounding of this kind.
    let b = brep_of(vec![wall(), rounding(1, Some(true), [1.0, 0.0, 0.0], R)]);
    assert!(
        !tangent_roundings(&b)[1],
        "a concave groove is not let pass"
    );
    // A rounding that does not reach the cylinder's radius shares no rim with it.
    let b = brep_of(vec![
        wall(),
        rounding(1, Some(false), [1.0, 0.0, 0.0], R - 1.0),
    ]);
    assert!(
        !tangent_roundings(&b)[1],
        "a rounding off the radius is not tangent"
    );
    // A concave cylinder (a hole) is no tangent partner.
    let mut hole = wall();
    hole.concave = Some(true);
    let b = brep_of(vec![hole, rounding(1, Some(false), [1.0, 0.0, 0.0], R)]);
    assert!(
        !tangent_roundings(&b)[1],
        "a hole wall is no tangent partner"
    );
}

#[test]
fn a_tangent_rounding_lets_its_rim_chord_lean() {
    let mesh = Mesh::default();
    // A rim triangle of the convex rounding leans hard against the pull, but the rounding's own
    // normal is radial and turns back along it: the lean is the mesh's chord, not a hold.
    let b = brep_of(vec![wall(), rounding(1, Some(false), [1.0, 0.0, 0.0], R)]);
    let r = Release::new(&b, &mesh, 1.0);
    let lean = [0.0, 0.0, -1.0];
    assert!(
        !r.against(&b.faces[1], 1, lean, UP, 0.02),
        "the rim chord is let pass"
    );
    // A rounding whose own normal leans against the pull really faces down: it still holds.
    let b = brep_of(vec![wall(), rounding(1, Some(false), [0.0, 0.0, -1.0], R)]);
    let r = Release::new(&b, &mesh, 1.0);
    assert!(
        r.against(&b.faces[1], 1, lean, UP, 0.02),
        "a down-facing rounding holds"
    );
}

#[test]
fn a_groove_ceiling_is_no_tangent_noise() {
    let mesh = Mesh::default();
    let tri = |face: usize, n: V| Tri {
        a: [R, 0.0, 0.0],
        b: [R - 2.0, 0.0, 2.0],
        c: [R - 1.0, 1.0, 1.0],
        n,
        face,
        area: 0.5,
    };
    let up_lean = [0.0, 0.0, -1.0];
    // The convex rounding's rim chord is the mesh, and is let pass along the way out.
    let b = brep_of(vec![wall(), rounding(1, Some(false), [1.0, 0.0, 0.0], R)]);
    let r = Release::new(&b, &mesh, 1.0);
    assert!(
        r.tangent_noise(&b.faces[0], &tri(1, up_lean), UP),
        "the rim chord is noise"
    );
    // A concave groove's ceiling is a real hook, however it leans: it is not noise.
    let b = brep_of(vec![wall(), rounding(1, Some(true), [1.0, 0.0, 0.0], R)]);
    let r = Release::new(&b, &mesh, 1.0);
    assert!(
        !r.tangent_noise(&b.faces[0], &tri(1, up_lean), UP),
        "a groove is no noise"
    );
    // A rounding that stands out past the cylinder's radius is a real hook, not noise.
    let b = brep_of(vec![
        wall(),
        rounding(1, Some(false), [1.0, 0.0, 0.0], R + 1.0),
    ]);
    let r = Release::new(&b, &mesh, 1.0);
    assert!(
        !r.tangent_noise(&b.faces[0], &tri(1, up_lean), UP),
        "standing out is a hook"
    );
}
