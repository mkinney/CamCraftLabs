//! A crease into a freeform face whose bend grows away from the edge (CamCraftLabs#1078): the
//! circle through the first rows makes it look tangent, the rows further on show that it is not.
//! Provenance: our own test geometry.

use crate::sharp::radius_across;
use crate::tangent_round_tests::{bottom_and_rows, face};
use crate::topo::is_sharp;
use machinability::brep::Face;
use machinability::geom::unit;

/// The bottom of a part, z = 0 for x <= 0 (normal -z), and a face across y from -5 to 5 through
/// rows at x = 0, 1, 2, ... with heights `z(x)`, its normal down.
fn bottom_and_curve(
    rows: usize,
    z: impl Fn(f64) -> f64,
    slope: impl Fn(f64) -> f64,
) -> (Face, Face) {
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
    let ys = [-5.0, 0.0, 5.0];
    let mut vertices = Vec::new();
    for k in 0..rows {
        let x = k as f64;
        for y in ys {
            vertices.push([x, y, z(x)]);
        }
    }
    let w = ys.len();
    let tris = (0..rows - 1)
        .flat_map(|k| (0..w - 1).map(move |j| (k * w + j, (k + 1) * w + j)))
        .flat_map(|(a, b)| [[a, a + 1, b + 1], [a, b + 1, b]])
        .collect();
    let curve = face(1, "other", vertices, tris, move |p| {
        unit([slope(p[0]), 0.0, -1.0])
    });
    (bottom, curve)
}

#[test]
fn a_crease_into_a_face_that_bends_more_further_on_is_sharp() {
    // z = -0.04x - 0.03x^2 - 0.02x^3: an inside crease of 2.29 degrees at x = 0. The circle
    // through the rows at x = 0, 1 and 2 is tangent to the bottom (a 5.87 mm rounding); the row
    // at x = 3 lies 0.1 mm off it. Main before CamCraftLabs#1075 found this crease.
    let z = |x: f64| -0.04 * x - 0.03 * x * x - 0.02 * x * x * x;
    let slope = |x: f64| -0.04 - 0.06 * x - 0.06 * x * x;
    let (bottom, curve) = bottom_and_curve(4, z, slope);
    assert!(is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn a_crease_whose_refits_swing_round_the_edge_is_sharp() {
    // z = -0.04x - 0.04x^2 - 0.08x^3: an inside crease of 2.29 degrees. Refitted four times along
    // each new direction, the cubic swings 2.86, 0.43, 1.96, 0.94 degrees and stopped at a
    // tangent one; along the bottom it reads the 2.29 degrees.
    let z = |x: f64| -0.04 * x - 0.04 * x * x - 0.08 * x * x * x;
    let slope = |x: f64| -0.04 - 0.08 * x - 0.24 * x * x;
    let (bottom, curve) = bottom_and_curve(4, z, slope);
    assert!(is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn a_crease_into_a_steep_freeform_face_is_judged_against_the_bottom() {
    // z = -tan(2 deg) x + 0.1x^2 + 0.12x^3: an outside crease of 2 degrees into a face that rises
    // steeply. Fitted in the frame in which the cubic leaves the edge flat, it reads 0.65 degrees
    // and is lost; along the bottom it reads its 2 degrees, as the circle of main finds it.
    let k = 2.0_f64.to_radians().tan();
    let z = move |x: f64| -k * x + 0.1 * x * x + 0.12 * x * x * x;
    let slope = move |x: f64| -k + 0.2 * x + 0.36 * x * x;
    let (bottom, curve) = bottom_and_curve(4, z, slope);
    assert!(is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn a_smooth_face_with_a_fourth_order_bend_is_still_tangent() {
    // z = -0.04x^2 + 0.015x^3 - 0.005x^4 starts flat on the bottom. The cubic through its rows
    // leans 1.69 degrees at the edge, but only by bending back between the rows.
    let z = |x: f64| -0.04 * x * x + 0.015 * x * x * x - 0.005 * x * x * x * x;
    let slope = |x: f64| -0.08 * x + 0.045 * x * x - 0.02 * x * x * x;
    let (bottom, curve) = bottom_and_curve(4, z, slope);
    assert!(!is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(!is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn a_crease_into_a_fourth_order_face_with_five_rows_is_sharp() {
    // z = -0.04x - 0.1x^2 - 0.03x^3 + 0.005x^4: an inside crease of 2.29 degrees. The cubic
    // through the rows at x = 1, 2 and 3 leans 0.57 degrees; the row at x = 4 shows the rest.
    let z = |x: f64| -0.04 * x - 0.1 * x * x - 0.03 * x.powi(3) + 0.005 * x.powi(4);
    let slope = |x: f64| -0.04 - 0.2 * x - 0.09 * x * x + 0.02 * x.powi(3);
    let (bottom, curve) = bottom_and_curve(5, z, slope);
    assert!(is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn a_smooth_fourth_order_face_with_five_rows_is_still_tangent() {
    // z = -0.08x^2 + 0.022x^3 - 0.005x^4 starts flat on the bottom. The cubic through the rows
    // at x = 1, 2 and 3 leans 1.7 degrees there and bends one way only; the row at x = 4 shows
    // that it is flat.
    let z = |x: f64| -0.08 * x * x + 0.022 * x.powi(3) - 0.005 * x.powi(4);
    let slope = |x: f64| -0.16 * x + 0.066 * x * x - 0.02 * x.powi(3);
    let (bottom, curve) = bottom_and_curve(5, z, slope);
    assert!(!is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(!is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn creases_into_freeform_faces_of_any_bend_are_found_and_tangent_ones_are_not() {
    // z = -tan(crease) x - b x^2 - c x^3, rows 1 mm apart: bends from none to the 2.29 degree
    // case of the issue, growing or shrinking away from the edge, to either side. With four rows
    // (three points) a tangent end of a bend that grows may keep the corner that main gives it:
    // the three points cannot tell it from a crease into a fourth-order face, and such a crease
    // that main finds must stay. With five rows the quartic tells them apart.
    for (crease, rows) in [-5.0_f64, -3.0, -2.0, -1.5, 0.0, 1.5, 2.0, 3.0, 5.0]
        .into_iter()
        .flat_map(|crease| [(crease, 4), (crease, 5)])
    {
        for (b, c) in [
            (0.0, 0.0),
            (0.03, 0.02),
            (0.03, -0.004),
            (0.01, 0.03),
            (-0.03, -0.02),
        ] {
            let k = crease.to_radians().tan();
            let z = move |x: f64| -k * x - b * x * x - c * x * x * x;
            let slope = move |x: f64| -k - 2.0 * b * x - 3.0 * c * x * x;
            let (bottom, curve) = bottom_and_curve(rows, z, slope);
            let sharp = is_sharp(&bottom, &curve, [0.0; 3]);
            // Main before CamCraftLabs#1075 judged the triangles of the first row: a crease that
            // they show stays sharp. One that the bend lays flat in the first row, as main
            // before it, is not found (to the inside 1.5 to 3 degrees here).
            let row = z(1.0).atan().sin().abs() > 0.02;
            let what = format!("crease {crease} deg, b {b}, c {c}, {rows} rows");
            if crease == 0.0 && rows == 5 {
                assert!(!sharp, "{what}");
            } else if crease != 0.0 && row {
                assert!(sharp, "{what}");
            }
        }
    }
}

#[test]
fn a_freeform_rounding_that_bends_more_further_on_is_still_tangent() {
    // The same bend with no crease: z = -0.03x^2 - 0.02x^3 starts flat on the bottom. With five
    // rows the quartic and the cubic through them agree that it is tangent. (With four, the circle
    // makes it a corner, as on main: see the test below.)
    let z = |x: f64| -0.03 * x * x - 0.02 * x * x * x;
    let slope = |x: f64| -0.06 * x - 0.06 * x * x;
    let (bottom, curve) = bottom_and_curve(5, z, slope);
    assert!(!is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(!is_sharp(&curve, &bottom, [0.0; 3]));
    // Its bend at the edge: z'' = -0.06, a radius of 16.7 mm, with four rows or five.
    for rows in [4, 5] {
        let (_, curve) = bottom_and_curve(rows, z, slope);
        let got = radius_across(&curve, [0.0; 3]).expect("a radius");
        assert!((got - 1.0 / 0.06).abs() < 0.5, "{rows} rows: {got} mm");
    }
}

#[test]
fn a_crease_that_the_circle_finds_through_four_rows_stays() {
    // z = -tan(2 deg) x + 0.1x^2 + 0.005x^4: an outside crease of 2 degrees. The cubic through
    // the rows at x = 1, 2 and 3 reads less than 1.1 degrees, the circle more: three points cannot
    // tell this face from a tangent cubic, and main finds the crease, so it stays.
    let k = 2.0_f64.to_radians().tan();
    let z = move |x: f64| -k * x + 0.1 * x * x + 0.005 * x.powi(4);
    let slope = move |x: f64| -k + 0.2 * x + 0.02 * x.powi(3);
    let (bottom, curve) = bottom_and_curve(4, z, slope);
    assert!(is_sharp(&bottom, &curve, [0.0; 3]));
    assert!(is_sharp(&curve, &bottom, [0.0; 3]));
}

#[test]
fn the_fluted_cup_keeps_no_sharp_edge() {
    // Its corner patches (spheres) meet tori whose points, turned round the edge, show no single
    // curve: there the next row says nothing, and a cubic through it made one tangent edge sharp.
    let path = format!(
        "{}/../../data/mold/examples/fluted-cup.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the fluted cup");
    let brep = machinability::brep::Brep::from_json(&text).expect("a part");
    for e in &brep.edges {
        if let Some((a, b)) = crate::topo::pair(&brep, e) {
            assert!(!is_sharp(a, b, e.mid), "F{} F{} at {:?}", a.id, b.id, e.mid);
        }
    }
}

#[test]
fn roundings_of_any_radius_and_rows_read_as_before() {
    // A circle keeps its next row on the circle, so the cubic never comes in: a tangent end is
    // no corner and keeps its radius, and a crease of 5 or 10 degrees either way stays sharp.
    for r in [0.5, 1.0, 4.0, 4.76, 18.0, 50.0] {
        for first in [1.5, 3.0, 4.5, 8.0] {
            let mut rows: Vec<f64> = (0..=19)
                .map(|k| first + (90.0 - first) * k as f64 / 19.0)
                .collect();
            rows.insert(0, 0.0);
            let (bottom, round) = bottom_and_rows(r, &rows);
            assert!(!is_sharp(&bottom, &round, [0.0; 3]), "R{r}, {first} deg");
            let got = radius_across(&round, [0.0; 3]).expect("a radius");
            assert!((got - r).abs() < 1e-6 * r, "R{r}, {first} deg: {got} mm");
            // Not where the first row leans back over the crease, so that its triangles show
            // less than 2 degrees (8 degrees wide into -5): no version finds that one.
            for crease in [-10.0, -5.0, 5.0, 10.0_f64] {
                if (crease + first / 2.0).abs() < 2.0 {
                    continue;
                }
                let rows: Vec<f64> = rows.iter().map(|a| a + crease).collect();
                let (bottom, round) = bottom_and_rows(r, &rows);
                assert!(
                    is_sharp(&bottom, &round, [0.0; 3]),
                    "R{r}, {first} deg, crease {crease}"
                );
            }
        }
    }
}
