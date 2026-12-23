//! Unit tests of the steps that repeat about the pull axis (CamCraftLabs#967) and of the places
//! a row measures its step at (CamCraftLabs#1061).
//! Provenance: our own test cases on the stored fluted cup.

use super::*;
use crate::copies::{middles, on_every_copy};
use crate::repeat::Copies;
use crate::sample::Field;
use machinability::reader::load;

/// The 16 flutes of the cup of CamCraftLabs#966 stand 22.5 degrees apart.
#[test]
fn a_step_repeats_on_the_flutes_and_a_changed_flute_ends_that() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
    let brep = load(&format!("{root}fluted_cup.brep.json")).unwrap();
    let mesh = Mesh::from_brep(&brep);
    let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
    let copies = copies(&brep, &mesh, &axis);
    let mut flutes = copies[68].clone().unwrap();
    flutes.sort_unstable();
    assert_eq!(flutes, (38..=68).step_by(2).collect::<Vec<_>>());
    let field = Field::compute(&mesh, 3.0);
    let walls = field.of_face(68).into_iter();
    let mut walls: Vec<(usize, f64)> = walls.filter_map(|i| Some((i, field.wall(i)?))).collect();
    walls.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (thin, thick) = (walls[0], walls[walls.len() - 1]);
    let step = (thin.0, thick.0, thick.1 - thin.1, 3.0);
    assert!(step.2 > 1.0);
    assert!(on_every_copy((&mesh, &axis, &field, &copies), &step, 16));
    let (found, rest) = repeats((&brep, &mesh, &axis), &field, &[step], 5.0);
    assert_eq!((found.len(), rest.len()), (1, 0));
    assert_eq!((found[0].count, &found[0].faces), (16, &flutes));
    // One flute 1 mm deeper: the step is not the same on all of them.
    let mut other = Mesh::from_brep(&brep);
    let (at, _) = middles(&brep, &mesh)[40];
    let out = axis.polar(at).2;
    for t in other.tris.iter_mut().filter(|t| t.face == 40) {
        let by = axis.along([1.0, 0.0, 0.0], out - axis.polar([1e6, 0.0, 0.0]).2);
        for p in [&mut t.a, &mut t.b, &mut t.c] {
            *p = add(*p, scale(by, -0.9));
        }
    }
    assert!(!on_every_copy((&other, &axis, &field, &copies), &step, 16));
}

/// The smaller patterns are tried too (CamCraftLabs#1062): every divisor of the numbers of the
/// copies, three or more, the largest first; a face alone suits any turn of its partner.
#[test]
fn counts_tries_every_divisor_largest_first() {
    let ring = |len: usize| Some(vec![0; len]);
    let copies: Copies = vec![ring(10), ring(10), ring(12), ring(8), None, None];
    // Ten arms of two thicknesses in turn: the common divisors of the two rings, 10 first.
    assert_eq!(counts(&copies, [0, 1]), vec![10, 5]);
    assert_eq!(counts(&copies, [2, 3]), vec![4]);
    // Rings without a common divisor of three or more give no turn.
    assert_eq!(counts(&copies, [0, 3]), Vec::<usize>::new());
    // A face alone suits any turn, so its partner's divisors are tried, and the part's own
    // numbers when both faces are alone.
    assert_eq!(counts(&copies, [0, 4]), vec![10, 5]);
    assert_eq!(counts(&copies, [4, 5]), vec![36, 12, 10, 8]);
}

/// The steps of one group stand on the faces of one feature (CamCraftLabs#1059): the flutes of
/// the cup are copies of each other, and no flute face is a copy of the cone or the torus.
#[test]
fn the_steps_of_two_features_are_not_one_feature() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/mold/solidcraft/");
    let brep = load(&format!("{root}fluted_cup.brep.json")).unwrap();
    let mesh = Mesh::from_brep(&brep);
    let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
    let copies = copies(&brep, &mesh, &axis);
    let close = closes(&copies, 16);
    assert!(steps_of_one(&close, [38, 38], [54, 54]));
    assert!(steps_of_one(&close, [38, 40], [42, 44]));
    assert!(steps_of_one(&close, [2, 3], [2, 2]));
    assert!(steps_of_one(&close, [2, 3], [3, 3]));
    assert!(!steps_of_one(&close, [38, 38], [2, 2]));
    assert!(!steps_of_one(&close, [38, 40], [3, 3]));
    assert!(!steps_of_one(&close, [38, 38], [101, 101]));
}
