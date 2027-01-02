//! Unit tests of the wall height measurement (CamCraftLabs#308): a drafted wall is measured
//! along its height, not its length.
use super::*;
use crate::access::{Access, Samples};
use crate::brep::{Brep, Edge, Face};
use crate::geom::Sample;
use crate::settings::{six_axes, top_only};

/// A rib side face: 98 mm long along Y, 20 mm high (z 4 to 24), drafted `deg` degrees, 3.0 mm
/// thick at mid-height (z 14) and narrower at the top, as the isogrid sample of CamCraftLabs#308.
fn rib_side(deg: f64) -> Face {
    let r = deg.to_radians();
    let half = 10.0 * r.tan(); // half the thickness change from mid-height to an end
    let (xb, xt) = (1.5 + half, 1.5 - half);
    Face {
        tolerance: 0.0,
        id: 0,
        kind: "plane".to_string(),
        area: 98.0 * 20.0,
        normal: [r.cos(), 0.0, r.sin()],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![
            [xb, -49.0, 4.0],
            [xb, 49.0, 4.0],
            [xt, 49.0, 24.0],
            [xt, -49.0, 24.0],
        ],
        triangles: Vec::new(),
    }
}

/// A brep with one face and an access that sees every sample from every direction.
fn one_face_brep(face: Face) -> (Brep, Access) {
    let samples: Vec<Sample> = (0..3)
        .map(|_| Sample {
            p: face.vertices[0],
            n: face.normal,
            face: face.id,
            w: 1.0,
        })
        .collect();
    let brep = Brep {
        volume: 1.0,
        faces: vec![face],
        edges: Vec::<Edge>::new(),
    };
    let acc = Access {
        samples: Samples::new(samples).into(),
        mask: vec![u32::MAX; 3],
        touch: vec![u32::MAX; 3],
        unjudged: Vec::new(),
    };
    (brep, acc)
}

fn height(brep: &Brep, acc: &Access, directions: Vec<V>) -> f64 {
    let s = Settings {
        directions,
        ..Settings::default()
    };
    wall_height(brep, acc, 0, &[0, 1, 2], &s)
}

/// A drafted wall (1 to 5 degrees) is measured along its height, not its length
/// (CamCraftLabs#308): the rib side is 98 mm long and 20 mm high, so the height wins. Before the
/// fix the 3 degree draft left sin 3 deg = 0.052 off horizontal, past the 0.05 cutoff, and +Z was
/// dropped: the top-only default measured 0 and the six sides measured the 98 mm length.
#[test]
fn a_drafted_wall_is_measured_along_its_height() {
    for deg in [1.0, 3.0, 5.0] {
        let (brep, acc) = one_face_brep(rib_side(deg));
        for (name, directions) in [("top only", top_only()), ("six sides", six_axes())] {
            let h = height(&brep, &acc, directions);
            assert!(
                (h - 20.0).abs() < 1e-9,
                "{deg} degree draft, {name}: height {h}, expected 20 and not the 98 mm length"
            );
        }
    }
}

/// A vertical wall keeps its height: the fix changes nothing for it (20 mm high, not 98 mm long).
#[test]
fn a_vertical_wall_is_unchanged() {
    let face = Face {
        tolerance: 0.0,
        id: 0,
        kind: "plane".to_string(),
        area: 98.0 * 20.0,
        normal: [1.0, 0.0, 0.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![
            [1.5, -49.0, 4.0],
            [1.5, 49.0, 4.0],
            [1.5, 49.0, 24.0],
            [1.5, -49.0, 24.0],
        ],
        triangles: Vec::new(),
    };
    let (brep, acc) = one_face_brep(face);
    let h = height(&brep, &acc, six_axes());
    assert!((h - 20.0).abs() < 1e-9, "height {h}, expected 20");
}

/// A horizontal face keeps the old behaviour: its smallest extent along X or Y (CamCraftLabs#308
/// "possibly related" leaves the span of a floor a rule question of its own).
#[test]
fn a_horizontal_face_keeps_its_span() {
    let face = Face {
        tolerance: 0.0,
        id: 0,
        kind: "plane".to_string(),
        area: 100.0 * 100.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: vec![
            [-50.0, -50.0, 4.0],
            [50.0, -50.0, 4.0],
            [50.0, 50.0, 4.0],
            [-50.0, 50.0, 4.0],
        ],
        triangles: Vec::new(),
    };
    let (brep, acc) = one_face_brep(face);
    let h = height(&brep, &acc, six_axes());
    assert!((h - 100.0).abs() < 1e-9, "height {h}, expected 100");
}

/// A draft past the 10 degree tolerance keeps the old behaviour: +Z is too far off the face's
/// plane to count as a side direction, and only the length remains.
#[test]
fn a_draft_past_the_tolerance_is_still_measured_along_its_length() {
    let (brep, acc) = one_face_brep(rib_side(15.0));
    let h = height(&brep, &acc, six_axes());
    assert!((h - 98.0).abs() < 1e-9, "height {h}, expected 98");
}
