//! The trapped air does not depend on how a face is divided into triangles, nor on whether the
//! lines of the check's grid run through edges and vertices of the mesh (CamCraftLabs#961).
//! Provenance: our own parts. The first case is the one of the review of the pull request #1109.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, Pour, air};

const SIZE: P = [100.0, 50.0, 30.0];
/// The grid of the check on this box: its step, and the place of its first line along X and Y.
const STEP: f64 = 0.5;
const FIRST: [f64; 2] = [-STEP * 0.990_731, -STEP * 0.989_457];

fn line(axis: usize, i: usize) -> f64 {
    FIRST[axis] + i as f64 * STEP
}

fn check(b: &Brep) -> Air {
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some(UP),
        ..AirSettings::default()
    };
    air(&mold::rules::rules().expect("rules"), b, &s).expect("a closed part")
}

fn volume(p: &Pour) -> f64 {
    p.pockets.iter().map(|p| p.volume_cm3).sum()
}

/// Boxes without width on every `every`th grid line: they remove nothing, and divide the faces.
fn planes(axis: usize, every: usize, shift: f64) -> Vec<(P, P)> {
    (0..203)
        .step_by(every)
        .map(|i| line(axis, i) + shift)
        .filter(|x| *x > 0.0 && *x < SIZE[axis])
        .map(|x| {
            let (mut a, mut b) = ([0.0; 3], SIZE);
            (a[axis], b[axis]) = (x, x);
            (a, b)
        })
        .collect()
}

#[test]
fn a_pocket_stays_when_its_faces_are_divided_on_the_grid_lines() {
    // The pocket opens downward: 30 x 30 x 20 mm.
    let pocket = ([10.0, 10.0, 0.0], [40.0, 40.0, 20.0]);
    // Every line, and every third one: there the diagonals of the squares run through grid points.
    let cases = [(1, 0), (0, 1), (3, 3), (2, 6)];
    for (x, y) in cases {
        let mut cuts = vec![pocket];
        for (axis, every) in [(0, x), (1, y)] {
            if every > 0 {
                cuts.extend(planes(axis, every, 0.0));
            }
        }
        let a = check(&cut_box(SIZE, &cuts));
        assert_eq!(a.silicone.pockets.len(), 1, "{x} {y}: {:?}", a.silicone);
        let got = volume(&a.silicone);
        assert!((got - 18.0).abs() < 0.18, "{x} {y}: {got} cm3");
        assert!(a.silicone.small.is_empty() && a.silicone.closed_cm3 == 0.0);
        assert!(a.fill.pockets.is_empty(), "{x} {y}: {:?}", a.fill);
    }
}

#[test]
fn faces_whose_shared_vertices_differ_a_little_are_still_closed() {
    let mut cuts = vec![([10.0, 10.0, 0.0], [40.0, 40.0, 20.0])];
    cuts.extend(planes(0, 3, 0.0));
    cuts.extend(planes(1, 3, 0.0));
    // Round-off, and the largest difference in the repository's stored parts.
    for gap in [1e-14, 3e-5] {
        let mut b = cut_box(SIZE, &cuts);
        for (i, f) in b.faces.iter_mut().enumerate() {
            for v in &mut f.vertices {
                v[0] += gap * ((i * 7 % 11) as f64 / 10.0 - 0.5);
                v[1] += gap * ((i * 5 % 13) as f64 / 12.0 - 0.5);
            }
        }
        let a = check(&b);
        assert_eq!(a.silicone.pockets.len(), 1, "{gap}: {:?}", a.silicone);
        let got = volume(&a.silicone);
        assert!((got - 18.0).abs() < 0.18, "{gap}: {got} cm3");
    }
}

#[test]
fn walls_on_the_grid_lines_give_the_air_of_walls_just_beside_them() {
    let mut seed = 1109u64;
    let mut roll = |n: usize| {
        // The numbers of Knuth's MMIX generator.
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let parts = std::env::var("AIR_PARTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(12);
    let mut with_air = 0;
    for part in 0..parts {
        // Cuts whose walls stand on grid lines, in steps of 5 lines.
        let cuts: Vec<[usize; 6]> = (0..8 + roll(8))
            .map(|_| {
                let (x, y, z) = (roll(36), roll(17), roll(11));
                [x, x + 2 + roll(14), y, y + 2 + roll(8), z, z + 2 + roll(4)]
            })
            .collect();
        // A line on a wall counts as just past it, as if the wall stood a little before the line.
        let made = |shift: f64| {
            let place = |axis: usize, k: usize| match 2 + 5 * k {
                2 => 0.0,
                i => (line(axis, i) + shift).min(SIZE[axis]),
            };
            let boxes: Vec<(P, P)> = cuts
                .iter()
                .map(|c| {
                    let z = |k: usize| (2.5 * k as f64).min(SIZE[2]);
                    (
                        [place(0, c[0]), place(1, c[2]), z(c[4])],
                        [place(0, c[1]), place(1, c[3]), z(c[5])],
                    )
                })
                .collect();
            check(&cut_box(SIZE, &boxes))
        };
        let (on, beside) = (made(0.0), made(-0.01));
        for (a, b) in [(&on.silicone, &beside.silicone), (&on.fill, &beside.fill)] {
            assert_eq!(a.pockets.len(), b.pockets.len(), "{part}: {cuts:?}");
            assert!((volume(a) - volume(b)).abs() < 1e-6, "{part}: {cuts:?}");
            assert!((a.closed_cm3 - b.closed_cm3).abs() < 1e-6, "{part}");
            assert_eq!(a.small.len(), b.small.len(), "{part}: {cuts:?}");
            with_air += usize::from(!a.pockets.is_empty());
        }
    }
    assert!(with_air * 4 > parts, "{with_air}");
}

/// The audit box of CamCraftLabs#1218: dividing its faces must not change the pockets or their
/// volumes. The count in the note about small high points can still change with the mesh; the
/// decision of CamCraftLabs#1218 says so, and this test does not assert it.
#[test]
fn the_audit_box_keeps_its_pockets_when_its_faces_are_divided() {
    let size: P = [60.0, 40.0, 30.0];
    let cuts: Vec<(P, P)> = vec![
        ([28.964, 6.539, 3.054], [41.120, 22.657, 13.850]),
        ([39.355, 30.650, 9.500], [63.402, 46.312, 20.099]),
        ([10.261, 20.092, 6.536], [34.649, 25.100, 12.632]),
        ([8.437, 16.191, 7.820], [16.608, 36.154, 15.962]),
        ([26.725, 28.739, 19.845], [45.048, 46.330, 28.203]),
    ];
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some([0.006, 0.008, 1.0]),
        ..AirSettings::default()
    };
    let plain = air(
        &mold::rules::rules().expect("rules"),
        &cut_box(size, &cuts),
        &s,
    )
    .expect("a closed part");
    // Zero-width cut planes at the places of the audit: they divide the faces and remove nothing.
    let mut divided = cuts.clone();
    for x in [5.210, 36.778, 48.576, 39.630] {
        divided.push(([x, 0.0, 0.0], [x, 40.0, 30.0]));
    }
    for y in [30.287, 22.921, 25.783, 28.802] {
        divided.push(([0.0, y, 0.0], [60.0, y, 30.0]));
    }
    let again = air(
        &mold::rules::rules().expect("rules"),
        &cut_box(size, &divided),
        &s,
    )
    .expect("a closed part");
    for (name, one, other) in [
        ("silicone", &plain.silicone, &again.silicone),
        ("fill", &plain.fill, &again.fill),
    ] {
        assert_eq!(
            one.pockets.len(),
            other.pockets.len(),
            "{name}: {:?} and {:?}",
            one.pockets,
            other.pockets
        );
        let sum = |p: &Pour| p.pockets.iter().map(|k| k.volume_cm3).sum::<f64>();
        assert!(
            (sum(one) - sum(other)).abs() < 1e-9,
            "{name}: {} and {} cm3",
            sum(one),
            sum(other)
        );
        assert!(
            (one.closed_cm3 - other.closed_cm3).abs() < 1e-9,
            "{name}: {} and {} cm3 closed",
            one.closed_cm3,
            other.closed_cm3
        );
    }
}
