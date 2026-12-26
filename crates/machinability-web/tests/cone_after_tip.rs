//! A drill point whose cone is placed at its tip with radius 0, as SolidCraft writes the bottom of a
//! blind hole: the point of the boundary after the tip is searched from the tip, where the surface
//! has no derivative (mkinney/nc2sc#140). The numbers are of our own plate with drilled holes; the
//! volume is the textbook cone formula.

#[allow(dead_code)]
mod stepgen;

use machinability::geom::{V, add, cross, scale, unit};
use machinability_web::step;
use std::f64::consts::PI;
use stepgen::{Step, X, Z};

/// Half of 90 and of 118 degrees.
const HALVES: [f64; 2] = [45.0 * PI / 180.0, 59.0 * PI / 180.0];

struct Drill {
    tip: V,
    /// From the tip to the wide end.
    axis: V,
    /// The radius of the wide end.
    r: f64,
    half: f64,
    /// The radius at the placement of the cone: 0 at the tip.
    placed: f64,
}

/// The cone from its tip up to its wide end, closed by a plane; the loop of its side starts at edge
/// `start`.
fn drill_point(d: &Drill, start: usize) -> String {
    let mut s = Step::new();
    let along = |r: f64| add(d.tip, scale(d.axis, r / d.half.tan()));
    let x = if d.axis[0].abs() < 0.9 {
        unit(cross(d.axis, X))
    } else {
        unit(cross(d.axis, Z))
    };
    let top = along(d.r);
    let a = s.vertex(add(top, scale(x, d.r)));
    let t = s.vertex(d.tip);
    let circle = s.arc(a, a, top, d.axis, x, d.r);
    let seam = s.line(a, t);
    let side = s.cone(along(d.placed), d.axis, x, d.placed, d.half);
    let mut lp = [(circle, false), (seam, true), (seam, false)];
    lp.rotate_left(start);
    let side = s.face(side, true, &lp);
    let lid = s.plane(top, d.axis, x);
    let lid = s.face(lid, true, &[(circle, true)]);
    s.text(&[side, lid])
}

/// Reads the drill point from each of its three edges on; what is wrong goes to `bad`.
fn check(d: &Drill, bad: &mut Vec<String>) {
    let volume = PI * d.r.powi(3) / d.half.tan() / 3.0;
    for start in 0..3 {
        let at = format!("tip {:?} axis {:?} r {} start {start}", d.tip, d.axis, d.r);
        let text = drill_point(d, start);
        if let Err(e) = step::read(&text) {
            bad.push(format!("{at}, the default mesh: {e}"));
        }
        match step::read_within(&text, 0.005) {
            Ok(b) if (b.volume / volume - 1.0).abs() < 1e-2 => {}
            Ok(b) => bad.push(format!("{at}: volume {} for {volume}", b.volume)),
            Err(e) => bad.push(format!("{at}: {e}")),
        }
    }
}

#[test]
fn the_point_after_the_tip_is_found() {
    let mut bad = Vec::new();
    for x in [-36.0, -8.0, 0.0, 26.0, 34.0] {
        for y in [-21.0, -7.0, 0.0, 7.0, 21.0, 24.0] {
            let d = Drill {
                tip: [x, y, -7.0],
                axis: Z,
                r: 2.5,
                half: 1.0297441257097384,
                placed: 0.0,
            };
            check(&d, &mut bad);
        }
    }
    assert!(bad.is_empty(), "{} refused: {bad:#?}", bad.len());
}

/// Three sizes, 90 and 118 degrees, upright, from below and at an angle, with the placement of the
/// cone at its tip and half way up.
#[test]
fn drill_points_of_each_size_and_direction_are_read() {
    let mut bad = Vec::new();
    let axes = [
        Z,
        [0.0, 0.0, -1.0],
        X,
        unit([0.25, 0.1, 1.0]),
        unit([-0.3, 0.2, -1.0]),
    ];
    for axis in axes {
        for r in [1.5, 2.5, 5.0] {
            for half in HALVES {
                for placed in [0.0, r / 2.0] {
                    let tip = [12.37, -14.21, -7.0];
                    let d = Drill {
                        tip,
                        axis,
                        r,
                        half,
                        placed,
                    };
                    check(&d, &mut bad);
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} wrong: {bad:#?}", bad.len());
}
