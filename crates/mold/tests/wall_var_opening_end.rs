//! Provenance: our own regression for the review of CamCraftLabs#1580: the thick end behind a taper is
//! found round a hole, round a window and between two side walls, as on an open edge. The chord along
//! such an end runs out over the taper, or ends in the walls; only the chord across it tells.
#[path = "support/one_rule.rs"]
mod one_rule;
mod turned_parts;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use one_rule::OneRule;

/// How far the part goes on from the opening: a land 1.0 mm long and 2.6 thick, a taper of 2.1 mm down
/// to a wall 2.0 mm thick, and 15 mm of that wall.
const LAND: f64 = 1.0;
const FOOT: f64 = 3.1;
const LONG: f64 = 18.1;

/// Fails unless the one finding of `part` names the wall and its thick end, at 1 and 0.5 mm.
fn finds_the_end(part: &Brep, what: &str) {
    for spacing in [1.0, 0.5] {
        let f = OneRule::new(part, spacing).measured("pp");
        assert!(
            f.len() == 1 && f[0].contains("(2.00 to 2.60 mm"),
            "{what} at {spacing}: {f:?}"
        );
    }
}

/// The outline of the ring round an opening `r` from its middle to its side, drawn `k` times as wide.
fn ring(r: f64, k: f64) -> [[f64; 2]; 6] {
    [
        [k * r, 0.0],
        [k * (r + LONG), 0.0],
        [k * (r + LONG), 2.0],
        [k * (r + FOOT), 2.0],
        [k * (r + LAND), 2.6],
        [k * r, 2.6],
    ]
}

#[test]
fn a_thick_collar_round_a_hole_is_found() {
    for r in [3.0, 5.0, 10.0, 20.0] {
        let part = turned_parts::turned(&ring(r, 1.0), 96);
        finds_the_end(&part, &format!("hole of radius {r}"));
    }
}

/// Four steps round the axis make a square: its sides are the root of 2 nearer than its corners.
#[test]
fn a_thick_border_round_a_window_is_found() {
    for r in [3.0, 5.0, 10.0, 20.0] {
        let part = turned_parts::turned(&ring(r, std::f64::consts::SQRT_2), 4);
        finds_the_end(&part, &format!("window of half width {r}"));
    }
}

/// The same edge at x 0, `gap` mm wide between two side walls 2 mm thick and `high` mm high.
fn between_walls(gap: f64, high: f64) -> Brep {
    let (out, far) = (-2.0, gap + 2.0);
    let top = [[0.0, 2.6], [LAND, 2.6], [FOOT, 2.0], [LONG, 2.0]];
    let mut quads: Vec<Vec<[V; 4]>> = vec![
        vec![[
            [0.0, out, 0.0],
            [0.0, far, 0.0],
            [LONG, far, 0.0],
            [LONG, out, 0.0],
        ]],
        vec![[
            [0.0, out, 0.0],
            [LONG, out, 0.0],
            [LONG, out, high],
            [0.0, out, high],
        ]],
        vec![[
            [0.0, far, 0.0],
            [0.0, far, high],
            [LONG, far, high],
            [LONG, far, 0.0],
        ]],
    ];
    for (a, b) in [(out, 0.0), (gap, far)] {
        quads.push(vec![[
            [0.0, a, high],
            [LONG, a, high],
            [LONG, b, high],
            [0.0, b, high],
        ]]);
    }
    // The two ends, each over the wall, the floor and the other wall.
    let across = |z: f64| [(out, 0.0, high), (0.0, gap, z), (gap, far, high)];
    quads.push(
        (across(2.6).into_iter())
            .map(|(a, b, z)| [[0.0, a, 0.0], [0.0, a, z], [0.0, b, z], [0.0, b, 0.0]])
            .collect(),
    );
    quads.push(
        (across(2.0).into_iter())
            .map(|(a, b, z)| [[LONG, a, 0.0], [LONG, b, 0.0], [LONG, b, z], [LONG, a, z]])
            .collect(),
    );
    let (mut near, mut rear) = (Vec::new(), Vec::new());
    for w in top.windows(2) {
        let ([x0, z0], [x1, z1]) = (w[0], w[1]);
        quads.push(vec![[
            [x0, 0.0, z0],
            [x1, 0.0, z1],
            [x1, gap, z1],
            [x0, gap, z0],
        ]]);
        near.push([
            [x0, 0.0, z0],
            [x0, 0.0, high],
            [x1, 0.0, high],
            [x1, 0.0, z1],
        ]);
        rear.push([
            [x0, gap, z0],
            [x1, gap, z1],
            [x1, gap, high],
            [x0, gap, high],
        ]);
    }
    quads.extend([near, rear]);
    Brep {
        volume: 1.0,
        faces: quads.iter().enumerate().map(|(k, q)| face(k, q)).collect(),
        edges: Vec::new(),
    }
}

/// A plane face of quads, each wound to look out of the part.
fn face(id: usize, quads: &[[V; 4]]) -> Face {
    let area = |q: &[V; 4]| len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
    Face {
        id,
        kind: "plane".into(),
        area: quads.iter().map(area).sum(),
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: quads.iter().flatten().copied().collect(),
        triangles: (0..quads.len())
            .map(|k| 4 * k)
            .flat_map(|at| [[at, at + 1, at + 2], [at, at + 2, at + 3]])
            .collect(),
    }
}

#[test]
fn a_thick_edge_between_side_walls_is_found() {
    for (gap, high) in [(8.0, 12.0), (20.0, 12.0), (8.0, 4.0)] {
        let part = between_walls(gap, high);
        finds_the_end(&part, &format!("{gap} mm between walls {high} mm high"));
    }
}
