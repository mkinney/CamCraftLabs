//! A countersunk hole whose countersink is two half cones, as many CAD programs write it
//! (CamCraftLabs#1637): the plate of the issue, a D5 through hole with a 90 degree countersink
//! to D11, with the cone in two faces that share two straight seams, and the same part with the
//! cone in one face. The reader must give the two halves one surface and equal normals on the
//! seams, and the check must name no MACH-HOLE-CROSS on either.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42, as in the parent
//! module (tests/stepgen).

#[allow(dead_code)]
mod stepgen;

use machinability::brep::Edge;
use machinability::geom::dot;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::f64::consts::PI;
use stepgen::{Step, X, Z};

/// The plate: 20 x 20 x 10 mm, x and y from -10 to 10.
const W: f64 = 10.0;
const H: f64 = 10.0;
/// The through hole D5 and the countersink D11 of the issue.
const R_IN: f64 = 2.5;
const R_OUT: f64 = 5.5;
/// The height where the 90 degree countersink meets the hole: 3 mm of radius in 3 mm of height.
const Z_CSK: f64 = H - (R_OUT - R_IN);
/// The plate's volume: 4000 mm^3 less the hole (pi * 2.5^2 * 7) and the countersink (the frustum
/// of pi * 3 / 3 * (2.5^2 + 2.5 * 5.5 + 5.5^2)). The mesh chords the rounds, so it reads a hair
/// more than this.
const VOLUME: f64 = 4000.0 - PI * 6.25 * 7.0 - PI * (6.25 + 13.75 + 30.25);

/// The plate with the hole. `halves` writes the countersink cone in two faces sharing two seams;
/// otherwise the cone is one face. The shell is written so that every edge runs in opposite
/// senses through its two faces.
fn plate(halves: bool) -> String {
    let mut s = Step::new();
    // The box: the corners at the bottom (b) and the top (t), the edges of the two rectangles
    // (eb, et) and the four uprights (ev).
    let b = [
        s.vertex([-W, -W, 0.0]),
        s.vertex([W, -W, 0.0]),
        s.vertex([W, W, 0.0]),
        s.vertex([-W, W, 0.0]),
    ];
    let t = [
        s.vertex([-W, -W, H]),
        s.vertex([W, -W, H]),
        s.vertex([W, W, H]),
        s.vertex([-W, W, H]),
    ];
    let eb = [
        s.line(b[0], b[1]),
        s.line(b[1], b[2]),
        s.line(b[2], b[3]),
        s.line(b[3], b[0]),
    ];
    let et = [
        s.line(t[0], t[1]),
        s.line(t[1], t[2]),
        s.line(t[2], t[3]),
        s.line(t[3], t[0]),
    ];
    let ev = [
        s.line(b[0], t[0]),
        s.line(b[1], t[1]),
        s.line(b[2], t[2]),
        s.line(b[3], t[3]),
    ];
    // The hole: the circle at the bottom face, the ring where the cone meets the hole at
    // Z_CSK (in two halves, at the angles 0 and 180 degrees), the ring where the cone meets the
    // top face, and the two seams of the halves.
    let cb = s.vertex([R_IN, 0.0, 0.0]);
    let i0 = s.vertex([R_IN, 0.0, Z_CSK]);
    let i1 = s.vertex([-R_IN, 0.0, Z_CSK]);
    let o0 = s.vertex([R_OUT, 0.0, H]);
    let o1 = s.vertex([-R_OUT, 0.0, H]);
    let circ_bot = s.arc(cb, cb, [0.0; 3], Z, X, R_IN);
    let arc_in_a = s.arc(i0, i1, [0.0, 0.0, Z_CSK], Z, X, R_IN);
    let arc_in_b = s.arc(i1, i0, [0.0, 0.0, Z_CSK], Z, X, R_IN);
    let arc_out_a = s.arc(o0, o1, [0.0, 0.0, H], Z, X, R_OUT);
    let arc_out_b = s.arc(o1, o0, [0.0, 0.0, H], Z, X, R_OUT);
    let seam_0 = s.line(i0, o0);
    let seam_p = s.line(i1, o1);
    // The whole-cone control: the two rings as whole circles, and the seams that cut the closed
    // bands of the wall and of the cone, as a cone down to its tip carries one (tests/cone_tip).
    let circ_in = s.arc(i0, i0, [0.0, 0.0, Z_CSK], Z, X, R_IN);
    let circ_out = s.arc(o0, o0, [0.0, 0.0, H], Z, X, R_OUT);
    let seam_wall = s.line(cb, i0);
    let seam_whole = s.line(i0, o0);
    // The surfaces: each plane with its outward normal, the hole wall, and one cone for the
    // countersink, which the two halves share.
    let bottom = s.plane([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], X);
    let top = s.plane([0.0, 0.0, H], Z, X);
    let side_n = s.plane([0.0, -W, 0.0], [0.0, -1.0, 0.0], X);
    let side_e = s.plane([W, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let side_s = s.plane([0.0, W, 0.0], [0.0, 1.0, 0.0], X);
    let side_w = s.plane([-W, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let wall = s.cylinder([0.0, 0.0, 0.0], Z, X, R_IN);
    let cone = s.cone([0.0, 0.0, Z_CSK], Z, X, R_IN, PI / 4.0);
    // The faces. Each loop runs so that the material lies on its left.
    let f_bottom = s.face_with_holes(
        bottom,
        true,
        &[
            &[
                (eb[0], false),
                (eb[3], false),
                (eb[2], false),
                (eb[1], false),
            ],
            &[(circ_bot, true)],
        ],
    );
    // The top face's hole: the outer ring of the cone, in halves or whole.
    let top_hole: &[(usize, bool)] = if halves {
        &[(arc_out_a, false), (arc_out_b, false)]
    } else {
        &[(circ_out, false)]
    };
    let f_top = s.face_with_holes(
        top,
        true,
        &[
            &[(et[0], true), (et[1], true), (et[2], true), (et[3], true)],
            top_hole,
        ],
    );
    let f_side_n = s.face(
        side_n,
        true,
        &[(eb[0], true), (ev[1], true), (et[0], false), (ev[0], false)],
    );
    let f_side_e = s.face(
        side_e,
        true,
        &[(eb[1], true), (ev[2], true), (et[1], false), (ev[1], false)],
    );
    let f_side_s = s.face(
        side_s,
        true,
        &[(eb[2], true), (ev[3], true), (et[2], false), (ev[2], false)],
    );
    let f_side_w = s.face(
        side_w,
        true,
        &[(eb[3], true), (ev[0], true), (et[3], false), (ev[3], false)],
    );
    // The hole wall: its normal points to the axis, so against the surface's own. The band is
    // closed, so its loop runs round the bottom circle, up the seam, round the inner ring of the
    // cone and back down the seam.
    let wall_loop: &[(usize, bool)] = if halves {
        &[
            (circ_bot, false),
            (seam_wall, true),
            (arc_in_a, true),
            (arc_in_b, true),
            (seam_wall, false),
        ]
    } else {
        &[
            (circ_bot, false),
            (seam_wall, true),
            (circ_in, true),
            (seam_wall, false),
        ]
    };
    let f_wall = s.face(wall, false, wall_loop);
    // The countersink: its normal points into the hole, so against the surface's own. In one
    // face it is the band of the two rings; in two, each half runs from the hole ring to the top
    // ring and back along the two seams.
    let f_cone = if halves {
        let a = s.face(
            cone,
            false,
            &[
                (seam_0, true),
                (arc_out_a, true),
                (seam_p, false),
                (arc_in_a, false),
            ],
        );
        let b = s.face(
            cone,
            false,
            &[
                (seam_0, false),
                (arc_in_b, false),
                (seam_p, true),
                (arc_out_b, true),
            ],
        );
        vec![a, b]
    } else {
        vec![s.face(
            cone,
            false,
            &[
                (seam_whole, true),
                (circ_out, true),
                (seam_whole, false),
                (circ_in, false),
            ],
        )]
    };
    let mut faces = vec![
        f_bottom, f_top, f_side_n, f_side_e, f_side_s, f_side_w, f_wall,
    ];
    faces.extend(f_cone);
    s.text(&faces)
}

/// The cone faces and the seam edges between them, as the reader gives them.
fn cones_and_seams(b: &machinability::brep::Brep) -> (Vec<usize>, Vec<&Edge>) {
    let cones: Vec<usize> = b
        .faces
        .iter()
        .filter(|f| f.kind == "cone")
        .map(|f| f.id)
        .collect();
    let seams: Vec<&Edge> = b
        .edges
        .iter()
        .filter(|e| e.faces.len() == 2 && e.faces.iter().all(|f| cones.contains(f)))
        .filter(|e| e.line)
        .collect();
    (cones, seams)
}

/// The MACH-HOLE-CROSS findings of the analysis.
fn cross(b: &machinability::brep::Brep) -> Vec<String> {
    let a = analyze("split_cone", b, &Settings::default()).expect("the analysis");
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-HOLE-CROSS")
        .map(|f| f.what.clone())
        .collect()
}

#[test]
fn a_countersink_in_two_half_cones_is_no_cross_hole() {
    let text = plate(true);
    let b = step::read(&text).unwrap_or_else(|e| panic!("the file in halves: {e}"));
    assert!(
        (b.volume / VOLUME - 1.0).abs() < 1e-2,
        "volume {} for {VOLUME}",
        b.volume
    );
    // The two halves are one cone: two cone faces, and the two seams between them carry the
    // equal normals of the one surface.
    let (cones, seams) = cones_and_seams(&b);
    assert_eq!(cones.len(), 2, "the cone faces: {cones:?}");
    assert_eq!(seams.len(), 2, "the seams of the two halves");
    for e in &seams {
        let n = e
            .normals
            .unwrap_or_else(|| panic!("the seam {:?} has no normals", e.faces));
        assert!(
            dot(n[0], n[1]) > 1.0 - 1e-6,
            "the seam {:?} has normals {:?} and {:?}",
            e.faces,
            n[0],
            n[1]
        );
    }
    assert!(cross(&b).is_empty(), "the finding of the halves");
}

#[test]
fn the_same_hole_with_a_whole_cone_is_the_same_answer() {
    let b = step::read(&plate(false)).unwrap_or_else(|e| panic!("the file with one cone: {e}"));
    assert!(
        (b.volume / VOLUME - 1.0).abs() < 1e-2,
        "volume {} for {VOLUME}",
        b.volume
    );
    let (cones, seams) = cones_and_seams(&b);
    assert_eq!(cones.len(), 1, "the cone faces: {cones:?}");
    assert!(
        seams.is_empty(),
        "a whole cone has no seam between two faces"
    );
    assert!(cross(&b).is_empty(), "the finding of the whole cone");
}
