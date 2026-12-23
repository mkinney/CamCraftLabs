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
