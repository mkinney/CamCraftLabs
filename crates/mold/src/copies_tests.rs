//! Unit tests of how a step stands on the copies of a pattern (review of CamCraftLabs#1061).
//! Provenance: our own test part.

use super::*;
use crate::sample::Field;
use machinability::brep::Brep;

#[path = "../tests/support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;

/// Nine pads on a 2 mm wall about the Z axis, 40 degrees apart, the steps up to them repeating
/// `heights`; each pad is the eight faces of a prism, pad `k` the faces `8 k` to `8 k + 7`.
fn nine_pads(heights: [f64; 3]) -> Brep {
    use ribbed_plate::{add_moved, prism, turned};
    let empty = || Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut part = empty();
    for k in 0..9usize {
        let t = 2.0 + heights[k % 3];
        let outline = [
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, t],
            [2.4, t],
            [2.0, 2.0],
            [0.0, 2.0],
        ];
        let mut arm = empty();
        let plate = prism(&outline.map(|p| (p, 0.0)), 10.0);
        add_moved(&mut arm, &plate, [20.0, 0.0, 0.0]);
        add_moved(
            &mut part,
            &turned(&arm, 40.0 * k as f64, 0.0),
            [0.0, 0.0, 0.0],
        );
    }
    part
}

/// The 0.40 mm step of the first pad turned onto the pads of 0.27 mm (under the tolerance of a
/// 2 mm wall, on walls the same within that) and of 0.65 mm (other walls): the copies differ, so
/// the smaller patterns are worth trying, whichever of the two pads the turns meet first. A fit
/// that stopped at the first turn that is not a step said `Under` for one order and `Differs`
/// for the other.
#[test]
fn copies_that_differ_win_over_a_copy_under_the_tolerance_in_any_order() {
    for heights in [[0.40, 0.27, 0.65], [0.40, 0.65, 0.27]] {
        let brep = nine_pads(heights);
        let mesh = Mesh::from_brep(&brep);
        let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
        let copies = copies(&brep, &mesh, &axis);
        let field = Field::compute(&mesh, 3.0);
        // The thinnest and the thickest wall on the first pad, under 2.5 mm: the 2 mm wall and
        // the 2.4 mm pad (a slanted ray across the ramp measures more).
        let first = (0..field.samples.len()).filter(|&i| field.samples[i].face < 8);
        let mut walls: Vec<(usize, f64)> = first
            .filter_map(|i| Some((i, field.wall(i)?)))
            .filter(|w| w.1 < 2.5)
            .collect();
        walls.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (thin, thick) = (walls[0], walls[walls.len() - 1]);
        assert!(
            (thin.1 - 2.0).abs() < 0.05 && (thick.1 - 2.4).abs() < 0.05,
            "{walls:?}"
        );
        let step = (thin.0, thick.0, thick.1 - thin.1, 3.0);
        let part = (&mesh, &axis, &field, &copies);
        assert_eq!(
            copies[field.samples[thick.0].face].as_ref().map(Vec::len),
            Some(9)
        );
        assert_eq!(fit(part, &step, 9), Some(Place::Differs), "{heights:?}");
        // On the pads of 0.40 mm alone, every 120 degrees, the step is at every copy.
        assert_eq!(fit(part, &step, 3), None, "{heights:?}");
    }
}

/// A plate 0.2 mm under the pad that the step was found on stops the lax ray of `wall_at`, which
/// starts 0.5 mm outside the part, but not the measure that found the step: that place counts with
/// the change it was found with (review of CamCraftLabs#1061). The second plate stands opposite,
/// between two pads, and keeps the axis in the middle.
#[test]
fn the_place_a_step_was_found_at_counts_beside_a_near_plate() {
    use crate::{refine::find, ring::repeats};
    use ribbed_plate::{add_moved, prism, turned};
    let mut brep = nine_pads([1.0; 3]);
    let outline = [[0.0, 0.0], [10.0, 0.0], [10.0, 1.0], [0.0, 1.0]];
    let flat = prism(&outline.map(|p| (p, 0.0)), 6.0);
    for deg in [280.0, 460.0] {
        let mut plate = nine_pads([1.0; 3]);
        (plate.faces, plate.edges, plate.volume) = (Vec::new(), Vec::new(), 0.0);
        add_moved(&mut plate, &flat, [20.0, -2.0, -1.2]);
        add_moved(&mut brep, &turned(&plate, deg, 0.0), [0.0, 0.0, 0.0]);
    }
    let mesh = Mesh::from_brep(&brep);
    let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
    let rounds = crate::rounds::Rounds::of(&brep, &mesh);
    let (field, steps) = find(&brep, &mesh, (1.0, 0.5, 5.0), 3.0, &rounds);
    // The steps of the pad over the first plate, the faces 56 to 63, whose ray `wall_at` loses.
    let lost = |i: usize| {
        let sm = &field.samples[i];
        (56..64).contains(&sm.face) && wall_at(&mesh, sm.p, sm.n, sm.face).is_none()
    };
    let steps: Vec<Step> = steps
        .into_iter()
        .filter(|s| lost(s.0) && lost(s.1))
        .collect();
    assert!(!steps.is_empty());
    let (found, _) = repeats((&brep, &mesh, &axis), &field, &steps, 5.0);
    let nine: Vec<_> = found.iter().filter(|r| r.turns == 9).collect();
    assert!(!nine.is_empty());
    for row in nine {
        assert_eq!(row.count, 9, "{:?}", row.range);
        assert!(row.range.0 > 0.3 && row.range.1 < 1.1, "{:?}", row.range);
    }
}
