//! More of the narrowest space of the part (CamCraftLabs#961): the points that the second review
//! of the gap search left in CamCraftLabs#1693, on shapes made here.
//! Provenance: our own tests on our own shapes.

use machinability::brep::{Brep, Face};
use mold::silicone_gaps::narrowest_gap;

type P = [f64; 3];

fn quad(id: usize, normal: P, q: [P; 4]) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: Some(q[0]),
        axis: None,
        radius: None,
        concave: None,
        vertices: q.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

fn part(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// The wall of an upright tube of radius `r` as one cylinder face of `n` flats, turned by `turn`
/// of one flat, from z 0 to `h`: the wall of a hole when `hole`, or else the skin of a pin.
fn tube(id: usize, r: f64, n: usize, turn: f64, hole: bool) -> Face {
    let ring = |z: f64| {
        (0..n).map(move |i| {
            let a = std::f64::consts::TAU * (i as f64 + turn) / n as f64;
            [r * a.cos(), r * a.sin(), z]
        })
    };
    let flat = |i: usize| {
        let (b0, b1, t0, t1) = (i, (i + 1) % n, n + i, n + (i + 1) % n);
        match hole {
            false => [[b0, b1, t1], [b0, t1, t0]],
            true => [[b0, t1, b1], [b0, t0, t1]],
        }
    };
    Face {
        kind: "cylinder".into(),
        radius: Some(r),
        concave: Some(hole),
        axis: Some([0.0, 0.0, 1.0]),
        vertices: ring(0.0).chain(ring(10.0)).collect(),
        triangles: (0..n).flat_map(flat).collect(),
        ..quad(id, [0.0; 3], [[0.0; 3]; 4])
    }
}

/// A slot between two upright walls, `wide` mm apart, beside the tubes.
fn slot(first_id: usize, wide: f64) -> Vec<Face> {
    let wall = |x: f64, back: bool| {
        let q = [
            [x, 20.0, 0.0],
            [x, 40.0, 0.0],
            [x, 40.0, 10.0],
            [x, 20.0, 10.0],
        ];
        match back {
            true => [q[0], q[3], q[2], q[1]],
            false => q,
        }
    };
    vec![
        quad(first_id, [1.0, 0.0, 0.0], wall(0.0, false)),
        quad(first_id + 1, [-1.0, 0.0, 0.0], wall(wide, true)),
    ]
}

/// A pin that fits its bore exactly has the flats of its mesh in other places than the bore has
/// its own, which leaves slivers of some hundredths of a millimetre between them. They are no
/// space to fill: the real narrowest space, the 2 mm slot, is given. A pin that is 0.2 mm smaller
/// than its bore leaves a real ring, and that is still found.
#[test]
fn a_pin_that_touches_its_bore_leaves_no_gap() {
    for (flats, turn) in [(48, 0.5), (36, 0.0), (64, 0.3)] {
        let mut faces = vec![
            tube(0, 5.0, 48, 0.0, true),
            tube(1, 5.0, flats, turn, false),
        ];
        assert!(
            narrowest_gap(&part(faces.clone()), 0.5, None).is_none(),
            "{flats} flats"
        );
        faces.extend(slot(2, 2.0));
        let gap = narrowest_gap(&part(faces), 0.5, None).expect("the slot");
        assert!((gap.mm - 2.0).abs() < 1e-6, "{flats} flats: {}", gap.mm);
        assert_eq!(gap.faces, [2, 3]);
    }
    let ring = vec![tube(0, 5.0, 48, 0.0, true), tube(1, 4.8, 48, 0.5, false)];
    let gap = narrowest_gap(&part(ring), 0.5, None).expect("the ring");
    assert!(gap.mm > 0.1 && gap.mm < 0.3, "{}", gap.mm);
}

/// A long slot that tapers steeply, from 0.2 mm at its bottom to 4 mm at its top, 10 mm higher,
/// on a part of 300 mm: its walls are too large for the finer samples.
#[test]
fn a_long_slot_that_tapers_on_a_large_part() {
    let long = 300.0;
    let straight = [
        [0.0; 3],
        [0.0, long, 0.0],
        [0.0, long, 10.0],
        [0.0, 0.0, 10.0],
    ];
    let sloped = [
        [0.2, 0.0, 0.0],
        [4.0, 0.0, 10.0],
        [4.0, long, 10.0],
        [0.2, long, 0.0],
    ];
    let mut faces = vec![
        quad(0, [1.0, 0.0, 0.0], straight),
        quad(1, [-1.0, 0.0, 0.0], sloped),
    ];
    for (id, z) in [(2, -40.0), (3, -20.0)] {
        let q = [
            [0.0, 0.0, z],
            [300.0, 0.0, z],
            [300.0, 300.0, z],
            [0.0, 300.0, z],
        ];
        let (n, q) = match id {
            2 => ([0.0, 0.0, -1.0], [q[0], q[3], q[2], q[1]]),
            _ => ([0.0, 0.0, 1.0], q),
        };
        faces.push(quad(id, n, q));
    }
    let gap = narrowest_gap(&part(faces), 1.0, None).expect("a gap");
    assert!(gap.mm > 0.2 && gap.mm < 1.0, "{}", gap.mm);
}
