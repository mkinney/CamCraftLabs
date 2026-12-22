//! A cone face down to its tip, as SolidCraft writes a drill point: the placement of the cone is at
//! its wide end, so the tip is far outside the (u, v) range that the surface gives for itself
//! (mkinney/nc2sc#47). The solid and its volume are our own, from the textbook cone formula.

#[allow(dead_code)]
mod stepgen;

use machinability_web::step;
use std::f64::consts::PI;
use stepgen::{P, Step, X, Z};

/// The radius of the wide end and the half angle of a 118 degree drill point.
const R: f64 = 2.5527;
const HALF: f64 = 59.0 * PI / 180.0;

/// A cone with its wide end at z = 0 and its tip below, closed by a plane. Its side is one loop:
/// the circle, the seam to the tip and the seam back, from edge `start` on. `off` moves the tip's
/// vertex (not the surface) down, to make a broken file.
fn drill_point(start: usize, off: f64) -> String {
    let mut s = Step::new();
    let o: P = [0.0; 3];
    let a = s.vertex([R, 0.0, 0.0]);
    let tip = s.vertex([0.0, 0.0, -height() - off]);
    let circle = s.arc(a, a, o, Z, X, R);
    let seam = s.line(a, tip);
    let side = s.cone(o, Z, X, R, HALF);
    let mut lp = [(circle, false), (seam, true), (seam, false)];
    lp.rotate_left(start);
    let side = s.face(side, true, &lp);
    let top = s.plane(o, Z, X);
    let top = s.face(top, true, &[(circle, true)]);
    s.text(&[side, top])
}

fn height() -> f64 {
    R / HALF.tan()
}

#[test]
fn a_drill_point_is_read_down_to_its_tip() {
    let volume = PI * R * R * height() / 3.0;
    for start in 0..3 {
        let text = drill_point(start, 0.0);
        step::read(&text).unwrap_or_else(|e| panic!("start {start}, the default mesh: {e}"));
        let b = step::read_within(&text, 0.001).unwrap_or_else(|e| panic!("start {start}: {e}"));
        assert!(
            (b.volume / volume - 1.0).abs() < 2e-3,
            "start {start}: volume {} for {volume}",
            b.volume
        );
        let cone = b.faces.iter().find(|f| f.kind == "cone").expect("the cone");
        let lowest = cone.vertices.iter().fold(0.0f64, |m, p| m.min(p[2]));
        assert!((lowest + height()).abs() < 1e-6, "the tip at {lowest}");
        for p in &cone.vertices {
            let radius = R + p[2] * HALF.tan();
            let error = (p[0].hypot(p[1]) - radius).abs() * HALF.cos();
            assert!(error < 0.0011, "{p:?} is {error} mm off the cone");
        }
    }
}

/// The tip is found only where the file's point is on it: a point past the tip stays an error.
#[test]
fn a_point_past_the_tip_is_refused() {
    let e = step::read(&drill_point(0, 0.5)).expect_err("a point 0.5 mm past the tip");
    assert!(
        e.contains("(cone): a boundary point is not on its surface"),
        "{e}"
    );
}
