//! The work of [`judge`] on plates with many openings that the tool does not fit into, or only just
//! (triage of CamCraftLabs#1648): it counts the walls and the pairs of paths that are looked at, not
//! seconds, and it does not grow with the other openings of the part.

use super::*;
use crate::brep::{Brep, Face};
use crate::cornergeo;

type Q = [f64; 2];

/// The radius of the tool.
const R: f64 = 3.0;
const HIGH: f64 = 6.0;

/// An opening with `n` flats on a circle of diameter `d`.
fn hole(n: usize, d: f64) -> Vec<Q> {
    let at = |k: usize| (std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
    (0..n)
        .map(|k| [d / 2.0 * at(k).1, d / 2.0 * at(k).0])
        .collect()
}

/// A slot of the width `w` and `long` between its middles, with ends in `n` flats.
fn slot(long: f64, w: f64, n: usize) -> Vec<Q> {
    let half = |side: f64| {
        (0..=n).map(move |k| {
            let (s, c) = (std::f64::consts::PI * (k as f64 / n as f64 - 0.5)).sin_cos();
            [side * (long / 2.0 + w / 2.0 * c), side * w / 2.0 * s]
        })
    };
    half(1.0).chain(half(-1.0)).collect()
}

/// A letter C with a stroke of the width `w` round a circle of radius `r`, in `n` flats.
fn letter(r: f64, w: f64, n: usize) -> Vec<Q> {
    let at = |r: f64, k: usize| {
        let (s, c) = (0.7 + 4.9 * k as f64 / n as f64).sin_cos();
        [r * c, r * s]
    };
    let outer = (0..=n).map(|k| at(r + w / 2.0, k));
    outer
        .chain((0..=n).rev().map(|k| at(r - w / 2.0, k)))
        .collect()
}

/// The walls of `nx` by `ny` openings, `step` apart, in one body. Those in the middle come first.
fn plate(one: &[Q], [nx, ny]: [i32; 2], step: Q) -> Brep {
    let mut middles: Vec<[i32; 2]> = (0..nx)
        .flat_map(|i| (0..ny).map(move |j| [i - nx / 2, j - ny / 2]))
        .collect();
    middles.sort_by_key(|[i, j]| i * i + j * j);
    let (mut faces, mut edges) = (Vec::new(), Vec::new());
    let n = one.len();
    for (k, m) in middles.iter().enumerate() {
        let at = |i: usize, z: f64| {
            let p = one[i % n];
            let to = |a: usize| p[a] + f64::from(m[a]) * step[a];
            [to(0), to(1), z]
        };
        for i in 0..n {
            let (a, b) = (at(i, 0.0), at(i + 1, 0.0));
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            let id = k * n + i;
            faces.push(Face {
                id,
                kind: "plane".into(),
                area: l * HIGH,
                // The openings run counterclockwise, and their walls look to the inside.
                normal: [(a[1] - b[1]) / l, (b[0] - a[0]) / l, 0.0],
                origin: Some(a),
                axis: None,
                radius: None,
                concave: None,
                tolerance: 0.0,
                vertices: vec![a, b, at(i + 1, HIGH), at(i, HIGH)],
                triangles: vec![[0, 1, 2], [0, 2, 3]],
            });
            edges.push(Edge {
                faces: vec![k * n + (i + n - 1) % n, id],
                line: true,
                a,
                b: at(i, HIGH),
                mid: at(i, HIGH / 2.0),
                normals: None,
            });
        }
    }
    // The top face, which would join the openings to one body, is not here.
    for k in 1..middles.len() {
        edges.push(Edge {
            faces: vec![0, k * n],
            line: false,
            a: [0.0; 3],
            b: [0.0; 3],
            mid: [0.0; 3],
            normals: None,
        });
    }
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

/// The work for the corners of the opening in the middle, when no tool reaches their walls.
fn work(brep: &Brep, corners: usize) -> usize {
    let rooms = Rooms::new(brep);
    for e in &brep.edges[..corners] {
        let walls = cornergeo::walls(brep, e).expect("two walls");
        judge(&rooms, e, &walls, R, || false);
    }
    rooms.work.get()
}

/// The work for one corner stays below `most`, and on a plate with 756 openings it is what it is on
/// one with 189, which fill the reach of the look.
fn bounded(name: &str, one: &[Q], step: Q, most: usize) {
    let few = work(&plate(one, [9, 21], step), one.len()) / one.len();
    let many = work(&plate(one, [18, 42], step), one.len()) / one.len();
    println!("WORK {name}: {few} of 189, {many} of 756");
    assert!(many <= most, "{name}: {many} for one corner");
    assert!(many <= few + few / 10, "{name}: {few} grows to {many}");
}

#[test]
fn holes_that_are_too_small_cost_the_same_on_any_plate() {
    bounded("20 flats", &hole(20, 2.0), [8.0, 8.0], 200);
    bounded("20 flats, close", &hole(20, 2.0), [2.6, 2.6], 2500);
    bounded("hexagon", &hole(6, 3.0), [8.0, 8.0], 100);
    bounded("just too small", &hole(20, 5.9), [8.0, 8.0], 2500);
}

#[test]
fn holes_that_the_tool_just_fits_into_cost_the_same_on_any_plate() {
    bounded("just fits", &hole(20, 6.2), [8.0, 8.0], 2200);
}

#[test]
fn slots_and_letters_cost_the_same_on_any_plate() {
    for w in [2.0, 5.9, 6.2] {
        bounded(
            &format!("slot {w}"),
            &slot(20.0, w, 8),
            [22.0 + w, w + 1.0],
            15_000,
        );
    }
    bounded("letter", &letter(4.5, 1.0, 12), [12.0, 12.0], 500);
    bounded("wide letter", &letter(10.0, 5.9, 12), [28.0, 28.0], 6500);
}
