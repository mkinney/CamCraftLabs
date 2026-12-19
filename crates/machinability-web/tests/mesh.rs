//! The face mesher keeps each 3D boundary loop with its own (u, v) points.

use machinability::geom::{V, cross, len, sub};
use machinability_web::mesh::{Chart, CylinderChart, Layout, PlaneChart, mesh_face};

fn square(lo: f64, hi: f64, ccw: bool) -> Vec<V> {
    let mut s = vec![[lo, lo, 0.0], [hi, lo, 0.0], [hi, hi, 0.0], [lo, hi, 0.0]];
    if !ccw {
        s.reverse();
    }
    s
}

/// A degenerate loop (under 3 points) before a hole must not shift the hole onto the wrong
/// points: the face is a 10 x 10 square with a 2 x 2 hole, area 96, all points in the square.
#[test]
fn a_degenerate_loop_does_not_shift_the_later_loops() {
    let chart = PlaneChart {
        o: [0.0; 3],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
    };
    let outer = square(0.0, 10.0, true);
    let hole = square(4.0, 6.0, false);
    let degenerate = vec![[50.0, 50.0, 0.0], [60.0, 50.0, 0.0]];
    for loops in [
        vec![outer.clone(), hole.clone()],
        vec![outer.clone(), degenerate.clone(), hole.clone()],
    ] {
        let m = mesh_face(&chart, &loops, 1.0, 0.1).expect("mesh");
        for v in &m.vertices {
            assert!(
                (0.0..=10.0).contains(&v[0]) && (0.0..=10.0).contains(&v[1]),
                "a vertex outside the face: {v:?}"
            );
        }
        let area: f64 = m
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| m.vertices[i]);
                len(cross(sub(b, a), sub(c, a))) / 2.0
            })
            .sum();
        assert!((area - 96.0).abs() < 1e-9, "area {area}");
    }
}

/// A boundary point a rounding error away from 0 (as SolidCraft's STEP export of the
/// three_setups part has on a cylinder, CamCraftLabs#220) is meshed, not refused by spade with
/// `TooSmall`.
#[test]
fn a_coordinate_of_rounding_noise_is_read_as_zero() {
    let chart = CylinderChart {
        o: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        x: [1.0, 0.0, 0.0],
        y: [0.0, 1.0, 0.0],
        r: 5.0,
        sense: 1.0,
    };
    // A quarter of a cylinder wall from z = 1e-41 to z = 10.
    let n = 8;
    let arc = |z: f64, rev: bool| {
        let mut pts: Vec<V> = (0..=n)
            .map(|i| {
                let t = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
                [5.0 * t.cos(), 5.0 * t.sin(), z]
            })
            .collect();
        if rev {
            pts.reverse();
        }
        pts
    };
    let mut lp = arc(1e-41, false);
    lp.extend(arc(10.0, true));
    let m = mesh_face(&chart, &[lp], 1.0, 0.1).expect("mesh");
    assert!(!m.triangles.is_empty());
    assert_eq!(machinability_web::mesh::snap(1e-41), 0.0);
    assert_eq!(machinability_web::mesh::snap(-3e-30), 0.0);
    assert_eq!(machinability_web::mesh::snap(1e-6), 1e-6);
}

/// The closing piece of sheet_bracket's hem as SolidCraft exports it (CamCraftLabs#314): an
/// R0.25 concave cylinder whose axis is off by 1e-14, so the points of its bottom edge are not
/// on one line in (u, v). No triangle may join only bottom-edge points: such a triangle lies flat
/// in the bottom plane, faces down, and made the plugin ask for a bottom setup.
#[test]
fn no_triangle_lies_flat_across_a_cylinder_end() {
    let axis = [-1.1622606069152842e-14, -8.177005558141167e-15, 1.0];
    let x = [1.0, 0.0, 1.1622606069152842e-14];
    let chart = CylinderChart {
        o: [18.25, 28.25, -1.0],
        axis,
        x,
        y: cross(axis, x),
        r: 0.24999999999999942,
        sense: -1.0,
    };
    let top: [[f64; 2]; 10] = [
        [17.99999999999964, 28.25],
        [18.009801441626088, 28.31931560109551],
        [18.038437220441644, 28.383196059647524],
        [18.083661961130414, 28.436632410971526],
        [18.141929522444965, 28.47543462884169],
        [18.20867105557781, 28.496560171870584],
        [18.278653254600503, 28.498352553843628],
        [18.346388708004184, 28.480671231342573],
        [18.406566175048276, 28.444902623970385],
        [18.454467048289494, 28.393851403065042],
    ];
    let bottom_z = [
        3.5527136788005005e-15,
        3.413426815848411e-15,
        3.006487923444517e-15,
        2.3638057039840422e-15,
        1.5357738555338439e-15,
        5.873196247128974e-16,
        -4.071872382492765e-16,
        -1.3697659256377798e-15,
        -2.2249391669306787e-15,
        0.0,
    ];
    let mut lp: Vec<V> = top.iter().map(|p| [p[0], p[1], 30.0]).collect();
    for (i, z) in bottom_z.iter().enumerate() {
        let p = top[9 - i];
        lp.push([p[0], p[1], *z]);
    }
    let m = mesh_face(&chart, &[lp], 1.0, 0.01).expect("mesh");
    assert!(!m.triangles.is_empty());
    let mut area = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.vertices[i]);
        let n = cross(sub(b, a), sub(c, a));
        assert!(
            n[2].abs() < 1e-6 * len(n),
            "a flat triangle {t:?}: {a:?} {b:?} {c:?}"
        );
        area += len(n) / 2.0;
    }
    // The strip of chords: 30 mm high, the chord lengths of the boundary's 9 steps.
    let chords: f64 = top
        .windows(2)
        .map(|w| len(sub([w[1][0], w[1][1], 0.0], [w[0][0], w[0][1], 0.0])))
        .sum();
    assert!(
        (area - 30.0 * chords).abs() < 1e-6,
        "area {area}, strip {}",
        30.0 * chords
    );
}

/// A cone with its tip at the origin and a half angle of 45 degrees: u the angle, v the height.
struct Tip;

impl Chart for Tip {
    fn uv(&self, p: V, hint: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let u = match hint {
            Some(h) if p[2] == 0.0 => h.0,
            _ => p[1].atan2(p[0]),
        };
        Some((u, p[2]))
    }
    fn point(&self, u: f64, v: f64) -> V {
        [v * u.cos(), v * u.sin(), v]
    }
    fn normal(&self, u: f64, _: f64) -> V {
        let h = std::f64::consts::FRAC_1_SQRT_2;
        [u.cos() * h, u.sin() * h, -h]
    }
    fn periods(&self) -> (Option<f64>, Option<f64>) {
        (Some(std::f64::consts::TAU), None)
    }
    fn layout(&self, _: (f64, f64), _: (f64, f64), _: f64) -> Layout {
        Layout {
            su: 1.0,
            sv: 1.0,
            ustep: None,
            vstep: None,
        }
    }
}

/// SolidCraft writes a drill point as one loop: the end circle, the seam to the tip and the seam
/// back (CamCraftLabs#668). It is read from each point that the loop can start at, both ways round.
#[test]
fn a_cone_down_to_its_tip_is_read_from_any_start() {
    const N: usize = 24;
    let r = 2.0;
    let mut lp: Vec<V> = (0..=N)
        .map(|i| Tip.point(std::f64::consts::TAU * (i % N) as f64 / N as f64, r))
        .collect();
    lp.push([0.0; 3]);
    // The area of the N flat triangles from the tip to the chords of the circle.
    let want: f64 = (0..N).map(|i| len(cross(lp[i], lp[i + 1])) / 2.0).sum();
    for turned in [false, true] {
        if turned {
            lp.reverse();
        }
        for start in 0..lp.len() {
            let mut l = lp.clone();
            l.rotate_left(start);
            let m = mesh_face(&Tip, &[l], 1.0, 0.01).expect("the cone is read");
            let area: f64 = m
                .triangles
                .iter()
                .map(|t| {
                    let [a, b, c] = t.map(|i| m.vertices[i]);
                    len(cross(sub(b, a), sub(c, a))) / 2.0
                })
                .sum();
            assert!(
                (area - want).abs() < 1e-9,
                "start {start}, turned {turned}: {area} for {want}"
            );
        }
    }
}

/// A circle round the cone with no seam and no tip stays refused.
#[test]
fn a_band_without_a_seam_is_refused() {
    let ring = |v: f64| -> Vec<V> {
        (0..24)
            .map(|i| Tip.point(std::f64::consts::TAU * i as f64 / 24.0, v))
            .collect()
    };
    let e = mesh_face(&Tip, &[ring(2.0), ring(1.0)], 1.0, 0.01).err();
    assert!(e.is_some_and(|e| e.contains("without a seam")));
}
