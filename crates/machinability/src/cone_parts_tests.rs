//! Unit tests of the size of one cone in several faces (CamCraftLabs#1651): meshes of a countersink
//! from R5 to R8 at 38.5 degrees from its axis, off the origin, in any pieces.
//! Provenance: our own geometry.

use super::*;
use crate::brep::Edge;
use crate::edgegeo::chamfers;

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

#[test]
fn groups_join_over_seams_alone() {
    let faces = (0..4).map(|i| piece(i, (5.0, 8.0), (0.0, 90.0)));
    let mut b = part(faces.collect());
    let edge = |faces: [usize; 2], normals: [V; 2]| Edge {
        faces: faces.to_vec(),
        line: false,
        a: [0.0; 3],
        b: [1.0; 3],
        mid: [0.5; 3],
        normals: Some(normals),
    };
    let x = [1.0, 0.0, 0.0];
    b.edges = vec![
        edge([3, 2], [Z, Z]),
        edge([2, 0], [x, x]),
        edge([0, 1], [x, Z]),
    ];
    assert_eq!(groups(&b), [vec![0, 2, 3], vec![1]]);
}

#[test]
fn a_cone_in_thin_slices_keeps_its_own_axis() {
    // One flat facet leans the same from any direction: a slice alone also fits the X axis.
    let x = [1.0, 0.0, 0.0];
    let slices = (0..72).map(|i| piece(i, (5.0, 8.0), (5.0 * i as f64, 5.0 * (i + 1) as f64)));
    let mut b = part(slices.collect());
    for f in &mut b.faces {
        f.area = 3.0;
    }
    b.edges = (0..72)
        .map(|i| Edge {
            faces: vec![i, (i + 1) % 72],
            line: true,
            a: [0.0; 3],
            b: [1.0; 3],
            mid: [0.5; 3],
            normals: None,
        })
        .collect();
    let found = chamfers(&b, &[x, Z]);
    assert_eq!(found.len(), 72);
    assert!(found.iter().all(|c| c.axis == Some(Z)));
    let (w, l) = whole();
    let all: Vec<usize> = (0..72).collect();
    is(size(&b, &all, Z), w, l);
}
