//! The exact (u, v) of the points of a cone (`GenericChart::on_cone`, mkinney/nc2sc#140), against
//! the cone of ISO 10303-42: a point at the height h over the placement is r + h tan(half) from the
//! axis. Provenance: our own code on that textbook formula.

#[allow(dead_code)]
#[path = "../tests/stepgen/mod.rs"]
mod stepgen;

use super::GenericChart;
use machinability::geom::{V, add, cross, len, scale, sub, unit};
use monstertruck_io::step::load::Table;
use monstertruck_io::step::load::step_geometry::Surface;
use std::f64::consts::PI;
use stepgen::Step;

const O: V = [12.37, -14.21, -7.0];

/// A cone as the STEP reader gives it, from a file with one face on it.
fn cone(axis: V, x: V, r: f64, half: f64) -> Surface {
    let mut s = Step::new();
    let (a, b) = (s.vertex(O), s.vertex(add(O, axis)));
    let edge = s.line(a, b);
    let side = s.cone(O, axis, x, r, half);
    let face = s.face(side, true, &[(edge, true), (edge, false)]);
    let table = Table::from_step(&s.text(&[face])).expect("the file");
    let shell = table.shell.values().next().expect("the shell");
    let shell = table.to_compressed_shell(shell).expect("the B-rep");
    shell.faces[0].surface.clone()
}

/// Upright, upside down and at an angle.
fn axes() -> [V; 3] {
    [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], unit([0.25, 0.1, 1.0])]
}

/// Each cone: its surface, axis, x direction, radius at the placement and half angle.
fn each(mut f: impl FnMut(&GenericChart, V, V, f64, f64)) {
    for axis in axes() {
        let x = unit(cross(axis, [0.0, 1.0, 0.0]));
        for r in [0.0, 2.5] {
            for half in [45.0, 59.0] {
                let half: f64 = half * PI / 180.0;
                let s = cone(axis, x, r, half);
                f(&GenericChart::new(&s, 0.1), axis, x, r, half);
            }
        }
    }
}

#[test]
fn each_point_of_a_cone_has_its_uv() {
    each(|c, axis, x, r, half| {
        let y = cross(axis, x);
        let tip = -r / half.tan();
        // Heights from the tip, on both sides of it.
        for h in [-3.0, -0.01, 0.01, 1.0, 1.502, 40.0] {
            for k in 0..12 {
                let t = PI * k as f64 / 6.0;
                let radius = h * half.tan();
                let out = add(scale(x, t.cos()), scale(y, t.sin()));
                let q = add(O, add(scale(axis, tip + h), scale(out, radius)));
                let (u, v) = c.on_cone(q, Some((0.0, 0.0))).expect("a (u, v)");
                let off = c.dist(q, (u, v));
                assert!(off < 1e-6, "axis {axis:?} r {r} h {h} t {t}: {off} off");
            }
        }
    });
}

#[test]
fn the_tip_takes_the_u_of_the_point_before() {
    each(|c, axis, _, r, half| {
        let tip = add(O, scale(axis, -r / half.tan()));
        for u in [0.0, 2.0, 7.0] {
            let uv = c.on_cone(tip, Some((u, 1.0))).expect("a (u, v)");
            assert!((uv.0 - u).abs() < 1e-12 && c.dist(tip, uv) < 1e-6, "{uv:?}");
        }
        assert!(c.dist(tip, c.on_cone(tip, None).expect("a (u, v)")) < 1e-6);
    });
}

/// The formula gives a (u, v) for a point off the cone too; `uv` keeps it only within the limit.
#[test]
fn a_point_off_the_cone_stays_refused() {
    use crate::mesh::Chart;
    each(|c, axis, x, r, half| {
        let tip = add(O, scale(axis, -r / half.tan()));
        for off in [scale(axis, -0.5), scale(axis, 0.5), scale(x, 0.5)] {
            let q = add(tip, off);
            assert!(len(sub(q, tip)) > 0.4);
            assert_eq!(c.uv(q, Some((0.0, 0.0))), None, "axis {axis:?} {off:?}");
        }
    });
}
