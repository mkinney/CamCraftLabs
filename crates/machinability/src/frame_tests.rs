use super::*;

/// A flat face with its plane 10 mm out along `normal`.
fn face(id: usize, normal: V, area: f64) -> Face {
    let o = normal.map(|x| 10.0 * x);
    Face {
        id,
        kind: "plane".into(),
        area,
        normal,
        origin: Some(o),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![o],
        triangles: Vec::new(),
    }
}

fn plan(deg: f64) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    [c, s, 0.0]
}

/// Four sides of area 100 turned `deg` degrees, and `more`.
fn part(deg: f64, more: &[(V, f64)]) -> Brep {
    let sides = (0..4).map(|k| (plan(deg + 90.0 * f64::from(k)), 100.0));
    let all = sides.chain(more.iter().copied()).enumerate();
    Brep {
        volume: 1.0,
        faces: all.map(|(id, (n, area))| face(id, n, area)).collect(),
        edges: Vec::new(),
    }
}

fn turned_by(b: &Brep) -> f64 {
    let f = b.frame().expect("a frame");
    f[1].atan2(f[0]).to_degrees()
}

#[test]
fn a_large_sloped_face_does_not_turn_the_frame() {
    let p = plan(20.0);
    let b = part(0.0, &[([0.6 * p[0], 0.6 * p[1], 0.8], 5000.0)]);
    assert!(turned_by(&b).abs() < 1e-9, "{}", turned_by(&b));
    assert_eq!(b.stock_faces()[..4], [true; 4]);
}

#[test]
fn rounding_does_not_turn_a_straight_part_by_a_quarter() {
    for deg in [-1e-12, 0.0, 1e-12] {
        let b = part(deg, &[]);
        assert!(turned_by(&b).abs() < 1e-9, "{deg}: {}", turned_by(&b));
    }
}

#[test]
fn the_frame_follows_the_sides_at_every_turn() {
    for half in -89..90 {
        let deg = f64::from(half) / 2.0;
        let b = part(deg, &[(plan(deg + 20.5), 150.0)]);
        let got = turned_by(&b);
        assert!((got - deg).abs() < 1e-9, "{deg}: {got}");
    }
}

/// A part with only these flat walls: the direction in plan and the area of each.
fn walled(sides: &[(f64, f64)]) -> Brep {
    let faces = sides.iter().enumerate();
    Brep {
        volume: 1.0,
        faces: faces.map(|(id, (d, a))| face(id, plan(*d), *a)).collect(),
        edges: Vec::new(),
    }
}

/// Each case lies straight at 0 degrees: a taper with two flat ends, one flat end or none, an
/// isosceles triangle, a right triangle with a long third side, a plate with two short parallel
/// sides and a large 90 degree point, and a taper with its two long sides square to each other.
#[test]
fn a_slanted_side_does_not_turn_the_frame() {
    let cases: [&[(f64, f64)]; 7] = [
        &[(0.0, 30.0), (180.0, 40.0), (87.0, 100.0), (-87.0, 100.0)],
        &[(180.0, 40.0), (87.0, 100.0), (-87.0, 100.0)],
        &[(87.0, 100.0), (-87.0, 100.0)],
        &[(180.0, 60.0), (76.0, 124.0), (-76.0, 124.0)],
        &[(180.0, 30.0), (-90.0, 40.0), (37.0, 100.0)],
        &[
            (-90.0, 100.0),
            (0.0, 5.0),
            (180.0, 5.0),
            (45.0, 71.0),
            (135.0, 71.0),
        ],
        &[(180.0, 100.0), (0.0, 10.0), (45.0, 64.0), (-45.0, 64.0)],
    ];
    for case in cases {
        for half in -89..90 {
            let deg = f64::from(half) / 2.0;
            let turned: Vec<_> = case.iter().map(|(d, a)| (d + deg, *a)).collect();
            let got = turned_by(&walled(&turned));
            assert!((got - deg).abs() < 1e-9, "{case:?} at {deg}: {got}");
        }
    }
}

#[test]
fn a_part_with_no_flat_side_has_no_frame() {
    let b = Brep {
        volume: 1.0,
        faces: vec![face(0, [0.0, 0.0, 1.0], 100.0)],
        edges: Vec::new(),
    };
    assert_eq!(b.frame(), None);
}
