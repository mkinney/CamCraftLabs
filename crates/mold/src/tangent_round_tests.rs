//! A face with a tangent rounded end, as the reader meshes it (CamCraftLabs#1064): the edge is
//! no sharp corner and the straight wall is no undercut, while a real crease or overhang of the
//! same size is still found. Provenance: our own test geometry.

use crate::release::Release;
use crate::sharp::radius_across;
use crate::topo::is_sharp;
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, V, cross, dot, scale, sub, unit};

/// A face of `kind` from points and triangles, each triangle turned so that its normal points
/// along `out` at its centre.
pub(crate) fn face(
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
        tolerance: 0.0,
        vertices,
        triangles,
    }
}

/// The bottom of a part, z = 0 for x <= 0 (normal -z), and a rounding of radius `r` that rises
/// from x = 0 through rows at the angles `rows` (degrees), both across y from -5 to 5. A first
/// angle of 0 is tangent; more is an outside crease of that angle, less an inside one.
pub(crate) fn bottom_and_rows(r: f64, rows: &[f64]) -> (Face, Face) {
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
    // Moved so that the crease starts at x = 0 on the bottom.
    let from = rows[0].to_radians();
    let (x0, z0) = (r * from.sin(), r * (1.0 - from.cos()));
    // Three columns: the points of two equal circles on one axis would lie on a sphere, and a
    // sphere's normal is exact.
    let ys = [-5.0, 0.0, 5.0];
    let mut vertices = Vec::new();
    for t in rows.iter().map(|a| a.to_radians()) {
        for y in ys {
            vertices.push([r * t.sin() - x0, y, r * (1.0 - t.cos()) - z0]);
        }
    }
    let w = ys.len();
    let tris = (0..rows.len() - 1)
        .flat_map(|k| (0..w - 1).map(move |j| (k * w + j, (k + 1) * w + j)))
        .flat_map(|(a, b)| [[a, a + 1, b + 1], [a, b + 1, b]])
        .collect();
    let round = face(1, "other", vertices, tris, move |p| {
        // Outward from the axis of the rounding, at x = -x0, z = r - z0.
        unit([p[0] + x0, 0.0, p[2] - (r - z0)])
    });
    (bottom, round)
}

/// The angles from `from` to 90 degrees in even rows of about 4.5 degrees (an 18 mm rounding as
/// the reader cuts it).
fn even(from: f64) -> Vec<f64> {
    let rows = ((90.0 - from) / 4.5).round() as usize;
    (0..=rows)
        .map(|k| from + (90.0 - from) * k as f64 / rows as f64)
        .collect()
}

/// [`bottom_and_rows`] with [`even`] rows.
fn bottom_and_round(r: f64, from: f64) -> (Face, Face) {
    bottom_and_rows(r, &even(from))
}

/// The rows of [`even`] from 0, but the first and the last one `first` degrees wide.
fn uneven(first: f64) -> Vec<f64> {
    let mut rows = even(0.0);
    let last = rows.len() - 2;
    (rows[1], rows[last]) = (first, 90.0 - first);
    rows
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
    // The same crease to the inside, where the lean of the first row hides half of it.
    let (bottom, round) = bottom_and_round(18.0, -5.0);
    assert!(is_sharp(&bottom, &round, [0.0, 0.0, 0.0]));
    assert!(is_sharp(&round, &bottom, [0.0, 0.0, 0.0]));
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
        let got = radius_across(&round, [0.0, 0.0, 0.0]).expect("a radius");
        assert!((got - r).abs() < 0.01 * r, "{r} mm round read as {got} mm");
        assert_eq!(radius_across(&bottom, [0.0, 0.0, 0.0]), None);
    }
}

#[test]
fn rows_of_any_width_give_the_same_radius_and_no_corner() {
    // A 4 mm rounding (under the 4.76 mm of ROTO-CORNER) whose first and last rows are wider or
    // narrower than the next ones: one bend and one width alone read 5.33 mm at 6 degrees.
    for first in [1.5, 3.0, 6.0, 8.0] {
        let (bottom, round) = bottom_and_rows(4.0, &uneven(first));
        let got = radius_across(&round, [0.0; 3]).expect("a radius");
        assert!((got - 4.0).abs() < 1e-6, "{first} deg: {got} mm");
        assert!(!is_sharp(&bottom, &round, [0.0; 3]), "{first} deg");
        // The far end of the rounding, against the wall it runs into.
        let wall = face(
            2,
            "plane",
            vec![
                [4.0, -5.0, 4.0],
                [4.0, 5.0, 4.0],
                [4.0, 5.0, 20.0],
                [4.0, -5.0, 20.0],
            ],
            vec![[0, 1, 2], [0, 2, 3]],
            |_| [1.0, 0.0, 0.0],
        );
        let end = [4.0, 0.0, 4.0];
        let got = radius_across(&round, end).expect("a radius");
        assert!((got - 4.0).abs() < 1e-6, "{first} deg, far end: {got} mm");
        assert!(!is_sharp(&round, &wall, end), "{first} deg, far end");
    }
}

/// The top of a round part, from its flat (z = 0, radius 7) into an 18 mm rounding that starts at
/// `from` degrees, as the reader cuts a turned part: each row is turned by half a step from the
/// one before, so the triangles at the round edge lean by the chords of the edge too.
fn turned(from: f64) -> (Face, Face) {
    let (steps, r0, r) = (40, 7.0, 18.0);
    let ring = |rad: f64, z: f64, off: f64| {
        (0..steps).map(move |j| {
            let a = (j as f64 + off) * std::f64::consts::TAU / steps as f64;
            [rad * a.cos(), rad * a.sin(), z]
        })
    };
    let mut flat: Vec<V> = ring(r0, 0.0, 0.0).collect();
    flat.push([0.0; 3]);
    let fan = (0..steps).map(|j| [j, (j + 1) % steps, steps]).collect();
    let flat = face(0, "plane", flat, fan, |_| [0.0, 0.0, 1.0]);
    let rows = [0.0, 4.6, 6.9, 9.2];
    let at = |a: f64| {
        let (t, f) = ((a + from).to_radians(), from.to_radians());
        (r0 + r * (t.sin() - f.sin()), r * (t.cos() - f.cos()))
    };
    let mut vertices = Vec::new();
    for (k, a) in rows.iter().enumerate() {
        let (rad, z) = at(*a);
        vertices.extend(ring(rad, z, (k % 2) as f64 / 2.0));
    }
    let mut tris = Vec::new();
    for k in 0..rows.len() - 1 {
        for j in 0..steps {
            let next = (j + 1) % steps;
            let (a, b) = (k * steps, (k + 1) * steps);
            if k % 2 == 0 {
                tris.extend([[a + j, a + next, b + j], [a + next, b + next, b + j]]);
            } else {
                tris.extend([[a + j, b + next, b + j], [a + j, a + next, b + next]]);
            }
        }
    }
    (flat, face(1, "other", vertices, tris, |_| [0.0, 0.0, 1.0]))
}

#[test]
fn a_round_edge_shows_a_crease_and_no_false_corner() {
    let half_step = std::f64::consts::PI / 40.0;
    // At a mesh point of the edge, and between two of them.
    for a in [0.0, half_step] {
        let mid = [7.0 * a.cos(), 7.0 * a.sin(), 0.0];
        let (flat, round) = turned(0.0);
        assert!(!is_sharp(&flat, &round, mid));
        let got = radius_across(&round, mid).expect("a radius");
        assert!((got - 18.0).abs() < 1e-6, "{got} mm");
        // A crease of 5 degrees to either side.
        for from in [5.0, -5.0] {
            let (flat, round) = turned(from);
            assert!(is_sharp(&flat, &round, mid), "{from} deg");
        }
    }
}

#[test]
fn the_seam_of_a_split_cone_is_no_corner() {
    // A cone (25 degrees from its axis) in two halves: the triangles on either side of the
    // straight seam at y = 0 differ by 9 degrees in turn, the surface does not.
    let half = |id: usize, side: f64| {
        let mut vertices = Vec::new();
        for j in 0..=4 {
            let a = side * (j as f64 * 9.0_f64).to_radians();
            for z in [0.0, 6.0] {
                let r: f64 = 10.0 + z * 25.0_f64.to_radians().tan();
                vertices.push([r * a.cos(), r * a.sin(), z]);
            }
        }
        let tris = (0..4)
            .flat_map(|j| [[2 * j, 2 * j + 1, 2 * j + 3], [2 * j, 2 * j + 3, 2 * j + 2]])
            .collect();
        face(id, "cone", vertices, tris, |p| [p[0], p[1], 0.0])
    };
    let mid = [10.0 + 3.0 * 25.0_f64.to_radians().tan(), 0.0, 3.0];
    assert!(!is_sharp(&half(0, 1.0), &half(1, -1.0), mid));
    // The rim of the cone, against a flat, is a real corner.
    let flat = face(
        2,
        "plane",
        vec![[0.0; 3], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
        vec![[0, 1, 2]],
        |_| [0.0, 0.0, -1.0],
    );
    assert!(is_sharp(&half(0, 1.0), &flat, [10.0, 0.0, 0.0]));
}

/// The radius of the wall, and half the angle of its one chord (radians).
const R: f64 = 25.0;
const HALF: f64 = 0.05;

/// The point at `angle` on the circle of radius `r` at height `z`.
fn on(r: f64, angle: f64, z: f64) -> V {
    [r * angle.cos(), r * angle.sin(), z]
}

/// A face with the cylinder data of the wall.
fn wall(concave: bool) -> Face {
    let vertices = vec![
        on(R, -HALF, 18.0),
        on(R, HALF, 18.0),
        on(R, HALF, 62.0),
        on(R, -HALF, 62.0),
    ];
    let mut f = face(0, "cylinder", vertices, vec![[0, 1, 2], [0, 2, 3]], |_| {
        [1.0, 0.0, 0.0]
    });
    f.origin = Some([0.0; 3]);
    f.axis = Some([0.0, 0.0, 1.0]);
    f.radius = Some(R);
    f.concave = Some(concave);
    f
}

/// Whether the middle of the chord of `wall` (z 50) is held going up under face `above`.
fn held_under(wall: Face, above: Face) -> bool {
    let brep = Brep {
        volume: 0.0,
        faces: vec![wall, above],
        edges: Vec::new(),
    };
    let mesh = Mesh::from_brep(&brep);
    let chord = [R * HALF.cos(), 0.0, 50.0];
    Release::new(&brep, &mesh, 1.0).holds(chord, [1.0, 0.0, 0.0], 0, [0.0, 0.0, 1.0])
}

/// The rim of a rounded end above the wall, as the reader cuts the float: two corners on the
/// circle at z 62 and one a little inside it at `z`, on a surface that leans in above them. With
/// `r` = [`R`] it is tangent to the wall. `half` is half the angle between the two corners.
fn rounded_end(r: f64, half: f64) -> Face {
    let vertices = vec![
        on(r, -half, 62.0),
        on(r, half, 62.0),
        on(r - 0.028, 0.0, 63.006),
        on(r - 0.4, -half, 65.0),
        on(r - 0.4, half, 65.0),
    ];
    let tris = vec![[0, 1, 2], [0, 2, 3], [1, 4, 2], [2, 4, 3]];
    face(1, "other", vertices, tris, |_| [1.0, 0.0, 0.0])
}

#[test]
fn a_tangent_rounded_end_does_not_hold_the_straight_wall() {
    // The corner at 24.972 mm stands out past the chord of the rim (24.969 mm), so that one
    // triangle faces down, over the wall's chord: before CamCraftLabs#1064 it held the wall.
    assert!(!held_under(wall(false), rounded_end(R, HALF)));
}

#[test]
fn a_rounded_end_that_stands_out_past_the_wall_still_holds_it() {
    // The same triangle on a rim 0.005 mm larger than the wall, less than the false undercut of
    // the issue: only its two corners show that it stands out past the wall's true radius.
    assert!(held_under(wall(false), rounded_end(R + 0.005, 0.06)));
}

#[test]
fn a_flat_cap_that_stands_out_past_the_wall_still_holds_it() {
    // A cap of radius 25.01 mm over the wall, both cut at the same angles: its underside covers
    // the wall's chord, though its own chord stays inside the wall's true radius.
    let r = R + 0.01;
    let under = |r: f64| {
        let vertices = vec![on(20.0, 0.0, 62.0), on(r, -HALF, 62.0), on(r, HALF, 62.0)];
        face(1, "plane", vertices, vec![[0, 1, 2]], |_| [0.0, 0.0, -1.0])
    };
    assert!((r * HALF.cos()) < R);
    assert!(held_under(wall(false), under(r)));
}

#[test]
fn an_overhang_inside_the_true_radius_still_holds_the_wall() {
    // A surface that really leans against the way out holds the wall also when none of its
    // points lies past the wall's radius: its bulge between them is not in the mesh.
    let vertices = vec![
        on(R, -HALF, 62.0),
        on(R, 0.0, 62.0),
        on(R, HALF, 62.0),
        on(20.0, 0.0, 60.0),
    ];
    let lip = face(1, "other", vertices, vec![[0, 1, 3], [1, 2, 3]], |_| {
        [0.0, 0.0, -1.0]
    });
    assert!(held_under(wall(false), lip));
}

#[test]
fn a_hole_keeps_its_test() {
    // The exception is for an outside cylinder only.
    assert!(held_under(wall(true), rounded_end(R, HALF)));
}
