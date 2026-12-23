//! A face with a tangent rounded end, as the reader meshes it (CamCraftLabs#1064): the edge is
//! no sharp corner and the straight wall is no undercut, while a real crease or overhang of the
//! same size is still found. Provenance: our own test geometry.

use crate::sharp::radius_across;
use crate::topo::is_sharp;
use crate::undercut::held_along;
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, Tri, V, cross, dot, len, scale, sub, unit};

/// A face of `kind` from points and triangles, each triangle turned so that its normal points
/// along `out` at its centre.
fn face(
    id: usize,
    kind: &str,
    vertices: Vec<V>,
    tris: Vec<[usize; 3]>,
    out: impl Fn(V) -> V,
) -> Face {
    let triangles = tris
        .into_iter()
        .map(|[a, b, c]| {
            let (pa, pb, pc) = (vertices[a], vertices[b], vertices[c]);
            let centre = scale(
                [
                    pa[0] + pb[0] + pc[0],
                    pa[1] + pb[1] + pc[1],
                    pa[2] + pb[2] + pc[2],
                ],
                1.0 / 3.0,
            );
            let n = cross(sub(pb, pa), sub(pc, pa));
            if dot(n, out(centre)) < 0.0 {
                [a, c, b]
            } else {
                [a, b, c]
            }
        })
        .collect();
    Face {
        id,
        kind: kind.into(),
        area: 0.0,
        normal: out(vertices[0]),
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

/// The bottom of a part, z = 0 for x <= 0 (normal -z), and a rounding of radius `r` that rises
/// from x = 0, from `from` to 90 degrees in rows of 4.5 degrees (an 18 mm rounding as the reader
/// cuts it), both across y from -5 to 5. `from` = 0 is tangent; more is a crease of that angle.
fn bottom_and_round(r: f64, from: f64) -> (Face, Face) {
    let bottom = face(
        0,
        "plane",
        vec![
            [-20.0, -5.0, 0.0],
            [0.0, -5.0, 0.0],
            [0.0, 5.0, 0.0],
            [-20.0, 5.0, 0.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
        |_| [0.0, 0.0, -1.0],
    );
    let rows = ((90.0 - from) / 4.5).round() as usize;
    let at = |k: usize| (from + (90.0 - from) * k as f64 / rows as f64).to_radians();
    // Rounded so that the crease starts at x = 0 on the bottom.
    let x0 = r * at(0).sin();
    let z0 = r * (1.0 - at(0).cos());
    // Three columns: the points of two equal circles on one axis would lie on a sphere, and a
    // sphere's normal is exact.
    let ys = [-5.0, 0.0, 5.0];
    let mut vertices = Vec::new();
    for k in 0..=rows {
        let t = at(k);
        for y in ys {
            vertices.push([r * t.sin() - x0, y, r * (1.0 - t.cos()) - z0]);
        }
    }
    let w = ys.len();
    let tris = (0..rows)
        .flat_map(|k| (0..w - 1).map(move |j| (k * w + j, (k + 1) * w + j)))
        .flat_map(|(a, b)| [[a, a + 1, b + 1], [a, b + 1, b]])
        .collect();
    let round = face(1, "other", vertices, tris, move |p| {
        // Outward from the axis of the rounding, at x = -x0, z = r - z0.
        unit([p[0] + x0, 0.0, p[2] - (r - z0)])
    });
    (bottom, round)
}

#[test]
fn a_tangent_rounded_end_is_no_sharp_corner() {
    // The first row of the rounding leans 2.25 degrees from the bottom, more than the limit
    // of a sharp edge (about 1.1 degrees): before CamCraftLabs#1064 it was a sharp corner.
    let (bottom, round) = bottom_and_round(18.0, 0.0);
    assert!(!is_sharp(&bottom, &round, [0.0, 0.0, 0.0]));
    assert!(!is_sharp(&round, &bottom, [0.0, 0.0, 0.0]));
}

#[test]
fn a_real_crease_into_a_rounded_end_is_still_sharp() {
    // The same rounding that starts at 5 degrees: a crease of 5 degrees at the bottom edge.
    let (bottom, round) = bottom_and_round(18.0, 5.0);
    assert!(is_sharp(&bottom, &round, [0.0, 0.0, 0.0]));
    // A square edge, of course.
    let (bottom, round) = bottom_and_round(18.0, 85.5);
    assert!(is_sharp(&bottom, &round, [0.0, 0.0, 0.0]));
}

#[test]
fn a_tangent_rounding_keeps_its_radius() {
    // No longer a sharp corner, the rounding is measured across the edge from its mesh: an
    // 18 mm round passes the 4.76 mm of ROTO-CORNER, a 1 mm one does not (the medallion).
    for r in [18.0, 1.0] {
        let (bottom, round) = bottom_and_round(r, 0.0);
        let got = radius_across(&round, &bottom, [0.0, 0.0, 0.0]).expect("a radius");
        assert!((got - r).abs() < 0.01 * r, "{r} mm round read as {got} mm");
        assert_eq!(radius_across(&bottom, &round, [0.0, 0.0, 0.0]), None);
    }
}

/// A triangle of face `face`, with its normal.
fn tri(face: usize, a: V, b: V, c: V) -> Tri {
    let x = cross(sub(b, a), sub(c, a));
    Tri {
        a,
        b,
        c,
        n: unit(x),
        face,
        area: len(x) / 2.0,
    }
}

const R: f64 = 25.0;

/// A cylinder of radius 25 along z (face 0) with one chord triangle at x = 24.97 (the reader's
/// chord error), and a triangle of the face above it (face 1) at z = 62 that reaches out to
/// x = `reach`.
fn wall_and_cap(reach: f64) -> (Brep, Mesh) {
    let wall = Face {
        id: 0,
        kind: "cylinder".into(),
        area: 0.0,
        normal: [1.0, 0.0, 0.0],
        origin: Some([0.0; 3]),
        axis: Some([0.0, 0.0, 1.0]),
        radius: Some(R),
        concave: Some(false),
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    let mut cap = wall.clone();
    (cap.id, cap.kind, cap.axis, cap.radius, cap.concave) = (1, "other".into(), None, None, None);
    let c = 24.97;
    let tris = vec![
        tri(0, [c, -2.0, 18.0], [c, 2.0, 18.0], [c, 2.0, 62.0]),
        tri(0, [c, -2.0, 18.0], [c, 2.0, 62.0], [c, -2.0, 62.0]),
        // Faces down, against the pull, as the underside of the rounded end does.
        tri(1, [20.0, -2.0, 62.0], [20.0, 2.0, 62.5], [reach, 0.0, 62.0]),
    ];
    let mesh = Mesh {
        tris,
        lo: [0.0, -2.0, 18.0],
        hi: [R + 1.0, 2.0, 62.5],
        index: Default::default(),
    };
    (
        Brep {
            volume: 0.0,
            faces: vec![wall, cap],
            edges: Vec::new(),
        },
        mesh,
    )
}

const UP: V = [0.0, 0.0, 1.0];

#[test]
fn a_tangent_rounded_end_does_not_hold_the_straight_wall() {
    // The cap reaches out past the chord, but not past the true wall at 25 mm: before
    // CamCraftLabs#1064 the ray from the chord met it, an undercut of 0.05 %.
    let (brep, mesh) = wall_and_cap(24.999);
    assert!(!held_along(
        &brep,
        &mesh,
        0,
        [24.97, 0.0, 50.0],
        [1.0, 0.0, 0.0],
        UP
    ));
}

#[test]
fn a_cap_that_stands_out_past_the_wall_still_holds_it() {
    // 0.01 mm past the true wall, less than the false undercut of the issue: a real hook.
    let (brep, mesh) = wall_and_cap(R + 0.01);
    assert!(held_along(
        &brep,
        &mesh,
        0,
        [24.97, 0.0, 50.0],
        [1.0, 0.0, 0.0],
        UP
    ));
}

#[test]
fn a_hole_keeps_its_ray_on_the_chord() {
    // A hole's wall is not moved to its true circle: the faces around it end at chords inside
    // it, so a ray from the true circle would meet them (the hole_edge test part).
    let (mut brep, mesh) = wall_and_cap(24.999);
    brep.faces[0].concave = Some(true);
    assert!(held_along(
        &brep,
        &mesh,
        0,
        [24.97, 0.0, 50.0],
        [1.0, 0.0, 0.0],
        UP
    ));
}
