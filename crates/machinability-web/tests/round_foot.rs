//! A disc with a flat milled in its top, read from STEP: it stands on its full round bottom, so it
//! gets no MACH-HOLD, whatever its size and wherever the points of the mesh fall (CamCraftLabs#1084).

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability::plan::Hold;
use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::{P, Step, X, Z};

const DOWN: P = [0.0, 0.0, -1.0];

/// A disc of radius `r`, 12 mm high, with a flat at 0.7 of the radius cut 6 mm deep. As a CAD program
/// writes it: one round face with a seam, and the bottom circle one edge from the seam round to it.
/// So the points of the bottom and those of the arcs above it lie at different angles.
fn disc_with_a_flat(r: f64) -> String {
    let mut s = Step::new();
    let (x, y) = (0.7 * r, r * (1.0 - 0.49_f64).sqrt());
    let up = |z: f64| [0.0, 0.0, z];
    let back = [-1.0, 0.0, 0.0];
    let (seam_low, seam_high) = (s.vertex([-r, 0.0, 0.0]), s.vertex([-r, 0.0, 12.0]));
    let one = [6.0, 12.0].map(|z| s.vertex([x, y, z]));
    let two = [6.0, 12.0].map(|z| s.vertex([x, -y, z]));
    let circle = s.arc(seam_low, seam_low, up(0.0), Z, back, r);
    let seam = s.line(seam_low, seam_high);
    let left = s.arc(one[1], seam_high, up(12.0), Z, X, r);
    let right = s.arc(seam_high, two[1], up(12.0), Z, X, r);
    let step = s.arc(two[0], one[0], up(6.0), Z, X, r);
    let (one_up, two_up) = (s.line(one[0], one[1]), s.line(two[0], two[1]));
    let (chord, chord_top) = (s.line(one[0], two[0]), s.line(one[1], two[1]));
    let round = s.cylinder(up(0.0), Z, back, r);
    let bottom = s.plane(up(0.0), DOWN, X);
    let lid = s.plane(up(12.0), Z, X);
    let ledge = s.plane(up(6.0), Z, X);
    let flat = s.plane([x, 0.0, 6.0], X, Z);
    let around = [
        (circle, true),
        (seam, true),
        (left, false),
        (one_up, false),
        (step, false),
        (two_up, true),
        (right, false),
        (seam, false),
    ];
    let wall = [
        (chord, false),
        (one_up, true),
        (chord_top, true),
        (two_up, false),
    ];
    let faces = [
        s.face(round, true, &around),
        s.face(bottom, true, &[(circle, false)]),
        s.face(
            lid,
            true,
            &[(left, true), (right, true), (chord_top, false)],
        ),
        s.face(ledge, true, &[(step, true), (chord, true)]),
        s.face(flat, true, &wall),
    ];
    s.text(&faces)
}

#[test]
fn a_disc_with_a_flat_from_step_stands_on_its_bottom() {
    for d in [
        10.0, 12.0, 16.0, 20.0, 25.0, 30.0, 32.0, 40.0, 50.0, 63.0, 80.0, 100.0,
    ] {
        let b = step::read(&disc_with_a_flat(d / 2.0)).expect("read");
        assert_eq!(b.faces.len(), 5, "D{d}");
        let a = analyze("disc", &b, &Settings::default()).expect("analyze");
        let found: Vec<&str> = a
            .report
            .findings
            .iter()
            .map(|f| f.rule_id.as_str())
            .collect();
        assert!(!found.contains(&"MACH-HOLD"), "D{d}: {found:?}");
        assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 1 }, "D{d}");
        assert_eq!(a.hold_ways[0][0].id, "chuck_collet", "D{d}");
    }
}
