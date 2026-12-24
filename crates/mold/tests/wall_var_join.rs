//! Provenance: our own regression for the join of CamCraftLabs#1053 and CamCraftLabs#1068 in one
//! MOLD-WALL-VAR: parts that only one of the two rules judged rightly, or neither.
#[path = "support/plate.rs"]
mod support;
use support::{measured, plate};

type Top = Vec<[f64; 2]>;

/// A plate `t` thick whose end rises over `run` mm to `e` and stays so for `land` mm.
fn edge(t: f64, e: f64, run: f64, land: f64) -> Top {
    let x = 10.0 + run;
    vec![[0.0, t], [10.0, t], [x, e], [x + land, e]]
}

#[test]
fn a_tapered_edge_gives_the_two_thicknesses_of_the_part() {
    // Plate, edge, run of the taper, land, width along Y, spacing.
    let cases = [
        // CamCraftLabs#1053 alone read the width of these bars, 4.10 and 2.87 mm, or lost the edge.
        (2.7, 3.85, 3.08, 3.3, 4.1, 0.5),
        (2.1, 2.7, 2.5, 2.84, 2.87, 1.0),
        (1.15, 1.75, 1.71, 1.06, 3.3, 2.0),
        (1.5, 1.8, 0.6, 0.6, 20.0, 1.0),
        // CamCraftLabs#1068 alone lost this one, and the bar of 2.87 mm.
        (2.85, 4.7, 5.71, 1.45, 6.95, 0.5),
    ];
    let mut wrong = Vec::new();
    for (t, e, run, land, y, spacing) in cases {
        let found = measured(&plate(&edge(t, e, run, land), (0.0, y)), "pp", spacing);
        let want = format!("({t:.2} to {e:.2} mm");
        if found.len() != 1 || !found[0].contains(&want) {
            wrong.push(format!("{want}, {y} along Y at {spacing}: {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_rim_a_rib_or_a_lip_beside_a_plate_is_no_main_wall() {
    // The added measure of CamCraftLabs#1053 made the height of each of these a wall.
    let rim = vec![[0.0, 2.95], [10.0, 2.95], [10.0, 3.57], [12.76, 3.57]];
    let rib = vec![
        [0.0, 2.0],
        [10.0, 2.0],
        [10.0, 2.42],
        [11.61, 2.42],
        [11.61, 2.0],
        [21.61, 2.0],
    ];
    let lip = vec![
        [-20.0, 2.0],
        [10.0, 2.0],
        [10.0, 2.6],
        [11.0, 2.6],
        [11.3, 2.5],
        [12.3, 2.5],
    ];
    let mut wrong = Vec::new();
    for (name, top, y) in [("rim", rim, 29.45), ("rib", rib, 24.6), ("lip", lip, 40.0)] {
        let part = plate(&top, (0.0, y));
        for spacing in [1.0, 0.5] {
            let found = measured(&part, "pp", spacing);
            if !found.is_empty() {
                wrong.push(format!("{name} at {spacing}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_height_of_a_tapered_bar_taller_than_wide_is_no_wall() {
    // Height, end height, run of the taper, land, width along Y. The width is the wall of each bar;
    // its height varies by more than the limit, and ends at 1.4 to 1.6 times the width (review of
    // CamCraftLabs#1063 at 2535af54). The last is 1.09 times as high as wide: its wall goes from
    // 1.5 to 1.66 mm, under the limit.
    let bars = [
        (2.13, 3.2, 3.31, 3.2, 2.0),
        (2.0, 3.0, 3.1, 3.0, 2.0),
        (2.24, 2.8, 1.74, 2.8, 2.0),
        (1.5, 1.8, 0.75, 1.26, 1.656),
    ];
    let mut wrong = Vec::new();
    for (t, e, run, land, wide) in bars {
        let part = plate(&edge(t, e, run, land), (0.13, 0.13 + wide));
        for spacing in [2.0, 1.0, 0.5] {
            let found = measured(&part, "pp", spacing);
            if !found.is_empty() {
                wrong.push(format!("{t} to {e}, {wide} wide at {spacing}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_top_of_a_ridge_is_a_wall_only_with_the_share_of_the_area() {
    // A plate 1.5 mm thick with a ridge across it: flat on each side, run of a side, height at the
    // top, top, length along Y. A narrow top gets a row of samples at any spacing, so their count
    // made the first two walls (review of CamCraftLabs#1063 at 440e040b).
    let ridges = [
        (8.0, 0.675, 2.175, 0.45, 25.0, false), // 2.7 % of the wall area
        (12.0, 0.1732, 1.8, 1.0536, 40.0, false), // 4.2 %
        (12.0, 0.1732, 1.8, 1.4536, 40.0, true), // 5.7 %
    ];
    let mut wrong = Vec::new();
    for (flat, run, e, wide, y, wall) in ridges {
        let x = [flat, flat + run, flat + run + wide, flat + 2.0 * run + wide];
        let top = [
            [0.0, 1.5],
            [x[0], 1.5],
            [x[1], e],
            [x[2], e],
            [x[3], 1.5],
            [x[3] + flat, 1.5],
        ];
        let part = plate(&top, (0.0, y));
        // With wide samples the 5.7 % are not sure to be found.
        let spacings: &[f64] = if wall {
            &[0.5, 0.25]
        } else {
            &[2.0, 1.0, 0.5, 0.25]
        };
        for &spacing in spacings {
            let found = measured(&part, "pp", spacing);
            if found.len() != usize::from(wall) {
                wrong.push(format!("{wide} wide at {spacing}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
