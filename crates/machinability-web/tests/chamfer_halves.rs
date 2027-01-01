//! A chamfer or countersink that many CAD programs write as two half cones is one finding of the
//! whole length (CamCraftLabs#1651): the plate of the issue, a 40 x 40 x 12 block with a D10
//! through hole and a 77 degree countersink that opens it to D16, with the cone in one face and
//! in two; and the same hole with a countersink at each end, which stays two findings.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42, as in the parent
//! module (tests/stepgen), and the loops follow those of tests/split_cone.

#[allow(dead_code)]
mod stepgen;

use machinability::brep::Brep;
use machinability::settings::six_axes;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::f64::consts::PI;
use stepgen::{Step, X, Z};

/// The plate: 40 x 40 mm, x and y from -20 to 20, 12 mm high.
const W: f64 = 20.0;
const H: f64 = 12.0;
/// The through hole D10 and the countersink D16 of the issue.
const R_IN: f64 = 5.0;
const R_OUT: f64 = 8.0;
/// The 77 degree included angle of the issue: the cone half angle from its axis, in radians.
const HALF: f64 = 38.5 * PI / 180.0;

/// The height of one countersink: 3 mm of radius at 38.5 degrees from the axis.
fn csk() -> f64 {
    (R_OUT - R_IN) / HALF.tan()
}

/// The volume of the plate less the hole and its countersink frustums; the mesh chords the
/// rounds, so it reads a hair more.
fn volume(both_ends: bool) -> f64 {
    let hole = H - if both_ends { 2.0 * csk() } else { csk() };
    let frustum = PI * csk() / 3.0 * (R_IN * R_IN + R_IN * R_OUT + R_OUT * R_OUT);
    let n = if both_ends { 2.0 } else { 1.0 };
    4.0 * W * W * H - PI * R_IN * R_IN * hole - n * frustum
}

/// A ring of radius `r` at height `z`: the two half arcs at the angles 0 and 180 degrees, the
/// whole circle, and the two vertices at the ends of the seams.
type Ring = (usize, usize, usize, (usize, [f64; 3]), (usize, [f64; 3]));

fn ring(s: &mut Step, r: f64, z: f64) -> Ring {
    let p0 = s.vertex([r, 0.0, z]);
    let p1 = s.vertex([-r, 0.0, z]);
    let a = s.arc(p0, p1, [0.0, 0.0, z], Z, X, r);
    let b = s.arc(p1, p0, [0.0, 0.0, z], Z, X, r);
    let whole = s.arc(p0, p0, [0.0, 0.0, z], Z, X, r);
    (a, b, whole, p0, p1)
}

/// The plate with the hole and its countersinks. `halves` writes every cone in two faces sharing
/// two straight seams; otherwise each cone is one face. `both_ends` opens the hole with a second
/// countersink at the bottom. The loops follow those of tests/split_cone.
fn plate(halves: bool, both_ends: bool) -> String {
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
    // The rings of the hole. At the top, the cone meets the wall at R_IN below the top face and
    // opens to R_OUT at the top; at the bottom, from R_IN above the bottom face down to R_OUT at
    // the bottom when there is a second countersink, else the hole opens at R_IN on the bottom.
    let z_it = H - csk();
    let z_ib = if both_ends { csk() } else { 0.0 };
    let (ot_a, ot_b, ot_whole, ot0, ot1) = ring(&mut s, R_OUT, H);
    let (it_a, it_b, it_whole, it0, it1) = ring(&mut s, R_IN, z_it);
    let (ib_a, ib_b, ib_whole, ib0, ib1) = ring(&mut s, R_IN, z_ib);
    // The bottom ring and the seams of the bottom cone, only when there is a bottom cone.
    let bottom: Option<(usize, usize, usize, usize, usize, usize)> = if both_ends {
        let (bb_a, bb_b, bb_whole, bb0, bb1) = ring(&mut s, R_OUT, 0.0);
        Some((
            bb_a,
            bb_b,
            bb_whole,
            s.line(ib0, bb0),
            s.line(ib1, bb1),
            s.line(ib0, bb0),
        ))
    } else {
        None
    };
    // The seams of the top cone and of the wall.
    let top_seams = (s.line(it0, ot0), s.line(it1, ot1), s.line(it0, ot0));
    let seam_wall = s.line(ib0, it0);
    // The surfaces: each plane with its outward normal, the hole wall, and the two cones.
    let surf_bottom = s.plane([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], X);
    let top = s.plane([0.0, 0.0, H], Z, X);
    let side_n = s.plane([0.0, -W, 0.0], [0.0, -1.0, 0.0], X);
    let side_e = s.plane([W, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let side_s = s.plane([0.0, W, 0.0], [0.0, 1.0, 0.0], X);
    let side_w = s.plane([-W, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let wall = s.cylinder([0.0, 0.0, 0.0], Z, X, R_IN);
    let cone_t = s.cone([0.0, 0.0, z_it], Z, X, R_IN, HALF);
    let cone_b = s.cone([0.0, 0.0, z_ib], [0.0, 0.0, -1.0], X, R_IN, HALF);
    // The faces. Each loop runs so that the material lies on its left.
    let f_bottom = s.face_with_holes(
        surf_bottom,
        true,
        &[
            &[
                (eb[0], false),
                (eb[3], false),
                (eb[2], false),
                (eb[1], false),
            ],
            match (bottom, halves) {
                (Some((bb_a, bb_b, ..)), true) => vec![(bb_a, false), (bb_b, false)],
                (Some((_, _, bb_whole, ..)), false) => vec![(bb_whole, false)],
                (None, _) => vec![(ib_whole, true)],
            }
            .as_slice(),
        ],
    );
    let top_hole: &[(usize, bool)] = if halves {
        &[(ot_a, false), (ot_b, false)]
    } else {
        &[(ot_whole, false)]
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
    // The hole wall: its normal points to the axis, so against the surface's own. Its band runs
    // from the bottom ring of the wall to the ring where the top cone meets it.
    let wall_loop: Vec<(usize, bool)> = if halves {
        let mut l = if both_ends {
            vec![(ib_b, false), (ib_a, false)]
        } else {
            vec![(ib_whole, false)]
        };
        l.push((seam_wall, true));
        l.push((it_a, true));
        l.push((it_b, true));
        l.push((seam_wall, false));
        l
    } else {
        vec![
            (ib_whole, false),
            (seam_wall, true),
            (it_whole, true),
            (seam_wall, false),
        ]
    };
    let f_wall = s.face(wall, false, &wall_loop);
    // The top countersink: its normal points into the hole, so against the surface's own.
    let (st0, stp, seam_whole_t) = top_seams;
    let f_cone_t = if halves {
        vec![
            s.face(
                cone_t,
                false,
                &[(st0, true), (ot_a, true), (stp, false), (it_a, false)],
            ),
            s.face(
                cone_t,
                false,
                &[(st0, false), (it_b, false), (stp, true), (ot_b, true)],
            ),
        ]
    } else {
        vec![s.face(
            cone_t,
            false,
            &[
                (seam_whole_t, true),
                (ot_whole, true),
                (seam_whole_t, false),
                (it_whole, false),
            ],
        )]
    };
    // The bottom countersink, when there is one: it opens downwards.
    let f_cone_b = match (bottom, halves) {
        (None, _) => vec![],
        (Some((bb_a, bb_b, _, sb0, sbp, _)), true) => vec![
            s.face(
                cone_b,
                false,
                &[(sb0, true), (bb_a, true), (sbp, false), (ib_a, false)],
            ),
            s.face(
                cone_b,
                false,
                &[(sb0, false), (ib_b, false), (sbp, true), (bb_b, true)],
            ),
        ],
        (Some((_, _, bb_whole, _, _, seam_whole_b)), false) => vec![s.face(
            cone_b,
            false,
            &[
                (seam_whole_b, true),
                (bb_whole, true),
                (seam_whole_b, false),
                (ib_whole, false),
            ],
        )],
    };
    let mut faces = vec![
        f_bottom, f_top, f_side_n, f_side_e, f_side_s, f_side_w, f_wall,
    ];
    faces.extend(f_cone_t);
    faces.extend(f_cone_b);
    s.text(&faces)
}

fn read(halves: bool, both_ends: bool) -> Brep {
    let text = plate(halves, both_ends);
    let b = step::read(&text)
        .unwrap_or_else(|e| panic!("the file (halves {halves}, both ends {both_ends}): {e}"));
    assert!(
        (b.volume / volume(both_ends) - 1.0).abs() < 2e-2,
        "volume {} for {} (halves {halves}, both ends {both_ends})",
        b.volume,
        volume(both_ends)
    );
    b
}

/// The MACH-EDGE-CHAMFER findings of the analysis and the faces each one marks.
fn chamfers(b: &Brep, s: &Settings) -> (Vec<String>, Vec<Vec<usize>>) {
    let a = analyze("chamfer_halves", b, s).expect("the analysis");
    let mut whats = Vec::new();
    let mut faces = Vec::new();
    for (f, m) in a.report.findings.iter().zip(&a.marks) {
        if f.rule_id == "MACH-EDGE-CHAMFER" {
            whats.push(f.what.clone());
            faces.push(m.faces.clone());
        }
    }
    (whats, faces)
}

fn rule_ids(b: &Brep) -> Vec<String> {
    let a = analyze("chamfer_halves", b, &Settings::default()).expect("the analysis");
    let mut ids: Vec<String> = a
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.clone())
        .collect();
    ids.sort();
    ids
}

#[test]
fn a_countersink_in_two_half_cones_is_one_finding_of_the_whole_length() {
    let s = Settings::default();
    let whole = read(false, false);
    let halves = read(true, false);
    let (ww, wf) = chamfers(&whole, &s);
    let (hw, hf) = chamfers(&halves, &s);
    assert_eq!(ww.len(), 1, "the whole cone: {ww:?}");
    assert_eq!(hw.len(), 1, "the halves: {hw:?}");
    // The same chamfer: the whole length (the frustum of R5 to R8 at 38.5 degrees is 41.0 mm
    // along the edge), the same width and angle within the mesh's own noise (the two half cones
    // are tessellated apart from the whole one, a tenth of a degree).
    for w in [&ww[0], &hw[0]] {
        assert!(w.contains("41.0 mm long"), "{w}");
        assert!(w.contains("4.8 mm wide"), "{w}");
    }
    assert_eq!(wf[0].len(), 1, "the whole cone marks one face");
    assert_eq!(hf[0].len(), 2, "the two halves are both marked: {hf:?}");
    // No other finding differs between the two files.
    assert_eq!(rule_ids(&halves), rule_ids(&whole));
}

#[test]
fn two_countersinks_on_one_axis_stay_two_findings() {
    let s = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    for halves in [false, true] {
        let b = read(halves, true);
        let (whats, faces) = chamfers(&b, &s);
        assert_eq!(
            whats.len(),
            2,
            "the two countersinks (halves {halves}): {whats:?}"
        );
        assert_ne!(whats[0], whats[1], "the two findings are alike");
        for f in &faces {
            assert_eq!(
                f.len(),
                if halves { 2 } else { 1 },
                "halves {halves}: {faces:?}"
            );
        }
    }
}
