//! The opening of an upright hole into a cross bore stays open wherever the bore's seam is
//! (CamCraftLabs#1650): a bore along Y with an upright hole into it from +z, meshed with the seam
//! of the bore at each 45 degrees. At every seam the area of the mesh and the exact area of the
//! wall agree, and no triangle lands off the wall. Provenance: our own tests on our own part.

use machinability::geom::{V, cross, len, sub};
use machinability_web::mesh::{CylinderChart, FaceMesh, boundary_area, mesh_face};

/// The bore: D12 along Y through the origin, 40 mm long (y from -20 to 20).
const R: f64 = 6.0;
const HALF: f64 = 20.0;
/// The upright hole: D5 about Z through the origin, from +z into the bore.
const DR: f64 = 2.5;
/// Points round each ring of the bore and round the opening.
const N: usize = 64;
const M: usize = 128;

/// The exact area of the bore wall with its opening: the whole wall less the part of it inside
/// the upright hole, by a fine quadrature over the angle round the bore.
fn exact_area() -> f64 {
    let full = std::f64::consts::TAU * R * 2.0 * HALF;
    // The wall inside the hole lies at |cos phi| <= DR / R, on the +z half (the hole comes from
    // above): phi from acos(DR/R) to pi - acos(DR/R); the wall element is R dphi dt and the hole
    // reaches from t = -sqrt(DR^2 - R^2 cos^2 phi) to +that.
    let lo = (DR / R).acos();
    let hi = std::f64::consts::PI - lo;
    let n = 100_000;
    let sum = (0..n)
        .map(|i| {
            let phi = lo + (hi - lo) * (i as f64 + 0.5) / n as f64;
            (DR * DR - R * R * phi.cos().powi(2)).max(0.0).sqrt()
        })
        .sum::<f64>();
    full - 2.0 * R * (hi - lo) / n as f64 * sum
}

/// The chart of the bore with its seam at `seam` degrees from +x in the x-z plane.
fn chart(seam: f64) -> CylinderChart {
    let t = seam.to_radians();
    let x = [t.cos(), 0.0, t.sin()];
    CylinderChart {
        o: [0.0; 3],
        axis: [0.0, 1.0, 0.0],
        x,
        y: cross([0.0, 1.0, 0.0], x),
        r: R,
        sense: -1.0,
    }
}

/// A point of the bore wall at the angle `phi` from the seam direction and the height `y`.
fn wall(phi: f64, y: f64, chart: &CylinderChart) -> V {
    [
        R * (chart.x[0] * phi.cos() + chart.y[0] * phi.sin()),
        y,
        R * (chart.x[2] * phi.cos() + chart.y[2] * phi.sin()),
    ]
}

/// The outer loop of the bore wall as a STEP file writes it: the seam up, the far ring round, the
/// seam down and the near ring back (as holepart's `wall_of` does), so the loop starts on the seam.
fn outer(chart: &CylinderChart) -> Vec<V> {
    let step = std::f64::consts::TAU / N as f64;
    let mut lp = vec![wall(0.0, -HALF, chart), wall(0.0, HALF, chart)];
    for j in 1..N {
        lp.push(wall(j as f64 * step, HALF, chart));
    }
    lp.push(wall(0.0, HALF, chart));
    lp.push(wall(0.0, -HALF, chart));
    for j in (1..N).rev() {
        lp.push(wall(j as f64 * step, -HALF, chart));
    }
    lp
}

/// The opening: where the upright hole comes out in the wall, the upper intersection of the two
/// cylinders, as one closed loop of `M` points.
fn opening() -> Vec<V> {
    (0..M)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / M as f64;
            let x = DR * a.cos();
            [x, DR * a.sin(), (R * R - x * x).sqrt()]
        })
        .collect()
}

/// The area of the mesh triangles.
fn mesh_area(m: &FaceMesh) -> f64 {
    m.triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| m.vertices[i]);
            len(cross(sub(b, a), sub(c, a))) / 2.0
        })
        .sum()
}

/// No vertex off the wall of the bore.
fn on_the_wall(seam: f64, m: &FaceMesh) {
    for v in &m.vertices {
        let d = sub(*v, [0.0, v[1], 0.0]);
        assert!(
            (len(d) - R).abs() < 1e-9 && v[1].abs() <= HALF + 1e-9,
            "seam {seam} degrees: a vertex off the wall: {v:?}"
        );
    }
}

#[test]
fn the_opening_stays_open_at_every_seam() {
    let exact = exact_area();
    assert!((exact - 1487.9).abs() < 0.5, "the exact area is {exact}");
    // At 90 degrees the seam runs through the opening itself; a file then writes the wall as one
    // loop with the seam cut in two (below), not as a loop with a hole in it.
    for seam in [0.0, 45.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        let chart = chart(seam);
        let loops = [outer(&chart), opening()];
        let m = mesh_face(&chart, &loops, -1.0, 0.1).expect("the face meshes");
        let got = mesh_area(&m);
        assert!(
            (got - exact).abs() < 0.002 * exact,
            "seam {seam} degrees: the mesh is {got} mm2, the exact area is {exact} mm2"
        );
        on_the_wall(seam, &m);
        // The exact area of the same loops (the shoelace in (u, v)) agrees too.
        let area = boundary_area(&chart, &loops).expect("the area of a cylinder");
        assert!(
            (area - exact).abs() < 0.002 * exact,
            "seam {seam} degrees: the boundary area is {area} mm2, the exact area is {exact} mm2"
        );
    }
}

/// The bounds of a STEP face are a set: a file may list an opening before the outer loop. The
/// drill goes right through here, so the wall has two openings, and both stay open in every order
/// of the three loops, with the seam at each 15 degrees that does not run through an opening
/// (they reach 24.6 degrees to each side of 90 and of 270 degrees).
#[test]
fn two_openings_stay_open_in_every_order_of_the_loops() {
    let full = std::f64::consts::TAU * R * 2.0 * HALF;
    let exact = full - 2.0 * (full - exact_area());
    let below: Vec<V> = opening().iter().map(|p| [p[0], p[1], -p[2]]).collect();
    let mut wrong = Vec::new();
    for seam in (0..360i32).step_by(15) {
        if (seam % 180 - 90).abs() < 25 {
            continue;
        }
        let chart = chart(f64::from(seam));
        let named = [
            ("outer", outer(&chart)),
            ("upper", opening()),
            ("lower", below.clone()),
        ];
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let names = order.map(|i| named[i].0);
            let loops = order.map(|i| named[i].1.clone());
            let m = mesh_face(&chart, &loops, -1.0, 0.1).expect("the face meshes");
            let got = mesh_area(&m);
            // With an opening covered the mesh is 2.7% too large.
            if (got - exact).abs() >= 0.004 * exact {
                wrong.push(format!("seam {seam} degrees, {names:?}: {got:.1} mm2"));
            }
            on_the_wall(f64::from(seam), &m);
        }
    }
    assert!(
        wrong.is_empty(),
        "the exact area is {exact:.1} mm2, but: {wrong:#?}"
    );
}

/// The seam at 90 degrees runs through the opening: the file cuts the seam where the opening
/// crosses it (at y = +-DR, the top of the bore) and the wall is one loop, dipping into the
/// opening at both sides of the unrolled band. The mesher keeps the opening open here too.
#[test]
fn the_opening_stays_open_when_the_seam_runs_through_it() {
    let exact = exact_area();
    let chart = chart(90.0);
    let op = opening();
    let i90 = M / 4; // (0, +DR, R): where the opening crosses the seam above the bore.
    let i270 = 3 * M / 4; // (0, -DR, R): where it crosses below... on the +z side, under it.
    let step = std::f64::consts::TAU / N as f64;
    let mut lp = vec![wall(0.0, -HALF, &chart), op[i270]];
    // The opening's +x half, up to the crossing above.
    for p in op[i270..].iter().chain(op[..=i90].iter()).skip(2) {
        lp.push(*p);
    }
    lp.push(wall(0.0, HALF, &chart));
    for j in 1..N {
        lp.push(wall(j as f64 * step, HALF, &chart));
    }
    lp.push(wall(0.0, HALF, &chart));
    lp.push(wall(0.0, -DR, &chart));
    // The opening's -x half at the far side of the band, back down.
    for p in op[i90..=i270].iter().rev().skip(1) {
        lp.push(*p);
    }
    lp.push(wall(0.0, -HALF, &chart));
    for j in (1..N).rev() {
        lp.push(wall(j as f64 * step, -HALF, &chart));
    }
    let m = mesh_face(&chart, &[lp], -1.0, 0.1).expect("the face meshes");
    let got = mesh_area(&m);
    assert!(
        (got - exact).abs() < 0.002 * exact,
        "the mesh is {got} mm2, the exact area is {exact} mm2"
    );
    on_the_wall(90.0, &m);
}
