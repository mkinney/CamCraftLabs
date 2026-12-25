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

/// A plate 10 high with this convex outline, turned `deg` degrees, with only its walls. The sides
/// `round` are not flat: they are there, but they give no direction.
fn walled(outline: &[[f64; 2]], round: &[usize], deg: f64) -> Brep {
    let (s, c) = deg.to_radians().sin_cos();
    let at = |[x, y]: [f64; 2], z: f64| [c * x - s * y, s * x + c * y, z];
    let wall = |k: usize| {
        let (p, q) = (outline[k], outline[(k + 1) % outline.len()]);
        let long = (q[0] - p[0]).hypot(q[1] - p[1]);
        let n = at([(q[1] - p[1]) / long, (p[0] - q[0]) / long], 0.0);
        let mut f = face(k, n, 10.0 * long);
        f.vertices = vec![at(p, 0.0), at(q, 0.0), at(q, 10.0), at(p, 10.0)];
        f.origin = Some(f.vertices[0]);
        f.triangles = vec![[0, 1, 2], [0, 2, 3]];
        if round.contains(&k) {
            f.kind = "cylinder".into();
        }
        f
    };
    Brep {
        volume: 1.0,
        faces: (0..outline.len()).map(wall).collect(),
        edges: Vec::new(),
    }
}

/// Each outline lies straight at 0 degrees, whatever the area of its slanted sides.
#[test]
fn a_slanted_side_does_not_turn_the_frame() {
    let taper: &[[f64; 2]] = &[[-50.0, -20.0], [50.0, -15.0], [50.0, 15.0], [-50.0, 20.0]];
    let isosceles = &[[-40.0, -30.0], [80.0, 0.0], [-40.0, 30.0]];
    let right = &[[0.0, 0.0], [40.0, 0.0], [0.0, 30.0]];
    let pointed = &[
        [-50.0, 0.0],
        [50.0, 0.0],
        [50.0, 5.0],
        [0.0, 55.0],
        [-50.0, 5.0],
    ];
    let steep = &[[-20.0, -50.0], [25.0, -5.0], [25.0, 5.0], [-20.0, 50.0]];
    // The sides of its two points face apart, but they lie past each other.
    let two_points = &[
        [-30.0, -30.0],
        [30.0, -30.0],
        [60.0, 0.0],
        [30.0, 30.0],
        [-30.0, 30.0],
        [-60.0, 0.0],
    ];
    // A gusset with a chamfer at its square corner, too narrow for a vise.
    let gusset = &[[2.0, 0.0], [60.0, 0.0], [0.0, 60.0], [0.0, 2.0]];
    let cases: [(&[[f64; 2]], &[usize]); 9] = [
        (taper, &[]),
        (taper, &[1]),
        (taper, &[1, 3]),
        (isosceles, &[]),
        (right, &[]),
        (pointed, &[]),
        (steep, &[]),
        (two_points, &[]),
        (gusset, &[]),
    ];
    for (outline, round) in cases {
        for half in -89..90 {
            let deg = f64::from(half) / 2.0;
            let got = turned_by(&walled(outline, round, deg));
            assert!((got - deg).abs() < 1e-9, "{outline:?} at {deg}: {got}");
        }
    }
}

/// The same gusset with a wider cut lies along the two sides that a vise can then close on: the
/// long side and the cut. The least that counts is 3 mm.
#[test]
fn a_cut_wide_enough_to_grip_gives_the_direction() {
    for (cut, deg) in [(2.0, 0.0), (2.2, -45.0), (20.0, -45.0)] {
        let outline = [[cut, 0.0], [60.0, 0.0], [0.0, 60.0], [0.0, cut]];
        let got = turned_by(&walled(&outline, &[], 5.0));
        let want = if deg == 0.0 { 5.0 } else { deg + 5.0 };
        assert!((got - want).abs() < 1e-9, "cut {cut}: {got}");
    }
}

/// A plate 80 x 60 with its corners cut by 25 mm. Each of the three faces of a long side is shorter
/// than what two cuts have opposite each other (21 mm), all three together are longer (30 mm).
#[test]
fn a_side_in_several_faces_counts_as_one() {
    let half = [[-15.0, -30.0], [-5.0, -30.0], [5.0, -30.0], [15.0, -30.0]];
    let mut outline = half.to_vec();
    outline.extend([[40.0, -5.0], [40.0, 5.0]]);
    outline.extend(half.map(|p| p.map(|x| -x)));
    outline.extend([[-40.0, 5.0], [-40.0, -5.0]]);
    let got = turned_by(&walled(&outline, &[], 7.0));
    assert!((got - 7.0).abs() < 1e-9, "{got}");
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
