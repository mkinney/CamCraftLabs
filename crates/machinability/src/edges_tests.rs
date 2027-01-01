use super::*;
use crate::access::Samples;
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
                normals: None,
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
fn an_exact_round_leads_its_chain_in_either_order() {
    // An exact R3.25 cylinder (not a stock radius) and a corner sphere read as R3.20 from the
    // mesh join (0.05 <= 2 % of 3.25). The finding takes its radius from the chain's head. Before,
    // the sphere led when it came first, and R3.20 within 2 % read as the stock 1/8 in: a note
    // with the wrong cutter where the cylinder is costly.
    let brep = touching(&[(1, 2)]);
    let cyl = round(1, 3.25, true);
    let sphere = round(2, 3.2, false);
    for rounds in [
        vec![cyl.clone(), sphere.clone()],
        vec![sphere.clone(), cyl.clone()],
    ] {
        let c = chains(&brep, rounds);
        assert_eq!(c.len(), 1);
        let head = &c[0][0];
        assert_eq!((head.face, head.radius, head.exact), (1, 3.25, true));
        assert_eq!(stock_radius(head.radius, head.exact), None);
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
fn a_rounded_corner_reports_its_top_edge_rounds_in_either_order() {
    // A block with every edge rounded R3.175: a vertical profile round V (face 1, axis Z), top-edge
    // rounds H1 (face 2, axis X) and H2 (face 3, axis Y), and a corner sphere S (face 4, read 1 %
    // large from the mesh) that touches all three. With +Z the setup, V is a plain profile. Before,
    // S joined V, H1 and H2 into one chain led by V, and the whole chain gave no finding.
    let brep = touching(&[(1, 4), (2, 4), (3, 4)]);
    let axis = |face, a| Round {
        axis: Some(a),
        ..round(face, 3.175, true)
    };
    let v = axis(1, [0.0, 0.0, 1.0]);
    let h1 = axis(2, [1.0, 0.0, 0.0]);
    let h2 = axis(3, [0.0, 1.0, 0.0]);
    let sphere = round(4, 3.175 * 1.01, false);
    let s = Settings::default();
    let set = [0];
    let sample = |face| crate::geom::Sample {
        p: [0.0; 3],
        n: [0.0, 0.0, 1.0],
        face,
        w: 1.0,
    };
    let acc = Access {
        samples: Samples::new((1..=4).map(sample).collect()).into(),
        mask: vec![1; 4],
        touch: vec![1; 4],
        unjudged: Vec::new(),
    };
    let rules = crate::rules::rules().unwrap();
    for rounds in [
        vec![v.clone(), h1.clone(), h2.clone(), sphere.clone()],
        vec![sphere.clone(), v.clone(), h1.clone(), h2.clone()],
    ] {
        let hits = round_hits(&rules, &brep, &acc, &set, &s, rounds);
        let got: Vec<(Vec<usize>, &str)> = hits
            .iter()
            .map(|h| (h.faces.clone(), h.finding.what.as_str()))
            .collect();
        // The profile round is not counted in the length: 10 mm each for H1 and H2.
        assert_eq!(
            got,
            vec![(
                vec![2, 3, 4],
                "Outside edge round: R3.18 mm (1/8 in) round on an edge, 20.0 mm long, from the top"
            )]
        );
    }
}

#[test]
fn a_face_that_no_direction_reaches_does_not_hide_the_rest_of_its_chain() {
    // Two rounds that touch, and the first lies under something: it is MACH-UNDERCUT's, and the
    // second one is still an edge round, in either order. With both under it, there is nothing.
    let brep = touching(&[(1, 2)]);
    let (a, b) = (round(1, 3.175, true), round(2, 3.175, true));
    let s = Settings::default();
    let sample = |face| crate::geom::Sample {
        p: [0.0; 3],
        n: [0.0, 0.0, 1.0],
        face,
        w: 1.0,
    };
    let rules = crate::rules::rules().unwrap();
    for (second, want) in [(1, vec![vec![2]]), (0, vec![])] {
        let acc = Access {
            samples: Samples::new((1..=2).map(sample).collect()).into(),
            mask: vec![0, second],
            touch: vec![0, second],
            unjudged: Vec::new(),
        };
        for rounds in [vec![a.clone(), b.clone()], vec![b.clone(), a.clone()]] {
            let hits = round_hits(&rules, &brep, &acc, &[0], &s, rounds);
            let got: Vec<Vec<usize>> = hits.iter().map(|h| h.faces.clone()).collect();
            assert_eq!(got, want);
        }
    }
}

#[test]
fn exact_radii_still_need_to_agree_within_a_hundredth() {
    let brep = touching(&[(1, 2)]);
    let rounds = vec![round(1, 3.175, true), round(2, 3.2, true)];
    assert_eq!(faces(&chains(&brep, rounds)).len(), 2);
}
