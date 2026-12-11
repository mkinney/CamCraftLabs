use super::*;
use crate::brep::Edge;

fn round(face: usize, radius: f64, exact: bool) -> Round {
    Round {
        face,
        radius,
        exact,
        angle: std::f64::consts::FRAC_PI_2,
        length: if exact { 10.0 } else { 0.0 },
        axis: None,
    }
}

/// A B-rep with no faces and an edge between each pair of `pairs`: all `chains` reads.
fn touching(pairs: &[(usize, usize)]) -> Brep {
    Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: pairs
            .iter()
            .map(|&(a, b)| Edge {
                faces: vec![a, b],
                line: false,
                a: [0.0; 3],
                b: [0.0; 3],
                mid: [0.0; 3],
            })
            .collect(),
    }
}

fn faces(chains: &[Vec<Round>]) -> Vec<Vec<usize>> {
    chains
        .iter()
        .map(|c| {
            let mut f: Vec<usize> = c.iter().map(|r| r.face).collect();
            f.sort_unstable();
            f
        })
        .collect()
}

#[test]
fn a_mesh_read_corner_sphere_joins_an_exact_round_in_either_order() {
    // An exact R3.175 cylinder and a corner sphere read 1 % large from the mesh. Before, the
    // exact round added second used its own 0.01 mm tolerance and stayed apart.
    let brep = touching(&[(1, 2)]);
    let cyl = round(1, 3.175, true);
    let sphere = round(2, 3.175 * 1.01, false);
    for rounds in [
        vec![cyl.clone(), sphere.clone()],
        vec![sphere.clone(), cyl.clone()],
    ] {
        assert_eq!(faces(&chains(&brep, rounds)), vec![vec![1, 2]]);
    }
}

#[test]
fn a_round_that_touches_two_chains_makes_them_one() {
    // Faces 1 and 3 touch only face 2. Before, face 2 joined the first chain only, and the edge
    // was reported twice.
    let brep = touching(&[(1, 2), (2, 3)]);
    let rounds = vec![
        round(1, 7.0, true),
        round(3, 7.0, true),
        round(2, 7.0, true),
    ];
    assert_eq!(faces(&chains(&brep, rounds)), vec![vec![1, 2, 3]]);
}

#[test]
fn other_radii_or_faces_apart_stay_apart_in_their_order() {
    let brep = touching(&[(1, 2), (3, 4)]);
    let rounds = vec![
        round(1, 3.175, true),
        round(3, 7.0, true),
        round(2, 7.0, true),
        round(4, 7.0, true),
        round(5, 7.0, true),
    ];
    // 1 and 2 touch but differ in radius; 5 touches nothing.
    assert_eq!(
        faces(&chains(&brep, rounds)),
        vec![vec![1], vec![3, 4], vec![2], vec![5]]
    );
}

#[test]
fn exact_radii_still_need_to_agree_within_a_hundredth() {
    let brep = touching(&[(1, 2)]);
    let rounds = vec![round(1, 3.175, true), round(2, 3.2, true)];
    assert_eq!(faces(&chains(&brep, rounds)).len(), 2);
}
