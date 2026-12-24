//! How a part lies in the file (CamCraftLabs#1212): the angle that the sides, the flats, the seams or
//! the smallest box of a part give.

use super::*;
use crate::brep::Edge;
use crate::settings::{six_axes, top_only};

/// An upright prism 10 high over the outline, its sides leaning in by nothing.
fn prism(outline: &[P]) -> Brep {
    let mut faces = Vec::new();
    for (k, a) in outline.iter().enumerate() {
        let b = outline[(k + 1) % outline.len()];
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let long = x.hypot(y);
        faces.push(Face {
            id: k,
            kind: "plane".into(),
            area: 10.0 * long,
            normal: [y / long, -x / long, 0.0],
            origin: Some([a[0], a[1], 0.0]),
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices: vec![
                [a[0], a[1], 0.0],
                [b[0], b[1], 0.0],
                [b[0], b[1], 10.0],
                [a[0], a[1], 10.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        });
    }
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// The same with sides that are one freeform face each: nothing but the outline is left.
fn freeform(outline: &[P]) -> Brep {
    let mut b = prism(outline);
    b.faces.iter_mut().for_each(|f| f.kind = "other".into());
    b
}

fn turned(outline: &[P], degrees: f64) -> Vec<P> {
    let (s, c) = degrees.to_radians().sin_cos();
    let to = |p: &P| [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
    outline.iter().map(to).collect()
}

/// The angle of a frame, in degrees.
fn angle(f: Frame) -> f64 {
    f.0.map_or(0.0, |t| t.sin.atan2(t.cos).to_degrees())
}

fn of(b: &Brep) -> f64 {
    angle(Frame::of(b, &top_only()))
}

fn round(n: usize) -> Vec<P> {
    let at = |k: usize| (std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
    (0..n).map(at).map(|(s, c)| [20.0 * c, 20.0 * s]).collect()
}

const PLATE: [P; 4] = [[0.0, 0.0], [60.0, 0.0], [60.0, 20.0], [0.0, 20.0]];

#[test]
fn a_part_lies_along_its_sides() {
    assert_eq!(Frame::of(&prism(&PLATE), &top_only()), Frame::default());
    // Up to and with 45 degrees the part goes back the way it came; past that the nearer way.
    for (by, want) in [(30.0, 30.0), (45.0, 45.0), (-10.0, -10.0), (60.0, -30.0)] {
        let got = of(&prism(&turned(&PLATE, by)));
        assert!((got - want).abs() < 1e-9, "{by}: {got}");
    }
    assert_eq!(of(&prism(&turned(&PLATE, 90.0))), 0.0);
}

#[test]
fn a_part_that_is_straight_but_for_rounding_is_not_turned() {
    let b = prism(&turned(&PLATE, 1e-4));
    let f = Frame::of(&b, &top_only());
    assert_eq!(f, Frame::default());
    assert!(f.lay(&b).is_none());
}

#[test]
fn the_long_sides_count_before_a_chamfer() {
    let plate = [
        [0.0, 0.0],
        [50.0, 0.0],
        [60.0, 6.0],
        [60.0, 30.0],
        [0.0, 30.0],
    ];
    assert_eq!(of(&prism(&plate)), 0.0);
    assert!((of(&prism(&turned(&plate, 25.0))) - 25.0).abs() < 1e-9);
}

#[test]
fn a_part_with_no_flat_lies_along_its_smallest_box() {
    let long: Vec<P> = round(48).iter().map(|p| [p[0] * 3.0, p[1]]).collect();
    assert_eq!(of(&freeform(&long)), 0.0);
    let got = of(&freeform(&turned(&long, 30.0)));
    assert!((got - 30.0).abs() < 4.0, "{got}");
    // Every box round a circle is the same.
    for by in [0.0, 17.0, 30.0] {
        assert_eq!(of(&freeform(&turned(&round(48), by))), 0.0);
    }
}

#[test]
fn a_round_part_of_two_halves_lies_along_the_line_between_them() {
    let seam = |by: f64| {
        let mut b = freeform(&turned(&round(48), by));
        let ends = turned(&[[-20.0, 0.0], [20.0, 0.0]], by);
        let [a, c] = [ends[0], ends[1]].map(|p| [p[0], p[1], 10.0]);
        b.edges.push(Edge {
            faces: vec![0, 1],
            line: true,
            a,
            b: c,
            mid: [0.0, 0.0, 10.0],
            normals: None,
        });
        of(&b)
    };
    assert_eq!(seam(0.0), 0.0);
    assert!((seam(17.0) - 17.0).abs() < 1e-9, "{}", seam(17.0));
}

#[test]
fn a_part_laid_straight_goes_back_to_the_file() {
    let b = prism(&turned(&PLATE, 30.0));
    let f = Frame::of(&b, &six_axes());
    let laid = f.lay(&b).expect("turned");
    assert_eq!(laid.faces[0].normal, [0.0, -1.0, 0.0]);
    let (lo, hi) = laid.bbox();
    assert_eq!((lo, hi), ([0.0; 3], [60.0, 20.0, 10.0]));
    for (x, y) in b.faces.iter().zip(&laid.faces) {
        for (v, w) in x.vertices.iter().zip(&y.vertices) {
            let back = f.in_file(*w);
            assert!((0..3).all(|k| (v[k] - back[k]).abs() < 1e-8), "{back:?}");
        }
    }
}

/// The part turns about the axis that the tool looks along; about Z with tools from several sides.
#[test]
fn the_vertical_is_the_axis_of_the_only_tool() {
    assert_eq!(vertical(&[[-1.0, 0.0, 0.0]]), 0);
    assert_eq!(vertical(&[[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]]), 1);
    assert_eq!(vertical(&six_axes()), 2);
    assert_eq!(vertical(&[]), 2);
}
