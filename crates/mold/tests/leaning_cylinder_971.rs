//! CamCraftLabs#971: a cylinder that leans from the way out holds, also when it leans by less
//! than 2.5 degrees: a side hole whose slide is a little off its axis, and a bore and a boss that
//! lean from the main pull.
//! Provenance: our own geometry: the stored part `rounded_box_hole` (its script is in
//! tools/mold-parts) and a box meshed here; the cases are from the triage of the pull request.

mod common;

use common::{counts, data};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
use mold::{Check, Settings, check};
use std::f64::consts::PI;

/// Segments round the cylinder; a multiple of 8, so that the box corners are among the points.
const AROUND: usize = 48;
/// Half the width of the box, and its height, in mm.
const HALF: f64 = 20.0;
const TOP: f64 = 20.0;

fn n(c: &Check, rule: &str) -> u64 {
    counts(c).get(rule).copied().unwrap_or(0)
}

/// The D8 x 40 mm hole runs along Y. A slide along it frees it; a slide that is off by `deg`, to
/// the side or upward, binds in it.
#[test]
fn a_slide_off_the_axis_of_the_hole_does_not_free_it() {
    let path = data("test-parts/rounded_box_hole.brep.json");
    let b = machinability::reader::load(&path).expect("part");
    for deg in [0.0_f64, 0.1, 0.5, 1.0, 2.0, 2.5] {
        let (sin, cos) = deg.to_radians().sin_cos();
        for slide in [[sin, cos, 0.0], [0.0, cos, sin]] {
            let s = Settings {
                parting: Some(2.0),
                side_actions: vec![slide],
                material: "pp".to_string(),
                ..Settings::default()
            };
            let c = check("rounded_box_hole", &b, &s).expect("check");
            let freed = deg == 0.0;
            assert_eq!(
                (n(&c, "MOLD-UNDERCUT") > 0, n(&c, "MOLD-SIDE-ACTION") > 0),
                (!freed, freed),
                "slide {slide:?}, {deg} degrees off: {:?}",
                counts(&c)
            );
        }
    }
}

fn face(b: &mut Brep, kind: &str, axis: Option<V>, triangles: &[[V; 3]]) -> usize {
    let id = b.faces.len();
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    for [p, q, r] in triangles {
        let m = cross(sub(*q, *p), sub(*r, *p));
        area += len(m) / 2.0;
        sum = [sum[0] + m[0], sum[1] + m[1], sum[2] + m[2]];
        b.volume += dot(*p, cross(*q, *r)) / 6.0;
    }
    // The normals round a full cylinder cancel out: take the one of its first triangle.
    let [p, q, r] = triangles[0];
    let first = cross(sub(q, p), sub(r, p));
    b.faces.push(Face {
        id,
        kind: kind.into(),
        area,
        normal: unit(if axis.is_some() { first } else { sum }),
        origin: None,
        axis,
        radius: None,
        concave: None,
        tolerance: 1e-7,
        vertices: triangles.iter().flatten().copied().collect(),
        triangles: (0..triangles.len())
            .map(|i| [3 * i, 3 * i + 1, 3 * i + 2])
            .collect(),
    });
    id
}

/// The band from the closed line `low` to `high`, facing out when both run counter-clockwise.
fn strip(low: &[V], high: &[V]) -> Vec<[V; 3]> {
    (0..low.len())
        .flat_map(|i| {
            let j = (i + 1) % low.len();
            [[low[i], low[j], high[j]], [low[i], high[j], high[i]]]
        })
        .collect()
}

/// A square box with an upright cylinder of radius `r` that leans `deg` from Z in the XZ plane: a
/// bore through the box, or a boss that stands 15 mm over it. The second result is the
/// cylinder's face.
fn box_with(r: f64, deg: f64, bore: bool) -> (Brep, usize) {
    let (sin, cos) = deg.to_radians().sin_cos();
    let axis = [sin, 0.0, cos];
    let angles =
        || (0..AROUND).map(|i| 2.0 * PI * (i as f64 + AROUND as f64 / 8.0) / AROUND as f64);
    // The section of the cylinder at height z, and the outline of the box there.
    let ring = |z: f64| -> Vec<V> {
        angles()
            .map(|a| {
                let t = (z + r * a.cos() * sin) / cos;
                [r * a.cos() * cos + t * sin, r * a.sin(), z]
            })
            .collect()
    };
    let square = |z: f64| -> Vec<V> {
        angles()
            .map(|a| {
                let k = HALF / a.cos().abs().max(a.sin().abs());
                [k * a.cos(), k * a.sin(), z]
            })
            .collect()
    };
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    // The points start at a corner of the box, so each quarter of the band is one side.
    for side in strip(&square(0.0), &square(TOP)).chunks(AROUND / 2) {
        face(&mut b, "plane", None, side);
    }
    face(&mut b, "plane", None, &strip(&square(TOP), &ring(TOP)));
    let id = if bore {
        face(&mut b, "plane", None, &strip(&ring(0.0), &square(0.0)));
        face(
            &mut b,
            "cylinder",
            Some(axis),
            &strip(&ring(TOP), &ring(0.0)),
        )
    } else {
        let fan = |line: Vec<V>, c: V, up: bool| -> Vec<[V; 3]> {
            (0..AROUND)
                .map(|i| (line[i], line[(i + 1) % AROUND]))
                .map(|(p, q)| if up { [c, p, q] } else { [c, q, p] })
                .collect()
        };
        let end = TOP + 15.0;
        let middle = [end * sin / cos, 0.0, end];
        face(&mut b, "plane", None, &fan(square(0.0), [0.0; 3], false));
        face(&mut b, "plane", None, &fan(ring(end), middle, true));
        face(
            &mut b,
            "cylinder",
            Some(axis),
            &strip(&ring(TOP), &ring(end)),
        )
    };
    let post = PI * r * r / cos * if bore { -TOP } else { 15.0 };
    let volume = 4.0 * HALF * HALF * TOP + post;
    assert!((b.volume / volume - 1.0).abs() < 1e-3, "{}", b.volume);
    (b, id)
}

/// Upright they leave the mold; at 1 degree the cylinder itself is reported as the undercut.
#[test]
fn a_bore_and_a_boss_that_lean_from_the_pull_are_undercuts() {
    for (name, r, bore) in [("bore", 3.0, true), ("boss", 5.0, false)] {
        for deg in [0.0, 1.0] {
            let (b, id) = box_with(r, deg, bore);
            let s = Settings {
                material: "pp".to_string(),
                ..Settings::default()
            };
            let c = check(name, &b, &s).expect("check");
            assert_eq!(n(&c, "MOLD-STRIP"), 0, "{name}, {deg} degrees");
            let held: Vec<usize> = c
                .marks
                .iter()
                .filter(|m| m.rule_id == "MOLD-UNDERCUT")
                .flat_map(|m| m.faces.iter().copied())
                .collect();
            let expected = if deg == 0.0 { vec![] } else { vec![id] };
            assert_eq!(held, expected, "{name}, {deg} degrees");
        }
    }
}
