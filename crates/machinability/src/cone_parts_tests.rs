//! Unit tests of the size of one cone in several faces (CamCraftLabs#1651): meshes of a countersink
//! from R5 to R8 at 38.5 degrees from its axis, off the origin, in any pieces.
//! Provenance: our own geometry.

use super::*;
use crate::brep::Edge;

const Z: V = [0.0, 0.0, 1.0];
/// The axis of the cone.
const AT: [f64; 2] = [30.0, -12.0];

fn steep() -> f64 {
    38.5_f64.to_radians().tan()
}

/// A piece of the cone of radius 5 at the height 0: between two radii and two angles in degrees,
/// with a corner every 5 degrees.
fn piece(id: usize, (r0, r1): (f64, f64), (from, to): (f64, f64)) -> Face {
    let n = ((to - from) / 5.0).round() as usize;
    let mut vertices = Vec::new();
    for i in 0..=n {
        let t = (from + (to - from) * i as f64 / n as f64).to_radians();
        for r in [r0, r1] {
            let h = (r - 5.0) / steep();
            vertices.push([AT[0] + r * t.cos(), AT[1] + r * t.sin(), h]);
        }
    }
    let triangles = (0..n).flat_map(|i| {
        let k = 2 * i;
        [[k, k + 1, k + 3], [k, k + 3, k + 2]]
    });
    Face {
        id,
        kind: "cone".into(),
        area: 0.0,
        normal: Z,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        triangles: triangles.collect(),
        vertices,
    }
}

fn part(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 0.0,
        faces,
        edges: vec![],
    }
}

/// The two radii and the two angles of a piece.
type Piece = ((f64, f64), (f64, f64));

fn of(pieces: &[Piece]) -> Option<(f64, f64)> {
    let faces = pieces.iter().enumerate();
    let b = part(faces.map(|(i, (r, t))| piece(i, *r, *t)).collect());
    let all: Vec<usize> = (0..b.faces.len()).collect();
    size(&b, &all, Z)
}

/// The size is `width` by `length`, to a hundredth of a mm.
fn is(got: Option<(f64, f64)>, width: f64, length: f64) {
    let (w, l) = got.expect("a size");
    assert!((w - width).abs() < 0.01, "{w} wide, not {width}");
    assert!((l - length).abs() < 0.01, "{l} long, not {length}");
}

fn whole() -> (f64, f64) {
    (3.0 / 38.5_f64.to_radians().sin(), 13.0 * PI)
}

#[test]
fn the_seams_do_not_change_the_size() {
    let (w, l) = whole();
    let round = (0.0, 360.0);
    is(of(&[((5.0, 8.0), round)]), w, l);
    is(of(&[((5.0, 6.5), round), ((6.5, 8.0), round)]), w, l);
    is(of(&[((7.5, 8.0), round), ((5.0, 7.5), round)]), w, l);
    // Two rings in halves, the seams of one turned by 90 degrees from those of the other.
    is(
        of(&[
            ((5.0, 6.0), (0.0, 180.0)),
            ((5.0, 6.0), (180.0, 360.0)),
            ((6.0, 8.0), (90.0, 270.0)),
            ((6.0, 8.0), (270.0, 450.0)),
        ]),
        w,
        l,
    );
}

#[test]
fn a_part_of_the_turn_is_a_part_of_the_length() {
    let (w, l) = whole();
    for to in [60.0, 180.0, 270.0] {
        let rings = [((5.0, 6.0), (0.0, to)), ((6.0, 8.0), (0.0, to))];
        is(of(&rings), w, l * to / 360.0);
        let slices = [((5.0, 8.0), (0.0, 30.0)), ((5.0, 8.0), (30.0, to))];
        is(of(&slices), w, l * to / 360.0);
    }
}

#[test]
fn a_height_with_no_face_gives_no_size() {
    let round = (0.0, 360.0);
    assert!(of(&[((5.0, 6.0), round), ((7.0, 8.0), round)]).is_none());
}

#[test]
fn the_same_face_twice_gives_no_size() {
    let round = (0.0, 360.0);
    assert!(of(&[((5.0, 8.0), round), ((5.0, 8.0), round)]).is_none());
}

#[test]
fn two_cones_that_touch_along_a_line_give_no_size() {
    // The rounds of a tapered pocket, R5 and R6 at the floor, meet smoothly along one line.
    let a = piece(0, (5.0, 8.0), (0.0, 90.0));
    let mut b = piece(1, (6.0, 9.0), (90.0, 180.0));
    for v in &mut b.vertices {
        v[1] -= 1.0;
        v[2] -= 1.0 / steep();
    }
    let b = part(vec![a, b]);
    assert!(size(&b, &[0], Z).is_some() && size(&b, &[1], Z).is_some());
    assert!(size(&b, &[0, 1], Z).is_none());
}

/// The faces of `b`, each a chamfer about Z, in groups.
fn grouped(b: &Brep) -> Vec<Vec<usize>> {
    about(b, &[Z]).iter().map(|g| faces(g)).collect()
}

fn about(b: &Brep, dirs: &[V]) -> Vec<Vec<Chamfer>> {
    let chamfer = |f: &Face| Chamfer {
        face: f.id,
        width: 4.0,
        length: 20.0,
        axis: (f.kind == "cone").then_some(dirs[0]),
    };
    groups(b, b.faces.iter().map(chamfer).collect(), dirs)
}

fn faces(group: &[Chamfer]) -> Vec<usize> {
    group.iter().map(|c| c.face).collect()
}

/// The point of the cone at a radius and an angle in degrees, and its normal there.
fn on(r: f64, deg: f64) -> (V, V) {
    let (s, c) = deg.to_radians().sin_cos();
    let (lean, rise) = (38.5_f64.to_radians().cos(), 38.5_f64.to_radians().sin());
    let at = [AT[0] + r * c, AT[1] + r * s, (r - 5.0) / steep()];
    (at, [-lean * c, -lean * s, rise])
}

/// The straight seam at an angle, from R5 to R8.
fn seam(faces: [usize; 2], deg: f64, exact: bool) -> Edge {
    let n = on(6.5, deg).1;
    Edge {
        faces: faces.to_vec(),
        line: true,
        a: on(5.0, deg).0,
        b: on(8.0, deg).0,
        mid: on(6.5, deg).0,
        normals: exact.then_some([n, n]),
    }
}

/// The two halves of the cone with these edges.
fn two(edges: Vec<Edge>) -> Brep {
    let half = |i: usize| piece(i, (5.0, 8.0), (180.0 * i as f64, 180.0 * (i + 1) as f64));
    let mut b = part(vec![half(0), half(1)]);
    b.edges = edges;
    b
}

#[test]
fn the_halves_of_one_cone_are_one_group() {
    for exact in [true, false] {
        let b = two(vec![seam([0, 1], 180.0, exact), seam([1, 0], 0.0, exact)]);
        assert_eq!(grouped(&b), [vec![0, 1]]);
    }
}

#[test]
fn faces_with_no_seam_are_no_group() {
    // No edge between them, as the countersinks at the two ends of a hole.
    assert_eq!(grouped(&two(vec![])), [vec![0], vec![1]]);
    // An edge over which the surface does not run smooth.
    let mut step = seam([0, 1], 180.0, true);
    step.normals = Some([Z, [1.0, 0.0, 0.0]]);
    assert_eq!(grouped(&two(vec![step])), [vec![0], vec![1]]);
    // A plane chamfer beside a cone.
    let mut b = two(vec![seam([0, 1], 180.0, false)]);
    b.faces[1].kind = "plane".into();
    assert_eq!(grouped(&b), [vec![0], vec![1]]);
}

#[test]
fn an_edge_or_a_normal_off_the_cone_makes_no_group() {
    let mut off = seam([0, 1], 180.0, true);
    off.mid[2] += 0.05;
    assert_eq!(grouped(&two(vec![off])), [vec![0], vec![1]]);
    let mut turned = seam([0, 1], 180.0, true);
    turned.normals = Some([on(6.5, 181.0).1; 2]);
    assert_eq!(grouped(&two(vec![turned])), [vec![0], vec![1]]);
}

#[test]
fn a_cone_in_thin_slices_is_one_group_about_its_own_axis() {
    // One flat facet leans the same from any direction: a slice alone also fits the X axis.
    let slices = (0..72).map(|i| piece(i, (5.0, 8.0), (5.0 * i as f64, 5.0 * (i + 1) as f64)));
    let mut b = part(slices.collect());
    let edge = |i: usize| seam([i, (i + 1) % 72], 5.0 * (i + 1) as f64, false);
    b.edges = (0..72).map(edge).collect();
    let all = about(&b, &[[1.0, 0.0, 0.0], Z]);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].len(), 72);
    assert!(all[0].iter().all(|c| c.axis == Some(Z)));
    let (w, l) = whole();
    is(size(&b, &faces(&all[0]), Z), w, l);
}
