//! The part's own mesh gives its volume and its projected area on the parting plane (the area
//! of its shadow, each point once), checked against hand-computed shapes (CamCraftLabs#233).

mod shapes;

use mold::mesh::{Tri, V, extents, from_reader_json, projected_area, volume};
use shapes::{cuboid, cup};

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

#[test]
fn a_box_has_its_volume_and_face_area() {
    let b = cuboid([1.0, 2.0, 3.0], [11.0, 7.0, 5.0]);
    close(volume(&b), 10.0 * 5.0 * 2.0, 1e-9);
    close(
        projected_area(&b, [0.0, 0.0, 1.0]).expect("area"),
        50.0,
        1e-9,
    );
    close(
        projected_area(&b, [1.0, 0.0, 0.0]).expect("area"),
        10.0,
        1e-9,
    );
    close(
        projected_area(&b, [0.0, -1.0, 0.0]).expect("area"),
        20.0,
        1e-9,
    );
}

#[test]
fn the_cup_counts_its_shadow_once() {
    let c = cup();
    close(volume(&c), 7152.0, 1e-6);
    // Along Z a line through the opening crosses the floor and the inside floor: half the sum
    // of the projected triangles would give 1200 + 36*26 = 2136; the shadow is 40*30 = 1200.
    close(
        projected_area(&c, [0.0, 0.0, 1.0]).expect("area"),
        1200.0,
        1e-6,
    );
    close(
        projected_area(&c, [0.0, 0.0, -1.0]).expect("area"),
        1200.0,
        1e-6,
    );
    // Along X the walls fill the 30 x 20 side; along Y the 40 x 20 side.
    close(
        projected_area(&c, [1.0, 0.0, 0.0]).expect("area"),
        600.0,
        1e-6,
    );
    close(
        projected_area(&c, [0.0, 1.0, 0.0]).expect("area"),
        800.0,
        1e-6,
    );
    let e = extents(&c, [0.0, 0.0, 1.0]).expect("extents");
    let mut plan = [e[0], e[1]];
    plan.sort_by(f64::total_cmp);
    close(plan[0], 30.0, 1e-9);
    close(plan[1], 40.0, 1e-9);
    close(e[2], 20.0, 1e-9);
}

#[test]
fn overlapping_shadows_are_counted_once() {
    // Two 10 x 10 plates, one above the other, offset by 5 in X and Y: 100 + 100 - 25 = 175.
    let mut t = cuboid([0.0, 0.0, 0.0], [10.0, 10.0, 1.0]);
    t.extend(cuboid([5.0, 5.0, 2.0], [15.0, 15.0, 3.0]));
    close(
        projected_area(&t, [0.0, 0.0, 1.0]).expect("area"),
        175.0,
        1e-6,
    );
}

#[test]
fn crossing_edges_inside_a_slab_are_not_smoothed_over() {
    // Review of PR 275: the projected edges of these two flat triangles cross inside a slab
    // in a way that a midpoint and quarter-point linearity test does not see, so a sampled
    // integral gave 24.857, below the true union. Exact: area A 20 + area B 12 minus their
    // convex intersection 200/29 (clipped by hand in exact fractions) = 728/29 = 25.1034...
    let a: Tri = [[5.0, 0.0, 0.0], [5.0, 8.0, 0.0], [0.0, 1.0, 0.0]];
    let b: Tri = [[0.0, 2.0, 0.0], [7.0, 6.0, 0.0], [6.0, 2.0, 0.0]];
    let pull = [0.0, 0.0, 1.0];
    close(projected_area(&[a], pull).expect("area"), 20.0, 1e-9);
    close(projected_area(&[b], pull).expect("area"), 12.0, 1e-9);
    close(
        projected_area(&[a, b], pull).expect("area"),
        728.0 / 29.0,
        1e-9,
    );
}

#[test]
fn many_crossing_triangles_match_an_exact_grid_count() {
    // Four triangles on a 0-8 integer grid whose edges cross each other many times. Their
    // union is checked against a count of cell centres inside any of them on a fine grid.
    let t = |p: [[f64; 2]; 3]| -> Tri { p.map(|q| [q[0], q[1], 0.0]) };
    let tris = [
        t([[0.0, 0.0], [8.0, 3.0], [2.0, 7.0]]),
        t([[1.0, 6.0], [7.0, 0.0], [8.0, 8.0]]),
        t([[0.0, 4.0], [6.0, 1.0], [5.0, 8.0]]),
        t([[3.0, 0.0], [4.0, 8.0], [0.0, 2.0]]),
    ];
    let got = projected_area(&tris, [0.0, 0.0, 1.0]).expect("area");
    let inside = |q: [f64; 2], tri: &Tri| {
        let s = |a: V, b: V| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        let (d0, d1, d2) = (s(tri[0], tri[1]), s(tri[1], tri[2]), s(tri[2], tri[0]));
        (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0)
    };
    let n = 2000;
    let h = 8.0 / n as f64;
    let mut count = 0usize;
    for i in 0..n {
        for j in 0..n {
            let q = [(i as f64 + 0.5) * h, (j as f64 + 0.5) * h];
            if tris.iter().any(|tri| inside(q, tri)) {
                count += 1;
            }
        }
    }
    let want = count as f64 * h * h;
    // The cell-centre count is off by at most the boundary cells: perimeter x h, well under 0.1.
    close(got, want, 0.1);
}

#[test]
fn a_cube_seen_along_its_diagonal_is_a_hexagon() {
    // The shadow of a convex solid along unit n is the sum of |n . face normal| x face area over
    // one side: for a 10 mm cube along (1,1,1)/sqrt 3, 3 x 100 / sqrt 3 = 100 sqrt 3.
    let c = cuboid([0.0; 3], [10.0; 3]);
    close(
        projected_area(&c, [1.0, 1.0, 1.0]).expect("area"),
        100.0 * 3f64.sqrt(),
        1e-6,
    );
    // A tilt in one plane: along (0, sin 30, cos 30) the shadow is 100 (cos 30 + sin 30).
    let (s, co) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
    close(
        projected_area(&c, [0.0, s, co]).expect("area"),
        100.0 * (co + s),
        1e-6,
    );
}

#[test]
fn a_zero_pull_or_empty_mesh_is_refused() {
    let c = cuboid([0.0; 3], [1.0; 3]);
    for pull in [[0.0; 3], [f64::NAN, 0.0, 1.0], [f64::INFINITY, 0.0, 1.0]] {
        assert_eq!(
            projected_area(&c, pull).unwrap_err(),
            "mold fit: the pull direction is zero"
        );
    }
    assert_eq!(
        extents(&[], [0.0, 0.0, 1.0]).unwrap_err(),
        "mold fit: the mesh has no triangles"
    );
    assert_eq!(
        from_reader_json(r#"{"volume": 1, "faces": []}"#).unwrap_err(),
        "mold fit: reader json has no triangles"
    );
    let bad_vertex = r#"{"volume": 1, "faces": [{"vertices": [], "triangles": [[12,1,2]]}]}"#;
    assert_eq!(
        from_reader_json(bad_vertex).unwrap_err(),
        "mold fit: reader json: vertex 12 out of range"
    );
    // Keep the parser's diagnostic intact when it is inserted into the catalog text.
    let input = "{";
    let parser_error = serde_json::from_str::<serde_json::Value>(input).unwrap_err();
    assert_eq!(
        from_reader_json(input).unwrap_err(),
        format!("mold fit: reader json: {parser_error}")
    );
}

#[test]
fn the_mesh_volume_of_a_reader_part_matches_the_reader() {
    // A STEP reader output already stored for machinability: the mesh volume agrees with the
    // volume OpenCascade gives for the solid (curved faces are faceted, so within 1 %).
    let text = include_str!("../../../data/machinability/parts/clean.brep.json");
    let (tris, reader) = from_reader_json(text).expect("reader json");
    let v = volume(&tris);
    assert!(reader > 0.0);
    assert!(
        ((v - reader) / reader).abs() < 0.01,
        "mesh {v}, reader {reader}"
    );
    let a = projected_area(&tris, [0.0, 0.0, 1.0]).expect("area");
    let e = extents(&tris, [0.0, 0.0, 1.0]).expect("extents");
    assert!(a > 0.0 && a <= e[0] * e[1] + 1e-6, "{a} in {e:?}");
}
