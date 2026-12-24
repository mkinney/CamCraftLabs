//! MOLD-WALL-VAR (CamCraftLabs#1100): a foot or a rim on the outside of a box is no main wall, also
//! when a rib stands at each of its ends, and neither is the lap edge of a lid. The part goes on past
//! three of their sides, as past the floor of a notch, but they are not cut into a solid part.
//! Provenance: our own test geometry, after the review of CamCraftLabs#1118 at b85861f6.
mod block_parts;
#[allow(dead_code)] // Only its check of a closed mesh is for these parts.
mod rim_parts;

use block_parts::{Block, blocks};
use machinability::brep::Brep;
use mold::Settings;

/// The runs of `part` that give a MOLD-WALL-VAR finding, each with its measured text: two resins and
/// two spacings, as it stands and turned about the pull. Checked closed.
fn findings(name: &str, part: &Brep) -> Vec<String> {
    rim_parts::assert_closed(part, part.volume);
    let mut found = Vec::new();
    for degrees in [0.0, 7.5] {
        let part = turned(part.clone(), degrees);
        for material in ["pp", "abs"] {
            for spacing in [1.0, 0.5] {
                let s = Settings {
                    material: material.into(),
                    spacing,
                    ..Settings::default()
                };
                let c = mold::check("part", &part, &s).expect("check");
                let of_rule = c.report.findings.iter();
                for f in of_rule.filter(|f| f.rule_id == "MOLD-WALL-VAR") {
                    let text = f.why.measured.clone().unwrap_or_default();
                    let run = format!("{name}, {degrees} degrees, {material} at {spacing}");
                    found.push(format!("{run}: {text}"));
                }
            }
        }
    }
    found
}

fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = degrees.to_radians().sin_cos();
    let turn = |v: [f64; 3]| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
    for f in &mut part.faces {
        f.normal = turn(f.normal);
        for v in &mut f.vertices {
            *v = turn(*v);
        }
    }
    part
}

/// A box `x` by `y` by `z` with walls `w` and a floor `f` thick (0: a frame). Both long sides have
/// ledges outside, `d` wide, each from one height to another, and a rib `rib` thick at each end.
fn ribbed([x, y, z]: [f64; 3], [w, f, d]: [f64; 3], rib: f64, ledges: &[[f64; 2]]) -> Brep {
    let mut b: Vec<Block> = vec![(true, [0.0; 3], [x, y, z])];
    for [y0, y1] in [[-d, 0.0], [y, y + d]] {
        for &[z0, z1] in ledges {
            b.push((true, [0.0, y0, z0], [x, y1, z1]));
        }
        b.push((true, [0.0, y0, 0.0], [rib, y1, z]));
        b.push((true, [x - rib, y0, 0.0], [x, y1, z]));
    }
    b.push((false, [w, w, f], [x - w, y - w, z]));
    blocks(&b)
}

/// The boxes and frames of the review: the size, the wall, the floor and the width of the foot, and
/// its height.
const FEET: [([f64; 3], [f64; 3], f64); 4] = [
    ([24.0, 20.0, 8.0], [3.0, 3.0, 1.8], 1.8),
    ([30.0, 24.0, 10.0], [3.0, 3.0, 2.7], 1.95),
    ([24.0, 20.0, 8.0], [2.0, 2.0, 1.8], 1.3),
    ([40.0, 30.0, 12.0], [3.0, 0.0, 2.7], 1.95),
];

#[test]
fn a_foot_or_a_rim_between_two_ribs_is_not_a_wall() {
    // b85861f6 gave up to 40.0 % (1.80 to 3.00 mm) for the feet.
    let mut found = Vec::new();
    for (size, walls, t) in FEET {
        let foot = ribbed(size, walls, walls[0], &[[0.0, t]]);
        found.extend(findings(&format!("foot, {size:?} {walls:?}"), &foot));
        let rim = ribbed(size, walls, walls[0], &[[size[2] - t, size[2]]]);
        found.extend(findings(&format!("rim, {size:?} {walls:?}"), &rim));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_foot_under_a_rim_between_two_ribs_is_not_a_wall() {
    // The rim is over the foot as the roof of a notch is over its floor, but behind them is the wall.
    let mut found = Vec::new();
    for (size, walls, t) in FEET {
        let both = ribbed(size, walls, walls[0], &[[0.0, t], [size[2] - t, size[2]]]);
        found.extend(findings(&format!("{size:?} {walls:?}"), &both));
    }
    // Ribs thicker than the wall, into which a slanting chord near a corner runs, and a wall thicker
    // than the nominal one and than the room between the foot and the rim.
    for (size, walls, rib, t) in [
        ([22.75, 20.95, 6.45], [3.25, 3.25, 1.45], 3.9, 1.95),
        ([34.9, 27.55, 7.0], [3.25, 2.95, 2.75], 7.95, 1.95),
    ] {
        let both = ribbed(size, walls, rib, &[[0.0, t], [size[2] - t, size[2]]]);
        found.extend(findings(&format!("{size:?} {walls:?}, rib {rib}"), &both));
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// A frame `x` by `y` by `z` with walls `w`, open below, and a lip `lw` wide and `lh` high inside its
/// foot: at the back (y = `y`), and `round` it at the sides and the front too. The share `gap` of the
/// front wall is cut away in the middle, with its lip.
fn gapped([x, y, z]: [f64; 3], w: f64, [lw, lh]: [f64; 2], round: bool, gap: f64) -> Brep {
    let (side, front) = if round { (w + lw, w + lw) } else { (w, w) };
    let half = gap * x / 2.0;
    blocks(&[
        (true, [0.0; 3], [x, y, z]),
        (false, [w, w, lh], [x - w, y - w, z]),
        (false, [side, front, 0.0], [x - side, y - w - lw, lh]),
        (
            false,
            [x / 2.0 - half, 0.0, 0.0],
            [x / 2.0 + half, front, z],
        ),
    ])
}

#[test]
fn a_lip_across_from_a_gap_in_a_frame_is_not_a_wall() {
    // The frames of the second review at b85861f6, which gave 40.0 % in each of these runs. The third
    // has no front wall between its sides.
    let mut found = Vec::new();
    for (size, w, lip, round, gap) in [
        ([40.0, 30.0, 6.0], 2.0, [1.8, 1.2], true, 0.5),
        ([60.0, 40.0, 6.0], 3.0, [1.8, 1.8], false, 0.5),
        ([40.0, 30.0, 8.0], 2.0, [1.2, 1.2], true, 0.84),
    ] {
        let part = gapped(size, w, lip, round, gap);
        found.extend(findings(&format!("{size:?}, wall {w}, lip {lip:?}"), &part));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_lap_edge_of_a_lid_is_not_a_wall_wherever_it_stops() {
    // A plate 40 x 30 x 3 mm with a rebate along both long edges that leaves a lip 1.8 mm wide and
    // 1.5 mm thick. b85861f6 gave 50.0 % (1.50 to 3.00 mm) when it stops 3 mm from each end.
    let mut found = Vec::new();
    for stop in [0.0, 3.0] {
        let (a, b) = (stop, 40.0 - stop);
        let part = blocks(&[
            (true, [0.0; 3], [40.0, 30.0, 3.0]),
            (false, [a, 0.0, 1.5], [b, 1.8, 3.0]),
            (false, [a, 28.2, 1.5], [b, 30.0, 3.0]),
        ]);
        found.extend(findings(&format!("stops at {stop}"), &part));
    }
    assert!(found.is_empty(), "{found:#?}");
}
