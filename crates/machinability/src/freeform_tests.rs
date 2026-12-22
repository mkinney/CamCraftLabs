use super::*;
use crate::brep::Face;
use crate::rules::rules;

/// A plane quad of two triangles from four corners, as a face of kind `kind`.
fn quad(id: usize, kind: &str, p: [V; 4]) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices: p.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

fn brep(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 0.0,
        faces,
        edges: Vec::new(),
    }
}

const Z: V = [0.0, 0.0, 1.0];

#[test]
fn the_step_is_the_scallop_formula() {
    // s = 2 sqrt(2 R h - h^2), the inverse of scallop-ball-flat (data/formulas/formulas.jsonl)
    let (r, h) = (3.0, 0.0128);
    let s = stepover(r, h).expect("step");
    assert!((s - 2.0 * (2.0 * r * h - h * h).sqrt()).abs() < 1e-12);
    // and back: the cusp of that step is h
    let back = r - (r * r - (s / 2.0) * (s / 2.0)).sqrt();
    assert!((back - h).abs() < 1e-12);
    assert!(stepover(3.0, 3.0).is_none());
    assert!(stepover(0.0, 0.01).is_none());
    assert!(stepover(3.0, 0.0).is_none());
}

#[test]
fn the_scallop_is_four_times_the_required_ra() {
    let t = table().expect("table");
    assert!((t.scallop(3.2) - 0.0128).abs() < 1e-12);
    assert!((t.scallop(6.3) - 0.0252).abs() < 1e-12);
    assert!((t.largest_ball_mm() - 12.7).abs() < 1e-12);
}

#[test]
fn the_feed_is_the_catalogue_row_of_the_tool() {
    let t = table().expect("table");
    let al = t.feed("aluminum-6061", "N").expect("aluminium");
    // 1/4 in: 1600 SFM -> 24446 rpm; 2 flutes x 0.003 in -> 146.7 in/min = 3726 mm/min
    let (rpm, f) = al.rate(6.35).expect("rate");
    assert!((rpm - 24446.2).abs() < 0.1, "{rpm}");
    assert!((f - 3725.6).abs() < 0.1, "{f}");
    // a 6 mm ball is within 10 % of 1/4 in and takes its row
    assert!(al.rate(6.0).is_some());
    // a 3 mm ball is below every row
    assert!(al.rate(3.0).is_none());
    // 1/2 in steel: 600 SFM -> 4584 rpm; 4 x 0.0026 in -> 1211 mm/min
    let st = t.feed("steel-1045", "P").expect("steel");
    let (rpm, f) = st.rate(12.7).expect("rate");
    assert!((rpm - 4583.7).abs() < 0.1, "{rpm}");
    assert!((f - 1210.9).abs() < 0.1, "{f}");
    assert_eq!(
        t.feed("brass-c360", "N").map(|f| f.material.as_str()),
        Some("brass")
    );
    assert_eq!(
        t.feed("peek", "plastic").map(|f| f.material.as_str()),
        Some("plastics")
    );
    assert!(t.feed("titanium-6al4v", "S").is_none());
    assert!(t.feed("stainless-304", "M").is_none());
}

#[test]
fn floors_and_walls_need_no_passes_and_a_slope_does() {
    let floor = quad(
        0,
        "other",
        [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
        ],
    );
    let wall = quad(
        1,
        "other",
        [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 0.0, 10.0],
            [0.0, 0.0, 10.0],
        ],
    );
    let b = brep(vec![floor, wall]);
    let e = estimate(&b, &[(0, Z), (1, Z)], 0.5);
    assert_eq!(e, Estimate::default());

    // a 10 x 10 face at 30 degrees from the floor: raster passes 0.5 cos 30 apart across 10 mm
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let slope = quad(
        0,
        "other",
        [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0 * c, 10.0 * s],
            [0.0, 10.0 * c, 10.0 * s],
        ],
    );
    let e = estimate(&brep(vec![slope]), &[(0, Z)], 0.5);
    assert!((e.area - 100.0).abs() < 1e-9);
    assert!((e.path - 200.0).abs() < 1e-9);
    assert!((e.height - 5.0).abs() < 1e-9);
    // across = 10 cos 30 = 8.66 mm at 0.5 cos 30 = 0.433 mm: 20 steps, 21 passes
    assert_eq!(e.passes, 21);

    // the same face at 60 degrees is steep: waterline levels 0.5 sin 60 apart over 8.66 mm
    let steep = quad(
        0,
        "other",
        [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 10.0 * s, 10.0 * c],
            [0.0, 10.0 * s, 10.0 * c],
        ],
    );
    let e = estimate(&brep(vec![steep]), &[(0, Z)], 0.5);
    assert_eq!(e.passes, 21);
    assert!((e.height - 10.0 * c).abs() < 1e-9);
}

#[test]
fn the_points_grow_with_the_time_and_are_whole() {
    let r = rules().expect("rules");
    assert_eq!(points(&r, 0.0), 0.0);
    assert_eq!(points(&r, 0.3), 1.0);
    assert_eq!(points(&r, 1.0), 4.0);
    assert_eq!(points(&r, 2.6), 10.0);
    assert_eq!(points(&r, 4.0), 16.0);
    assert_eq!(points(&r, 40.0), 16.0);
}

#[test]
fn less_than_a_facing_pass_is_a_note_and_one_or_more_is_costly() {
    use findings::Severity;
    assert_eq!(text::severity(0.0), Severity::Note);
    assert_eq!(text::severity(0.99), Severity::Note);
    assert_eq!(text::severity(1.0), Severity::Costly);
    assert_eq!(text::severity(3.5), Severity::Costly);
}

#[test]
fn planes_and_axial_cylinders_are_not_freeform_faces() {
    let s = Settings::default();
    let mut cyl = quad(
        1,
        "cylinder",
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    );
    cyl.axis = Some(Z);
    cyl.radius = Some(20.0);
    cyl.concave = Some(true);
    let mut fillet = cyl.clone();
    fillet.id = 2;
    fillet.axis = Some([1.0, 0.0, 0.0]);
    fillet.radius = Some(5.0);
    let mut channel = fillet.clone();
    channel.id = 3;
    channel.radius = Some(20.0);
    let spline = quad(
        4,
        "other",
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
    );
    let plane = quad(
        0,
        "plane",
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
    );
    let b = brep(vec![plane, cyl, fillet, channel, spline]);
    // the plane, the axial cylinder and the R5 fillet are left out; the R20 channel along X
    // (larger than the largest stock ball, R12.7) and the spline face are 3D
    assert_eq!(faces(&b, &s, 12.7), vec![3, 4]);
}
