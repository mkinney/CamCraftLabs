//! The narrowest slot, hole or pocket of the part, which the silicone must run into, beside the
//! gap that the silicone fills (CamCraftLabs#961), on the example parts of CamCraftLabs#970 and
//! on shapes made here for what those do not have.
//! Provenance: our own tests on our own parts (data/mold/examples).

use machinability::brep::{Brep, Face};
use mold::silicone_ask::{SiliconeAsk, Typed};
use mold::silicone_check::PROCESS;
use mold::silicone_gaps::narrowest_gap;
use mold::{Check, Settings};
use std::path::PathBuf;

type P = [f64; 3];

fn example(name: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/examples")
        .join(format!("{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a brep")
}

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

/// A closed box from `lo` to `hi` as six faces. `hollow` turns it inside out: the wall of a void.
fn box_faces(lo: P, hi: P, first_id: usize, hollow: bool) -> Vec<Face> {
    let c = |x: usize, y: usize, z: usize| [[lo, hi][x][0], [lo, hi][y][1], [lo, hi][z][2]];
    let sides: [(P, [P; 4]); 6] = [
        (
            [0.0, 0.0, -1.0],
            [c(0, 0, 0), c(0, 1, 0), c(1, 1, 0), c(1, 0, 0)],
        ),
        (
            [0.0, 0.0, 1.0],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        ),
        (
            [0.0, -1.0, 0.0],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
        ),
        (
            [0.0, 1.0, 0.0],
            [c(0, 1, 0), c(0, 1, 1), c(1, 1, 1), c(1, 1, 0)],
        ),
        (
            [-1.0, 0.0, 0.0],
            [c(0, 0, 0), c(0, 0, 1), c(0, 1, 1), c(0, 1, 0)],
        ),
        (
            [1.0, 0.0, 0.0],
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
        ),
    ];
    let side = |(i, (n, q)): (usize, &(P, [P; 4]))| match hollow {
        false => quad(first_id + i, *n, *q),
        true => quad(first_id + i, n.map(|x| -x), [q[3], q[2], q[1], q[0]]),
    };
    sides.iter().enumerate().map(side).collect()
}

fn part(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

fn check(name: &str, pull: P, ask: SiliconeAsk) -> Check {
    let s = Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull,
        silicone: ask,
        ..Settings::default()
    };
    mold::check(name, &example(name), &s).expect("a check")
}

fn text(c: &Check) -> String {
    c.silicone.as_ref().expect("facts").lines.join("\n")
}

const DOWN: P = [0.0, 0.0, -1.0];

/// The pocket of the block is 15 mm wide, the groove of the ring 8 mm, the side hole of the
/// housing 8 mm across and the bolt holes of the flange 5.5 mm. A round hole is measured across
/// its facets, so a little under its diameter, and is known to be round.
#[test]
fn the_narrowest_space_is_the_pocket_the_groove_or_the_hole() {
    for (name, mm, round, face) in [
        ("blind-pocket", 15.0, false, 7),
        ("grooved-ring", 8.0, false, 3),
        ("housing-side-hole", 8.0, true, 15),
        ("flanged-pipe", 5.5, true, 15),
    ] {
        let gap = narrowest_gap(&example(name), 1.0, None).expect("a gap");
        assert!((gap.mm - mm).abs() < 0.05, "{name}: {}", gap.mm);
        assert_eq!(gap.round, round, "{name}");
        assert!(gap.faces.contains(&face), "{name}: {:?}", gap.faces);
    }
}

/// A shape whose faces look at no other face of it has no such space, and a spacing that is no
/// length gives none.
#[test]
fn a_part_without_a_slot_a_hole_or_a_pocket_has_none() {
    for name in ["bottle-shape", "float"] {
        assert!(narrowest_gap(&example(name), 1.0, None).is_none(), "{name}");
    }
    assert!(narrowest_gap(&example("blind-pocket"), 0.0, None).is_none());
    let c = check("bottle-shape", DOWN, SiliconeAsk::default());
    assert!(c.silicone.as_ref().expect("facts").narrow_gap.is_none());
    assert!(!text(&c).contains("slot, hole or pocket"));
}

/// A narrow space is found where each face mostly looks at nothing: 0.3 mm between two bodies,
/// and 0.4 mm under a small block over a large plate, with the faces on both sides.
#[test]
fn a_small_place_on_a_large_face_is_found() {
    let mut two = box_faces([0.0; 3], [20.0; 3], 0, false);
    two.extend(box_faces([20.3, 0.0, 0.0], [40.3, 20.0, 20.0], 6, false));
    let gap = narrowest_gap(&part(two), 1.0, None).expect("a gap");
    assert!((gap.mm - 0.3).abs() < 1e-6, "{}", gap.mm);
    assert_eq!(gap.faces, [5, 10]);
    let mut plate = box_faces([0.0; 3], [60.0, 60.0, 5.0], 0, false);
    plate.extend(box_faces([20.0, 20.0, 5.4], [25.0, 25.0, 10.0], 6, false));
    let gap = narrowest_gap(&part(plate), 1.0, None).expect("a gap");
    assert!((gap.mm - 0.4).abs() < 1e-6, "{}", gap.mm);
    assert_eq!(gap.faces, [1, 6]);
}

/// A slot that is 0.2 mm wide at its bottom and 4 mm at its top, 10 mm higher, is given near its
/// narrow end: under 1 mm, not the 2.1 mm of its middle.
#[test]
fn a_slot_that_tapers_is_given_near_its_narrow_end() {
    let straight = [
        [0.0; 3],
        [0.0, 20.0, 0.0],
        [0.0, 20.0, 10.0],
        [0.0, 0.0, 10.0],
    ];
    let sloped = [
        [0.2, 0.0, 0.0],
        [4.0, 0.0, 10.0],
        [4.0, 20.0, 10.0],
        [0.2, 20.0, 0.0],
    ];
    let slot = vec![
        quad(0, [1.0, 0.0, 0.0], straight),
        quad(1, [-1.0, 0.0, 0.0], sloped),
    ];
    let gap = narrowest_gap(&part(slot.clone()), 1.0, None).expect("a gap");
    assert!(gap.mm > 0.2 && gap.mm < 1.0, "{}", gap.mm);
    // On a large part, where one place covers the whole slot, it is still the narrow end.
    let mut large = box_faces([0.0, 0.0, -40.0], [300.0, 300.0, -20.0], 2, false);
    large.extend(slot);
    let gap = narrowest_gap(&part(large), 1.0, None).expect("a gap");
    assert!(gap.mm > 0.2 && gap.mm < 1.0, "{}", gap.mm);
}

/// No silicone gets into a closed void, so its 2 mm are no space to fill; and none gets into the
/// pocket that the board closes, so with the pocket down on the board the part has no such space,
/// while with the pocket up it has its 15 mm.
#[test]
fn a_space_that_no_silicone_reaches_is_left_out() {
    let mut void = box_faces([0.0; 3], [30.0; 3], 0, false);
    void.extend(box_faces([14.0, 10.0, 10.0], [16.0, 20.0, 20.0], 6, true));
    assert!(narrowest_gap(&part(void), 1.0, None).is_none());
    let up = [0.0, 0.0, 1.0];
    let on_board = check("blind-pocket", up, SiliconeAsk::default());
    let facts = on_board.silicone.as_ref().expect("facts");
    assert!(facts.board_cm3 > 3.0 && facts.narrow_gap.is_none());
    let lines = text(&on_board);
    assert!(lines.contains("The board closes") && !lines.contains("slot, hole or pocket"));
    let turned = check("blind-pocket", DOWN, SiliconeAsk::default());
    let gap = turned.silicone.as_ref().expect("facts").narrow_gap.clone();
    assert!((gap.expect("a gap").mm - 15.0).abs() < 0.05);
}

/// The wall of an upright tube of radius `r` as one cylinder face of 48 flats, from z 0 to `h`:
/// the wall of a hole when `hole`, with the material outside, or else the skin of a pin.
fn tube(id: usize, r: f64, h: f64, hole: bool) -> Face {
    let n = 48;
    let ring = |z: f64| {
        (0..n).map(move |i| {
            let a = std::f64::consts::TAU * i as f64 / n as f64;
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
        vertices: ring(0.0).chain(ring(h)).collect(),
        triangles: (0..n).flat_map(flat).collect(),
        ..quad(id, [0.0; 3], [[0.0; 3]; 4])
    }
}

/// A hole is round when its rays run across the inside of a cylinder. The ring between a pin and
/// its bore is as wide as a slot and fills like one, though its outer wall is such an inside.
#[test]
fn a_ring_round_a_pin_is_a_slot_and_no_round_hole() {
    let hole = narrowest_gap(&part(vec![tube(0, 3.0, 10.0, true)]), 1.0, None).expect("a gap");
    assert!(hole.round && (hole.mm - 6.0).abs() < 0.1, "{}", hole.mm);
    for (pin, bore) in [(5.0, 6.0), (10.0, 10.5), (5.0, 7.0)] {
        let ring = vec![tube(0, bore, 10.0, true), tube(1, pin, 10.0, false)];
        let gap = narrowest_gap(&part(ring), 1.0, None).expect("a gap");
        assert!(!gap.round, "{pin} in {bore}");
        assert!((gap.mm - (bore - pin)).abs() < 0.1, "{}", gap.mm);
        assert_eq!(gap.faces, [0, 1]);
    }
}

/// A void is left out too when the part was read as one surface, and so is a loose piece that
/// lies in the void: nothing of it can be reached.
#[test]
fn a_void_of_a_part_read_as_one_surface_is_left_out() {
    let mut faces = box_faces([0.0; 3], [30.0; 3], 0, false);
    faces.extend(box_faces([14.0, 10.0, 10.0], [16.0, 20.0, 20.0], 6, true));
    let mut loose = faces.clone();
    for f in &mut faces {
        f.id = 0;
    }
    assert!(narrowest_gap(&part(faces), 1.0, None).is_none());
    loose.extend(box_faces([14.5, 11.0, 11.0], [15.5, 19.0, 19.0], 12, false));
    assert!(narrowest_gap(&part(loose), 1.0, None).is_none());
}

/// On a large part the samples lie several mm apart. A small face is sampled again more finely,
/// so that the half millimetre under a 2 mm block on a 300 mm plate is still found.
#[test]
fn a_small_face_of_a_large_part_is_sampled_more_finely() {
    let mut faces = box_faces([0.0; 3], [300.0, 300.0, 20.0], 0, false);
    faces.extend(box_faces(
        [150.0, 150.0, 20.5],
        [152.0, 152.0, 22.5],
        6,
        false,
    ));
    let gap = narrowest_gap(&part(faces), 1.0, None).expect("a gap");
    assert!((gap.mm - 0.5).abs() < 0.01, "{}", gap.mm);
    assert_eq!(gap.faces, [1, 6]);
}

/// Upright fins 300 mm long over a large plate, `gaps` mm apart, each 1 mm thick.
fn comb(gaps: &[f64]) -> Vec<Face> {
    let mut faces = box_faces([0.0, 0.0, -30.0], [300.0, 300.0, -10.0], 0, false);
    let mut x = 100.0;
    for (i, gap) in [0.0].iter().chain(gaps).enumerate() {
        x += gap;
        faces.extend(box_faces(
            [x, 0.0, 0.0],
            [x + 1.0, 300.0, 10.0],
            6 * (i + 1),
            false,
        ));
        x += 1.0;
    }
    faces
}

/// On a large part one place reaches over several slots. The narrow slot between wider ones is
/// still the answer: its own rays agree, and the many rays of the wide slots do not outvote them.
#[test]
fn a_narrow_slot_between_wider_ones_is_not_outvoted() {
    let gap = narrowest_gap(&part(comb(&[4.0, 4.0, 0.1, 4.0, 4.0])), 1.0, None).expect("a gap");
    assert!((gap.mm - 0.1).abs() < 0.001, "{}", gap.mm);
    // The right side of the third fin and the left side of the fourth.
    assert_eq!(gap.faces, [23, 28]);
    let even = narrowest_gap(&part(comb(&[4.0; 5])), 1.0, None).expect("a gap");
    assert!((even.mm - 4.0).abs() < 0.001, "{}", even.mm);
}

/// With a space that the board closes, only what lies under the part is left out: the 2 mm
/// between the legs under the slab. The 3 mm slot beside it is open at the top, and is kept.
#[test]
fn a_slot_that_is_open_at_the_top_is_kept_beside_a_space_that_the_board_closes() {
    let mut faces = box_faces([0.0, 0.0, 10.0], [40.0, 40.0, 15.0], 0, false);
    faces.extend(box_faces([0.0; 3], [5.0, 40.0, 10.0], 6, false));
    faces.extend(box_faces([7.0, 0.0, 0.0], [12.0, 40.0, 10.0], 12, false));
    faces.extend(box_faces([60.0, 0.0, 0.0], [65.0, 40.0, 15.0], 18, false));
    faces.extend(box_faces([68.0, 0.0, 0.0], [73.0, 40.0, 15.0], 24, false));
    let table = part(faces);
    let free = narrowest_gap(&table, 1.0, None).expect("a gap");
    assert!((free.mm - 2.0).abs() < 0.001, "{}", free.mm);
    let on_board = narrowest_gap(&table, 1.0, Some([0.0, 0.0, 1.0])).expect("a gap");
    assert!((on_board.mm - 3.0).abs() < 0.001, "{}", on_board.mm);
    assert_eq!(on_board.faces, [23, 28]);
}

/// A part that was read as one surface has one face for everything: the groove of the ring is
/// still found, at that face.
#[test]
fn a_part_read_as_one_surface_is_measured_too() {
    let mut ring = example("grooved-ring");
    for f in &mut ring.faces {
        f.id = 0;
    }
    let gap = narrowest_gap(&ring, 1.0, None).expect("a gap");
    assert!((gap.mm - 8.0).abs() < 0.05, "{}", gap.mm);
    assert_eq!(gap.faces, [0]);
}

/// The line sets the space beside the gap that the silicone fills: wider for Mold Star 30 in a
/// 15 mm pocket; not known without the silicone's values or with filler in it; and narrower for a
/// silicone as thick as paste with a pot life of one minute.
#[test]
fn the_space_is_set_beside_the_gap_that_the_silicone_fills() {
    let known = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        ..SiliconeAsk::default()
    };
    let lines = text(&check("blind-pocket", DOWN, known.clone()));
    assert!(
        lines.contains("on the part is about 15.00 mm wide, at F7, F9: wider than the 0.27 mm"),
        "{lines}"
    );
    for plain in [
        SiliconeAsk::default(),
        SiliconeAsk {
            silicone_filled: true,
            ..known.clone()
        },
    ] {
        let lines = text(&check("blind-pocket", DOWN, plain));
        assert!(
            lines.contains("is about 15.00 mm wide, at F7, F9. The silicone must run into it."),
            "{lines}"
        );
    }
    let paste = SiliconeAsk {
        typed: Typed {
            viscosity_cp: Some(5.0e9),
            pot_life_min: Some(1.0),
            density_g_cm3: Some(1.1),
            ..Typed::default()
        },
        ..SiliconeAsk::default()
    };
    let lines = text(&check("blind-pocket", DOWN, paste));
    assert!(lines.contains("so this one may not fill"), "{lines}");
}

/// A round hole fills like a narrower gap between plates: the bolt holes of the flange are held
/// against 1.63 times the gap that the same silicone fills in the pocket of the block.
#[test]
fn a_round_hole_is_held_against_a_wider_gap() {
    let known = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        ..SiliconeAsk::default()
    };
    let c = check("flanged-pipe", DOWN, known);
    let facts = c.silicone.as_ref().expect("facts");
    assert!(facts.narrow_gap.as_ref().expect("a gap").round);
    let plates = facts.silicone.gap_under_mm.expect("a gap that fills");
    let want = format!("wider than the {:.2} mm", plates * (32.0_f64 / 12.0).sqrt());
    let lines = text(&c);
    assert!(lines.contains(&want), "no {want:?} in {lines}");
    assert!(lines.contains("This is an estimate. It is a round hole."));
}
