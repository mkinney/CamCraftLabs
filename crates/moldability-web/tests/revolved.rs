//! Round walls that are no cylinder (cones, balls, fillet rings) give the same findings at every
//! mesh size: a few of their strips lie near a circle, which must not cut the wall into "cylinders"
//! with sharp corners between them. Real cylinders beside such walls are still found.

use machinability::brep::Brep;
use mold::Settings;
use moldability_web::stl;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Segments round the axis.
const SIZES: [usize; 7] = [16, 24, 32, 48, 64, 96, 128];

/// The solid of a profile (r, z) from the axis back to the axis, revolved about Z in `n` segments (a
/// multiple of 4), as a binary STL file.
fn revolved(p: &[[f64; 2]], n: usize) -> Brep {
    rounded(p, n, [0.0, 0.0], 0.0)
}

/// As `revolved`, with the four quarters moved apart by `half` in X and Y (a box with round
/// corners), then turned by `tilt` (radians) about X and about Y.
fn rounded(p: &[[f64; 2]], n: usize, half: [f64; 2], tilt: f64) -> Brep {
    let (quarter, ring) = (n / 4 + 1, n + 4);
    let at = |i: usize, k: usize| -> [f64; 3] {
        let (q, step) = (k % ring / quarter, k % ring % quarter);
        let a = TAU * (q * (n / 4) + step) as f64 / n as f64;
        let (sx, sy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][q];
        let [r, z] = p[i];
        let (x, y) = (sx * half[0] + r * a.cos(), sy * half[1] + r * a.sin());
        let (s, c) = tilt.sin_cos();
        let (y, z) = (c * y - s * z, s * y + c * z);
        [c * x + s * z, y, c * z - s * x]
    };
    let mut tris: Vec<[[f64; 3]; 3]> = Vec::new();
    for i in 0..p.len() - 1 {
        for k in 0..ring {
            tris.push([at(i, k), at(i + 1, k + 1), at(i + 1, k)]);
            tris.push([at(i, k), at(i, k + 1), at(i + 1, k + 1)]);
        }
    }
    // The rectangle between the quarters at each end (no area when they are not moved apart).
    let last = p.len() - 1;
    for [a, b, c] in [[0, 1, 2], [0, 2, 3]].map(|t| t.map(|x| x * quarter)) {
        tris.push([at(0, a), at(0, c), at(0, b)]);
        tris.push([at(last, a), at(last, b), at(last, c)]);
    }
    let mut f = vec![0u8; 80];
    f.extend((tris.len() as u32).to_le_bytes());
    for t in &tris {
        f.extend([0u8; 12]);
        for x in t.iter().flatten() {
            f.extend((*x as f32).to_le_bytes());
        }
        f.extend([0u8; 2]);
    }
    stl::read(&f, 1.0).expect("revolved")
}

/// An arc from angle `a` to `b` (radians) about (r, z), in `n` steps, both ends with it.
fn arc([r, z]: [f64; 2], radius: f64, a: f64, b: f64, n: usize) -> Vec<[f64; 2]> {
    (0..=n)
        .map(|i| a + (b - a) * i as f64 / n as f64)
        .map(|t| [r + radius * t.cos(), z + radius * t.sin()])
        .collect()
}

/// The half circle of a ball of radius 20.
fn ball(n: usize) -> Vec<[f64; 2]> {
    let mut p = arc([0.0, 0.0], 20.0, -FRAC_PI_2, FRAC_PI_2, n / 2);
    let last = p.len() - 1;
    (p[0][0], p[last][0]) = (0.0, 0.0);
    p
}

/// What the inside-corner findings of MOLD-CORNER say. The outside corner behind a rounding
/// (CamCraftLabs#614) is a different measure and is left out here.
fn corners(b: &Brep) -> Vec<String> {
    let c = mold::check("revolved", b, &Settings::default()).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-CORNER" && !f.what.contains("thick outside corner"))
        .map(|f| f.what.clone())
        .collect()
}

/// One finding of `count` sharp inside edges, and nothing else.
fn expect_sharp(b: &Brep, count: usize, what: &str) {
    let c = corners(b);
    assert_eq!(c.len(), 1, "{what}: {c:?}");
    let want = format!(": {count} sharp inside edge");
    assert!(c[0].contains(&want), "{what}: {c:?}");
}

/// The radii of the cylinder faces in hundredths of a millimetre, smallest first.
fn cylinders(b: &Brep) -> Vec<i64> {
    let mut r: Vec<i64> = b
        .faces
        .iter()
        .filter(|f| f.kind == "cylinder")
        .filter_map(|f| f.radius)
        .map(|r| (r * 100.0).round() as i64)
        .collect();
    r.sort_unstable();
    r
}

#[test]
fn a_drafted_round_tray_has_one_sharp_inside_ring() {
    let steep = [[33.5, 0.0], [32.0, 20.0], [30.5, 20.0], [29.6, 2.0]];
    // The same with walls of 0.5 and 1 degree.
    let small = [0.5_f64, 1.0].map(|deg| {
        let t = deg.to_radians().tan();
        [
            [32.0 + 20.0 * t, 0.0],
            [32.0, 20.0],
            [30.0, 20.0],
            [30.0 - 18.0 * t, 2.0],
        ]
    });
    for walls in [steep, small[0], small[1]] {
        let p = [&[[0.0, 0.0]], &walls[..], &[[0.0, 2.0]]].concat();
        for n in SIZES.into_iter().chain([256]) {
            expect_sharp(&revolved(&p, n), 1, &format!("{walls:?}, n = {n}"));
        }
    }
}

#[test]
fn a_fillet_ring_has_no_sharp_corner() {
    // The drafted inside wall runs into the floor by a tangent R3 fillet: its centre is 3 mm over
    // the floor and 3 mm square to the wall.
    let lean = (0.9_f64 / 18.0).atan();
    let r = 30.5 - 15.0 * lean.tan() - 3.0 / lean.cos();
    for n in SIZES {
        for steps in [4, 8, 16] {
            let mut p = vec![[0.0, 0.0], [33.5, 0.0], [32.0, 20.0], [30.5, 20.0]];
            p.extend(arc([r, 5.0], 3.0, -lean, -FRAC_PI_2, steps));
            p.push([0.0, 2.0]);
            let c = corners(&revolved(&p, n));
            assert!(c.is_empty(), "n = {n}, {steps} steps: {c:?}");
        }
    }
}

#[test]
fn a_ball_has_no_cylinder_and_no_corner() {
    for tilt in [0.0, 0.4] {
        for n in SIZES {
            let b = rounded(&ball(n), n, [0.0, 0.0], tilt);
            assert_eq!(cylinders(&b), Vec::<i64>::new(), "n = {n}, tilt {tilt}");
            assert!(corners(&b).is_empty(), "n = {n}, tilt {tilt}");
        }
    }
}

#[test]
fn a_drafted_box_with_round_corners_gives_the_same_corners_at_every_mesh_size() {
    // Inside corners of R5 at the top and R4 at the floor; the floor meets the walls sharply, at
    // its 4 sides and 4 corners.
    let walls = [[8.0, 0.0], [7.0, 20.0], [5.0, 20.0], [4.0, 2.0]];
    let p = [&[[0.0, 0.0]], &walls[..], &[[0.0, 2.0]]].concat();
    for tilt in [0.0, 0.4] {
        for n in SIZES {
            let b = rounded(&p, n, [30.0, 20.0], tilt);
            expect_sharp(&b, 8, &format!("n = {n}, tilt {tilt}"));
        }
    }
}

#[test]
fn the_cylinders_beside_a_fillet_are_found_and_the_fillet_corners_are_not() {
    // A straight box of R12 and R10 corners with an inside fillet at the floor: 4 outside and 4
    // inside corners and the 4 straight fillets are cylinders, the 4 fillet corners are not.
    for (radius, small) in [(3.0, false), (0.5, true)] {
        for tilt in [0.0, 0.4] {
            // The tilted part only in the coarser meshes, to keep the test short.
            for n in SIZES.into_iter().filter(|n| tilt == 0.0 || *n <= 64) {
                // Up to 40 steps: finer ones of R0.5 are under 0.02 mm, where the rounding of the
                // file's numbers decides (docs/decisions/428-moldability-web.md).
                for steps in [5, if n == 64 { 40 } else { n / 4 }] {
                    let mut p = vec![[0.0, 0.0], [12.0, 0.0], [12.0, 20.0], [10.0, 20.0]];
                    let centre = [10.0 - radius, 2.0 + radius];
                    p.extend(arc(centre, radius, 0.0, -FRAC_PI_2, steps));
                    p.push([0.0, 2.0]);
                    let b = rounded(&p, n, [30.0, 20.0], tilt);
                    let what = format!("R{radius}, n = {n}, {steps} steps, tilt {tilt}");
                    let want = [[(radius * 100.0) as i64; 4], [1000; 4], [1200; 4]].concat();
                    assert_eq!(cylinders(&b), want, "{what}");
                    let c = corners(&b);
                    assert_eq!(c.len(), if small { 4 } else { 0 }, "{what}: {c:?}");
                    assert!(
                        c.iter().all(|x| x.contains("inside radius R0.50")),
                        "{what}: {c:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_straight_boss_with_a_fillet_at_its_foot_stays_a_cylinder() {
    for n in SIZES {
        for steps in [4, 8, 16, 32] {
            let mut p = vec![[0.0, 0.0], [30.0, 0.0], [30.0, 2.0]];
            p.extend(arc([7.0, 4.0], 2.0, -FRAC_PI_2, -PI, steps));
            p.extend([[5.0, 20.0], [0.0, 20.0]]);
            let b = revolved(&p, n);
            assert_eq!(cylinders(&b), [500, 3000], "n = {n}, {steps} steps");
            assert!(corners(&b).is_empty(), "n = {n}, {steps} steps");
        }
    }
}
