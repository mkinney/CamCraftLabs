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

/// A flat wall 20 mm long from `at` along `to`, over the whole depth.
fn wall(id: usize, normal: V, at: [f64; 2], to: [f64; 2]) -> Face {
    let end = [at[0] + 20.0 * to[0], at[1] + 20.0 * to[1]];
    let corners = vec![
        [at[0], at[1], 0.0],
        [end[0], end[1], 0.0],
        [end[0], end[1], DEPTH],
        [at[0], at[1], DEPTH],
    ];
    face(id, "plane", normal, 20.0 * DEPTH, corners)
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

/// A 6 mm slot with a full round end, of one face or of two quarters.
#[test]
fn a_full_round_slot_end_asks_for_a_wider_slot() {
    let whole = (0.0, DEPTH);
    for angles in [vec![PI], vec![FRAC_PI_2, FRAC_PI_2]] {
        let mut faces = vec![
            wall(0, [0.0, -1.0, 0.0], [0.0, R], [1.0, 0.0]),
            wall(1, [0.0, 1.0, 0.0], [0.0, -R], [1.0, 0.0]),
        ];
        faces.extend(
            angles
                .iter()
                .enumerate()
                .map(|(i, a)| arc(2 + i, *a, whole)),
        );
        let last = faces.len() - 1;
        let brep = Brep {
            volume: 0.0,
            edges: vec![seam(2, 0, [0.0, R], whole), seam(last, 1, [0.0, -R], whole)],
            faces,
        };
        assert_eq!(
            grown(&brep, (2..=last).collect(), 6.0).as_deref(),
            Some("the slot end is a full round, 6.00 mm wide; R6 needs a slot 12.00 mm wide")
        );
    }
}

/// The same square corner at two heights, with a gap between them: two quarter turns on one axis
/// are no half turn, and the walls have room.
#[test]
fn a_corner_at_two_heights_is_still_a_corner() {
    let (low, high) = ((0.0, 4.0), (6.0, DEPTH));
    let (left, front) = ([-R, 0.0], [0.0, -R]);
    let brep = Brep {
        volume: 0.0,
        faces: vec![
            wall(0, [1.0, 0.0, 0.0], left, [0.0, 1.0]),
            wall(1, [0.0, 1.0, 0.0], front, [1.0, 0.0]),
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
