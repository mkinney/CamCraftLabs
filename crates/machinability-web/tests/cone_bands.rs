//! A cone that the file writes in two bands is one cone (CamCraftLabs#1619): the point of a blind
//! hole is one end, and a countersink is one in each of its bands. The angle of a cone is that
//! about its own axis, also when the tool direction is a little off it, and a limit in mm holds in
//! inches too.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::halves::turned_in_halves;
use stepgen::turned::{bored, in_inches, turned};

const POINT: &str = "MACH-HOLE-POINT";
const CHAMFER: &str = "MACH-EDGE-CHAMFER";

fn rate(text: &str, s: &Settings) -> Analysis {
    let b = step::read(text).unwrap_or_else(|e| panic!("{e}"));
    analyze("part", &b, s).unwrap_or_else(|e| panic!("{e}"))
}

/// The number of faces that each finding of `rule` marks.
fn marked(a: &Analysis, rule: &str) -> Vec<usize> {
    let marks = a.marks.iter().filter(|m| m.rule_id == rule);
    marks.map(|m| m.faces.len()).collect()
}

/// How deep a cone of `angle` degrees is from the radius `r` to its tip.
fn deep(r: f64, angle: f64) -> f64 {
    r / (angle / 2.0).to_radians().tan()
}

/// The outline of a block with a D6 blind hole, 10 deep, whose cone of `angle` degrees has a corner
/// at each radius of `at`.
fn banded(angle: f64, at: &[f64]) -> Vec<(f64, f64)> {
    let tip = 30.0 - deep(3.0, angle);
    let mut line = vec![(20.0, 0.0), (20.0, 40.0), (3.0, 40.0), (3.0, 30.0)];
    line.extend(at.iter().map(|r| (*r, tip + deep(*r, angle))));
    line.extend([(0.0, tip), (0.0, 0.0)]);
    line
}

/// Two bands have no face on both the wall and the tip, and the middle one of three is on neither.
#[test]
fn the_point_of_a_drill_in_bands_gives_nothing() {
    for at in [&[1.5][..], &[2.9], &[0.1], &[2.0, 1.0]] {
        let line = banded(118.0, at);
        for text in [turned(&line), turned_in_halves(&line)] {
            let a = rate(&text, &Settings::default());
            for rule in [POINT, CHAMFER, "MACH-ODD-ANGLE"] {
                assert!(marked(&a, rule).is_empty(), "{at:?}: {rule}");
            }
            assert!(a.tools.is_empty(), "{at:?}: {:?}", a.tools);
        }
    }
}

/// An end of 77 degrees is one finding, which marks each band.
#[test]
fn an_odd_end_in_bands_is_one_finding() {
    for at in [&[1.5][..], &[2.0, 1.0]] {
        let (line, bands) = (banded(77.0, at), at.len() + 1);
        let whole = rate(&turned(&line), &Settings::default());
        assert_eq!(marked(&whole, POINT), [bands], "{at:?}");
        assert!(marked(&whole, CHAMFER).is_empty(), "{at:?}");
        let halves = rate(&turned_in_halves(&line), &Settings::default());
        assert_eq!(marked(&halves, POINT), [2 * bands], "{at:?}");
    }
}

/// The upper band of a countersink touches no hole, and is part of a countersink all the same.
#[test]
fn each_band_of_a_countersink_is_a_countersink() {
    let line = [(5.0, 30.0), (4.0, 29.0), (2.5, 27.5), (2.5, 0.0)];
    let a = rate(&bored(30.0, &line), &Settings::default());
    assert!(!a.tools.is_empty());
    for t in &a.tools {
        assert!(t.text.starts_with("90 deg countersink"), "{}", t.text);
    }
}

/// The settings with each tool direction turned by `off` degrees about Y: the top one goes to +X.
fn off_by(off: f64) -> Settings {
    let (sin, cos) = off.to_radians().sin_cos();
    let mut s = Settings::default();
    for d in &mut s.directions {
        *d = [d[0] * cos + d[2] * sin, d[1], d[2] * cos - d[0] * sin];
    }
    s
}

/// A D5 hole with a countersink of `angle` degrees to D10; its cone in one band or two.
fn sunk(angle: f64, bands: bool) -> Vec<(f64, f64)> {
    let low = |r: f64| 30.0 - (deep(5.0, angle) - deep(r, angle));
    let mut line = vec![(2.5, 0.0), (20.0, 0.0), (20.0, 30.0), (5.0, 30.0)];
    line.extend(bands.then(|| (4.0, low(4.0))));
    line.push((2.5, low(2.5)));
    line
}

/// 90 degrees is a stock tool and 89.2 is not, whatever side the tool direction leans to. 0.7
/// degrees is still within the cosine of 0.9999 that counts as one direction.
#[test]
fn a_tool_direction_a_little_off_does_not_change_the_angle() {
    let mut wrong = Vec::new();
    for off in [0.0, 0.4, -0.4, 0.7] {
        let s = off_by(off);
        for bands in [false, true] {
            for (angle, stock) in [(90.0, true), (89.2, false), (82.0, true), (77.0, false)] {
                let line = sunk(angle, bands);
                for text in [turned(&line), turned_in_halves(&line)] {
                    let a = rate(&text, &s);
                    let odd = marked(&a, CHAMFER).len();
                    if a.tools.is_empty() == stock || (odd == 0) != stock {
                        let tools = a.tools.len();
                        wrong.push(format!("{angle}, {off}, {bands}: {odd} odd, {tools} tools"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The chamfer round a post has the axis of the post.
#[test]
fn so_it_is_on_the_outside() {
    for (angle, stock) in [(90.0, true), (89.2, false)] {
        let post = turned(&[
            (0.0, 0.0),
            (20.0, 0.0),
            (20.0, 30.0 - deep(2.0, angle)),
            (18.0, 30.0),
            (0.0, 30.0),
        ]);
        let a = rate(&post, &off_by(0.4));
        assert_eq!(!a.tools.is_empty(), stock, "{angle}: {:?}", a.tools);
        assert_eq!(marked(&a, CHAMFER).is_empty(), stock, "{angle}");
    }
}

/// D32 in inches with nine decimals is 32.000000008 mm: the widest drill, as in mm.
#[test]
fn the_widest_drill_is_the_same_in_inches() {
    let hole = |unit: f64, r: f64| {
        let line = [
            (30.0, 0.0),
            (30.0, 60.0),
            (r, 60.0),
            (r, 45.0),
            (0.0, 45.0 - deep(r, 77.0)),
            (0.0, 0.0),
        ];
        turned(&line.map(|(r, z)| (r / unit, z / unit)))
    };
    let inches = in_inches(&hole(25.4, 16.0));
    let b = step::read(&inches).expect("a file in inches");
    let mut radii = b.faces.iter().filter_map(|f| f.radius);
    let r = radii.find(|r| *r < 20.0).expect("the hole");
    assert!(r > 16.0 && r < 16.000001, "{r}");
    let s = Settings::default();
    assert_eq!(marked(&rate(&hole(1.0, 16.0), &s), POINT), [1]);
    assert_eq!(marked(&rate(&inches, &s), POINT), [1]);
    // A hole that is wider for true is bored.
    assert!(marked(&rate(&hole(1.0, 16.1), &s), POINT).is_empty());
}
