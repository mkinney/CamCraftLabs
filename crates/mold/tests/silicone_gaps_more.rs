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
/// of one flat, from z 0 to 10: the wall of a hole when `hole`, or else the skin of a pin.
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
/// its own, which leaves slivers of some hundredths of a millimetre between them, or in the same
/// places, so that a ray of the bore runs through the pin. Neither is a space to fill: the real
/// narrowest space, the 2 mm slot, is given. So it is with a press fit, a pin a little larger
/// than its bore.
#[test]
fn a_pin_that_touches_its_bore_leaves_no_gap() {
    let meshes = [(48, 0.5), (36, 0.0), (64, 0.3), (48, 0.0)];
    for (pin, (flats, turn), bore_first) in meshes.into_iter().flat_map(|m| {
        [
            (5.0, m, true),
            (5.0, m, false),
            (5.002, m, true),
            (5.005, m, true),
        ]
    }) {
        let (bore, pin_id) = if bore_first { (0, 1) } else { (1, 0) };
        let mut faces = vec![
            tube(bore, 5.0, 48, 0.0, true),
            tube(pin_id, pin, flats, turn, false),
        ];
        faces.sort_by_key(|f| f.id);
        let found = narrowest_gap(&part(faces.clone()), 0.5, None);
        assert!(found.is_none(), "{pin} with {flats} flats: {found:?}");
        faces.extend(slot(2, 2.0));
        let gap = narrowest_gap(&part(faces), 0.5, None).expect("the slot");
        assert!((gap.mm - 2.0).abs() < 1e-6, "{flats} flats: {}", gap.mm);
        assert_eq!(gap.faces, [2, 3]);
    }
}

/// A pin that is smaller than its bore leaves a ring, and the ring is as wide as the two radii
/// say, also when it is thinner than the flats of the meshes are high: 0.2 mm, and the 0.01 mm
/// of a sliding fit, which the rays between the flats would give as a tenth of that.
#[test]
fn a_ring_is_as_wide_as_the_radii_say() {
    for (pin, turn) in [(4.8, 0.5), (4.99, 0.5), (4.99, 0.0), (4.998, 0.3)] {
        let ring = vec![tube(0, 5.0, 48, 0.0, true), tube(1, pin, 48, turn, false)];
        let gap = narrowest_gap(&part(ring), 0.5, None).expect("the ring");
        assert!((gap.mm - (5.0 - pin)).abs() < 1e-9, "{pin}: {}", gap.mm);
        assert!(!gap.round);
    }
}

/// An arc of `flats` flats over 120 degrees of radius 50 about the axis through (0, `y`), from
/// z 0 to 10: the inside of a curved slot when `hole`, or else its outside.
fn arc(id: usize, y: f64, flats: usize, hole: bool) -> Face {
    let n = flats + 1;
    let ring = |z: f64| {
        (0..n).map(move |i| {
            let a = (30.0 + 120.0 * i as f64 / flats as f64).to_radians();
            [50.0 * a.cos(), y + 50.0 * a.sin(), z]
        })
    };
    let flat = |i: usize| {
        let (b0, b1, t0, t1) = (i, i + 1, n + i, n + i + 1);
        match hole {
            false => [[b0, b1, t1], [b0, t1, t0]],
            true => [[b0, t1, b1], [b0, t0, t1]],
        }
    };
    Face {
        kind: "cylinder".into(),
        radius: Some(50.0),
        concave: Some(hole),
        axis: Some([0.0, 0.0, 1.0]),
        origin: Some([0.0, y, 0.0]),
        vertices: ring(0.0).chain(ring(10.0)).collect(),
        triangles: (0..flats).flat_map(flat).collect(),
        ..quad(id, [0.0; 3], [[0.0; 3]; 4])
    }
}

/// Two round faces of one radius that curve opposite ways are a joint only on one axis. A curved
/// slot, made by moving an arc sideways, is a real space though it is narrower than the flats of
/// its coarse mesh are high, and it is given; and a thin curved wall with such a skin on each
/// side does not hide the wide slot in front of it.
#[test]
fn round_faces_on_other_axes_are_no_joint() {
    for (flats, wide) in [(12, 0.3), (8, 0.8), (6, 1.5)] {
        let slot = vec![arc(0, 0.0, flats, true), arc(1, 0.0, flats, false)];
        assert!(narrowest_gap(&part(slot), 1.0, None).is_none(), "one axis");
        let slot = vec![arc(0, 0.0, flats, true), arc(1, -wide, flats, false)];
        let gap = narrowest_gap(&part(slot), 1.0, None).expect("a curved slot");
        assert!(gap.mm > 0.0 && gap.mm < wide, "{flats} flats: {}", gap.mm);
    }
    // Two walls, each 0.5 mm thick, and 4 mm between them.
    let walls = vec![
        arc(0, 0.0, 8, true),
        arc(1, 0.5, 8, false),
        arc(2, 4.5, 8, true),
        arc(3, 5.0, 8, false),
    ];
    for spacing in [0.5, 2.0] {
        let gap = narrowest_gap(&part(walls.clone()), spacing, None).expect("the slot");
        assert!(gap.mm > 2.0 && gap.mm < 4.0, "{spacing}: {}", gap.mm);
    }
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
