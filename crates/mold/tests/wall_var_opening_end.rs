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

/// The outline of the ring round an opening `r` from its middle to its side, drawn `k` times as
/// wide: the taper runs out at `foot`, the foot is `tf` thick and the land `th` high.
fn ring(r: f64, k: f64, foot: f64, tf: f64, th: f64) -> [[f64; 2]; 6] {
    [
        [k * r, 0.0],
        [k * (r + LONG), 0.0],
        [k * (r + LONG), tf],
        [k * (r + foot), tf],
        [k * (r + LAND), th],
        [k * r, th],
    ]
}

#[test]
fn a_thick_collar_round_a_hole_is_found() {
    for r in [3.0, 5.0, 10.0, 20.0] {
        let part = turned_parts::turned(&ring(r, 1.0, FOOT, 2.0, 2.6), 96);
        finds_the_end(&part, &format!("hole of radius {r}"));
    }
}

/// Four steps round the axis make a square: its sides are the root of 2 nearer than its corners.
#[test]
fn a_thick_border_round_a_window_is_found() {
    for r in [3.0, 5.0, 10.0, 20.0] {
        let part = turned_parts::turned(&ring(r, std::f64::consts::SQRT_2, FOOT, 2.0, 2.6), 4);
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

/// The findings `main` gives over the seeded sweep below, in the order the parts are made: the
/// range the one finding names, or `None` where `main` gives no finding.
const COLLAR: [Option<&str>; 8] = [
    None,
    Some("1.82 to 2.60"),
    Some("1.95 to 2.73"),
    Some("1.84 to 2.96"),
    Some("1.64 to 2.97"),
    Some("2.09 to 2.91"),
    Some("2.25 to 2.86"),
    Some("2.23 to 2.61"),
];
const DRAFT: [Option<&str>; 8] = [
    Some("1.96 to 3.00"),
    Some("2.07 to 3.23"),
    Some("2.01 to 2.93"),
    Some("1.74 to 2.88"),
    Some("1.90 to 3.33"),
    Some("2.00 to 3.06"),
    Some("2.09 to 3.31"),
    Some("1.95 to 3.31"),
];
const BORDER: [Option<&str>; 8] = [
    Some("1.61 to 2.80"),
    Some("2.07 to 2.90"),
    Some("1.79 to 3.40"),
    Some("2.05 to 2.77"),
    Some("1.85 to 2.70"),
    Some("2.26 to 3.26"),
    Some("2.34 to 3.12"),
    Some("2.10 to 2.94"),
];
const EDGE: [Option<&str>; 8] = [
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
    Some("2.00 to 2.60"),
];

/// Fails unless `part` gives at 1 and 0.5 mm in pp the one finding `want` names, or none.
fn keeps(part: &Brep, what: &str, want: Option<&str>) {
    for spacing in [1.0, 0.5] {
        let f = OneRule::new(part, spacing).measured("pp");
        match want {
            Some(w) => assert!(
                f.len() == 1 && f[0].contains(&format!("{w} mm")),
                "{what} at {spacing}: {f:?}"
            ),
            None => assert!(f.is_empty(), "{what} at {spacing}: {f:?}"),
        }
    }
}

/// The seeded sweep of the review of CamCraftLabs#1580, as the audit on that pull request ran it:
/// the collar round a hole, the collar with draft, the border round a window and the edge between
/// side walls, seeded over the opening and the thicknesses, at 1 and 0.5 mm in pp. The repair of
/// CamCraftLabs#1589 -- `rim::at_the_end` asks the two chords of `Skins::across_widths` without one
/// that has nothing of the part under either of its ends, the shorter -- loses no right finding of
/// `main` here: every part keeps the finding `main` gives it (CamCraftLabs#1580, #1589).
#[test]
fn the_sweep_families_lose_no_right_finding() {
    let mut state = 0x0FED_CBA9_8765_4321_u64;
    let mut next = |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        lo + (hi - lo) * (state % 1_000_000) as f64 / 1e6
    };
    for k in 0..8 {
        // The collar round a hole.
        let (r, w) = (next(2.0, 20.0), next(0.7, 1.5));
        let (tf, th) = (next(1.6, 2.4), next(2.6, 3.4));
        let part = turned_parts::turned(&ring(r, w, FOOT, tf, th), 48);
        keeps(
            &part,
            &format!("collar {r:.2} {w:.2} {tf:.2} {th:.2}"),
            COLLAR[k],
        );
        // The collar with draft: the taper runs out at `foot`.
        let (r, foot) = (next(2.0, 20.0), next(2.2, 5.0));
        let (tf, th) = (next(1.6, 2.4), next(2.6, 3.4));
        let part = turned_parts::turned(&ring(r, 1.0, foot, tf, th), 48);
        keeps(
            &part,
            &format!("collar-draft {r:.2} {foot:.2} {tf:.2} {th:.2}"),
            DRAFT[k],
        );
        // The border round a window: four steps make a square.
        let r = next(2.0, 20.0);
        let (tf, th) = (next(1.6, 2.4), next(2.6, 3.4));
        let part = turned_parts::turned(&ring(r, std::f64::consts::SQRT_2, FOOT, tf, th), 4);
        keeps(&part, &format!("border {r:.2} {tf:.2} {th:.2}"), BORDER[k]);
        // The edge between side walls.
        let (gap, high) = (next(4.0, 24.0), next(3.0, 14.0));
        let part = between_walls(gap, high);
        keeps(&part, &format!("edge {gap:.2} {high:.2}"), EDGE[k]);
    }
}

#[test]
fn a_thick_edge_between_side_walls_is_found() {
    for (gap, high) in [(8.0, 12.0), (20.0, 12.0), (8.0, 4.0)] {
        let part = between_walls(gap, high);
        finds_the_end(&part, &format!("{gap} mm between walls {high} mm high"));
    }
}
