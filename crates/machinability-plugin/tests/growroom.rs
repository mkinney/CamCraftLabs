//! A small radius beside an arc of half a turn or more (CamCraftLabs#1397): the tangent rule gave a
//! wall width of about 10^16 mm there. The full round end of a slot asks for a wider slot, another
//! such arc for a wider cut, and a corner in two legs of a part is still a corner.
//! Provenance: our own tests on our own parts.

use machinability::Settings;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::V;
use machinability::holefix::Round;
use machinability_plugin::growroom::blocked;
use machinability_plugin::steps::Step;
use std::f64::consts::{FRAC_PI_2, PI};

const R: f64 = 3.0;
const DEPTH: f64 = 10.0;

fn face(id: usize, kind: &str, normal: V, area: f64, vertices: Vec<V>) -> Face {
    Face {
        id,
        kind: kind.into(),
        area,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles: vec![],
    }
}

/// An inside round of [`R`] about the Z axis that turns by `angle`, from `z.0` to `z.1`.
fn arc(id: usize, angle: f64, z: (f64, f64)) -> Face {
    let ends = vec![[-R, 0.0, z.0], [-R, 0.0, z.1]];
    Face {
        origin: Some([0.0; 3]),
        axis: Some([0.0, 0.0, 1.0]),
        radius: Some(R),
        concave: Some(true),
        ..face(
            id,
            "cylinder",
            [1.0, 0.0, 0.0],
            angle * R * (z.1 - z.0),
            ends,
        )
    }
}

/// A flat wall 20 mm long from `at` along `to`, from Z 0 to `depth`.
fn wall(id: usize, normal: V, at: [f64; 2], to: [f64; 2], depth: f64) -> Face {
    let end = [at[0] + 20.0 * to[0], at[1] + 20.0 * to[1]];
    let corners = vec![
        [at[0], at[1], 0.0],
        [end[0], end[1], 0.0],
        [end[0], end[1], depth],
        [at[0], at[1], depth],
    ];
    face(id, "plane", normal, 20.0 * depth, corners)
}

/// The line along Z where the round `f` meets the wall `w`.
fn seam(f: usize, w: usize, at: [f64; 2], z: (f64, f64)) -> Edge {
    Edge {
        faces: vec![f, w],
        line: true,
        a: [at[0], at[1], z.0],
        b: [at[0], at[1], z.1],
        mid: [at[0], at[1], (z.0 + z.1) / 2.0],
        normals: None,
    }
}

fn grown(brep: &Brep, faces: Vec<usize>, new_radius: f64) -> Option<String> {
    let round = Round {
        number: 1,
        radius: R,
        new_radius,
        faces,
        points: vec![],
        at: [0.0; 3],
        added: 0.0,
        added_most: 0.0,
    };
    blocked(brep, &round)
}

/// An inside round of [`R`] about the Z axis from the angle `from` to `to`, with triangles as a
/// reader makes them; `floor` and `top` give its lower and upper end at a point of the circle.
fn meshed(
    id: usize,
    (from, to): (f64, f64),
    floor: impl Fn([f64; 2]) -> f64,
    top: impl Fn([f64; 2]) -> f64,
) -> Face {
    const STEPS: usize = 24;
    let (mut vertices, mut triangles, mut area) = (vec![], vec![], 0.0);
    let step = (to - from) / STEPS as f64;
    let mut last = None;
    for i in 0..=STEPS {
        let angle = from + step * i as f64;
        let at = [R * angle.cos(), R * angle.sin()];
        let (low, high) = (floor(at), top(at));
        vertices.extend([[at[0], at[1], low], [at[0], at[1], high]]);
        if let Some(before) = last.replace(high - low) {
            area += R * step * (before + high - low) / 2.0;
            let k = 2 * i;
            triangles.extend([[k - 2, k, k - 1], [k - 1, k, k + 1]]);
        }
    }
    Face {
        area,
        vertices,
        triangles,
        ..arc(id, to - from, (0.0, 1.0))
    }
}

/// A 6 mm slot, `depth` deep, whose end is made of `arcs`: the turn of each and its place along Z.
fn slot(arcs: &[(f64, (f64, f64))], depth: f64) -> Option<String> {
    let round = |(i, (angle, z)): (usize, &(f64, (f64, f64)))| arc(2 + i, *angle, *z);
    slot_of(arcs.iter().enumerate().map(round).collect(), depth)
}

/// The same slot with the faces `end`, numbered from 2, as its end.
fn slot_of(end: Vec<Face>, depth: f64) -> Option<String> {
    let mut faces = vec![
        wall(0, [0.0, -1.0, 0.0], [0.0, R], [1.0, 0.0], depth),
        wall(1, [0.0, 1.0, 0.0], [0.0, -R], [1.0, 0.0], depth),
    ];
    faces.extend(end);
    let last = faces.len() - 1;
    let brep = Brep {
        volume: 0.0,
        edges: vec![
            seam(2, 0, [0.0, R], (0.0, depth)),
            seam(last, 1, [0.0, -R], (0.0, depth)),
        ],
        faces,
    };
    grown(&brep, (2..=last).collect(), 6.0)
}

/// A slot with a full round end, of one face or of two quarters, however shallow it is, and with
/// quarters that are beside each other over a short piece only.
#[test]
fn a_full_round_slot_end_asks_for_a_wider_slot() {
    let wider = "the slot end is a full round, 6.00 mm wide; R6 needs a slot 12.00 mm wide";
    for depth in [DEPTH, 0.001, 0.0005] {
        let whole = (0.0, depth);
        for arcs in [vec![(PI, whole)], vec![(FRAC_PI_2, whole); 2]] {
            assert_eq!(slot(&arcs, depth).as_deref(), Some(wider), "{depth}");
        }
    }
    let short = [(FRAC_PI_2, (0.0, 6.0)), (FRAC_PI_2, (5.9995, DEPTH))];
    assert_eq!(slot(&short, DEPTH).as_deref(), Some(wider));
}

/// The same square corner at two heights, with a gap between them or end to end: two quarter turns
/// on one axis are no half turn, and the walls have room.
#[test]
fn a_corner_at_two_heights_is_still_a_corner() {
    let (left, front) = ([-R, 0.0], [0.0, -R]);
    let heights = [
        ((0.0, 4.0), (6.0, DEPTH)),
        ((0.0, 5.0), (5.0, DEPTH)),
        // The ends of two faces that meet differ by rounding.
        ((0.0, 5.0 + 1e-9), (5.0, DEPTH)),
    ];
    for (low, high) in heights {
        let brep = Brep {
            volume: 0.0,
            faces: vec![
                wall(0, [1.0, 0.0, 0.0], left, [0.0, 1.0], DEPTH),
                wall(1, [0.0, 1.0, 0.0], front, [1.0, 0.0], DEPTH),
                arc(2, FRAC_PI_2, low),
                arc(3, FRAC_PI_2, high),
            ],
            edges: vec![
                seam(2, 0, left, low),
                seam(2, 1, front, low),
                seam(3, 0, left, high),
                seam(3, 1, front, high),
            ],
        };
        assert_eq!(grown(&brep, vec![2, 3], 6.0), None);
        assert_eq!(
            grown(&brep, vec![2, 3], 30.0).as_deref(),
            Some("its wall is 23.00 mm wide and a fillet of R30 needs 30.00 mm; R23 or less fits")
        );
    }
}

/// A floor or a top that rises across the slot or along it takes nothing from the turn of its round
/// end (CamCraftLabs#1402), of one face or of two quarters.
#[test]
fn a_sloped_floor_or_top_does_not_hide_a_round_slot_end() {
    let wider = "the slot end is a full round, 6.00 mm wide; R6 needs a slot 12.00 mm wide";
    let whole = (FRAC_PI_2, 3.0 * FRAC_PI_2);
    let halves = [(FRAC_PI_2, PI), (PI, 3.0 * FRAC_PI_2)];
    for rise in [0.1, 0.2, 1.0, 2.0, 4.0, 8.0] {
        for along in [0, 1] {
            let slope = |at: [f64; 2]| rise * (at[along] + R) / (2.0 * R);
            let (flat, high) = (|_: [f64; 2]| 0.0, |_: [f64; 2]| DEPTH);
            let low_top = |at: [f64; 2]| DEPTH - slope(at);
            for parts in [&[whole][..], &halves[..]] {
                let end = |top: bool| -> Vec<Face> {
                    let face = |(i, turn): (usize, &(f64, f64))| {
                        if top {
                            meshed(2 + i, *turn, flat, low_top)
                        } else {
                            meshed(2 + i, *turn, slope, high)
                        }
                    };
                    parts.iter().enumerate().map(face).collect()
                };
                for top in [false, true] {
                    let why = slot_of(end(top), DEPTH);
                    assert_eq!(why.as_deref(), Some(wider), "{rise} {along} {top}");
                }
            }
        }
    }
}

/// A square corner takes one radius of each wall, with a sloped floor too, and in two legs whose
/// sloped ends reach past each other along the axis.
#[test]
fn a_sloped_floor_leaves_a_corner_its_room() {
    let (left, front) = ([-R, 0.0], [0.0, -R]);
    let quarter = (PI, 3.0 * FRAC_PI_2);
    let slope = |at: [f64; 2]| (at[1] + R) * 2.0 / R;
    let (flat, high) = (|_: [f64; 2]| 0.0, |_: [f64; 2]| DEPTH);
    let one = vec![meshed(2, quarter, slope, high)];
    let two = vec![
        meshed(2, quarter, flat, |at| 4.0 + slope(at)),
        meshed(3, quarter, |at| 5.0 + slope(at), high),
    ];
    for arcs in [one, two] {
        let ids: Vec<usize> = arcs.iter().map(|f| f.id).collect();
        let whole = (0.0, DEPTH);
        let seams = |&f: &usize| [seam(f, 0, left, whole), seam(f, 1, front, whole)];
        let mut faces = vec![
            wall(0, [1.0, 0.0, 0.0], left, [0.0, 1.0], DEPTH),
            wall(1, [0.0, 1.0, 0.0], front, [1.0, 0.0], DEPTH),
        ];
        faces.extend(arcs);
        let brep = Brep {
            volume: 0.0,
            edges: ids.iter().flat_map(seams).collect(),
            faces,
        };
        assert_eq!(grown(&brep, ids.clone(), 6.0), None);
        assert_eq!(
            grown(&brep, ids, 30.0).as_deref(),
            Some("its wall is 23.00 mm wide and a fillet of R30 needs 30.00 mm; R23 or less fits")
        );
    }
}

/// The step for the small radius of a stored part, with a smallest tool radius of 6 mm.
fn step(part: &str) -> Step {
    let path = format!(
        "{}/../../data/machinability/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = Settings {
        tool_min_radius: 6.0,
        ..Settings::default()
    };
    let rated = machinability_plugin::rate(&text, &s, &["Part".to_string()], &[]).unwrap();
    let list = rated.model.steps.unwrap().list;
    let found = list.into_iter().find(|s| s.rule_id == "MACH-SMALL-RADIUS");
    found.unwrap_or_else(|| panic!("{part}: no small radius"))
}

/// The inside bend of the bracket is the same corner in its two legs: it gets its button.
#[test]
fn a_corner_in_two_legs_gets_its_button() {
    let step = step("other-ways/window_bracket");
    assert_eq!((step.ways.len(), step.blocked), (1, None));
}

/// A hole that lies half over a step, and a relief in a corner, are no slot ends.
#[test]
fn a_hole_at_a_step_and_a_relief_are_no_slot_ends() {
    for part in ["parts/cross_holes", "relief/open_slot-side"] {
        let step = step(part);
        assert_eq!(step.ways, [], "{part}");
        assert_eq!(
            step.blocked.as_deref(),
            Some(
                "No button rounds a corner here: this arc is half a circle or more, not a corner; \
                 R6 needs a cut 12.00 mm wide."
            ),
            "{part}"
        );
    }
}
