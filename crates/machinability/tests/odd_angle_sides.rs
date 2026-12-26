//! A hole square to a side of a plate: at an odd angle when the part must be tilted for it, and not
//! when the side is as good to set the part by as the sides that the frame follows
//! (CamCraftLabs#1367). Each answer is the same at every turn.
//! Provenance: our own geometry over plates built here, against the crate's own analysis.

#[path = "common/cuts.rs"]
mod cuts;
#[path = "common/open_slots.rs"]
mod open_slots;
#[path = "common/plates.rs"]
mod plates;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use cuts::{chamfered, from_side, hole_in_high, slotted, with_hole};
use machinability::brep::Brep;
use machinability::geom::V;
use open_slots::ears;
use plates::{gusset, pointed, polygon};
use shapes::P;
use turned::{compare, rated, signature};

const TURNS: [f64; 8] = [0.0, -1e-12, 7.0, 17.0, 45.0, 62.0, 73.0, 90.0];
const UP: V = [0.0, 0.0, 1.0];
const SIX: [V; 6] = [
    UP,
    [0.0, 0.0, -1.0],
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
];

/// What is wrong when the hole of `b`, square to the side that looks to -Y, must have one odd angle
/// with the text `want`, or none: at every turn, with the tool from the top, also along the hole,
/// and from six sides.
fn wrong(name: &str, b: &Brep, want: Option<&str>) -> Vec<String> {
    let mut fails = Vec::new();
    for directions in [&[UP][..], &[UP, [0.0, -1.0, 0.0]][..], &SIX[..]] {
        let base = signature(&rated(b, directions, 0.0));
        for deg in TURNS {
            let a = rated(b, directions, deg);
            let holes = a.report.findings.iter().map(|f| &f.what);
            let holes: Vec<&String> = holes.filter(|w| w.contains("hole axis")).collect();
            let right = match want {
                Some(text) => holes.len() == 1 && holes[0].contains(text),
                None => holes.is_empty(),
            };
            if !right {
                let n = directions.len();
                fails.push(format!("{name}, {n} directions, at {deg}: {holes:?}"));
            }
            fails.extend(compare(&base, &signature(&a), deg).map(|c| format!("{name}: {c}")));
        }
    }
    fails
}

fn hole(outline: &[P], side: usize) -> Brep {
    with_hole(&from_side(outline, side), 8.0, 15.0)
}

/// A plate with a point is held on its side walls, so a hole in a side of the point needs a tilt.
/// With side walls shorter than a quarter of the sides of the point it is a gusset with its tips
/// cut off, and there the hole is square to a leg.
#[test]
fn a_hole_in_a_side_of_a_point_has_an_odd_angle_when_the_plate_has_side_walls() {
    let mut fails = Vec::new();
    for (side, want) in [
        (2.0, None),
        (10.0, None),
        (17.0, None),
        (18.5, Some("45.0 deg")),
        (30.0, Some("45.0 deg")),
        (45.0, Some("45.0 deg")),
        (60.0, Some("45.0 deg")),
        (80.0, Some("45.0 deg")),
    ] {
        for k in [2, 3] {
            let name = format!("point, side walls {side}, side {k}");
            fails.extend(wrong(&name, &hole(&pointed(100.0, side), k), want));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The same gusset with its tips cut off, and with a cut at its square corner too: the cut is what
/// the vise closes on, and it does not make the tips any larger.
#[test]
fn a_gusset_with_cut_tips_and_a_cut_corner_keeps_its_legs() {
    let outline = |side: f64, flat: f64| {
        let (x, half) = (50.0, flat / 2.0);
        let (low, tall) = (-(side + x) / 2.0, side + x - half);
        let (up, top) = (low + side, low + tall);
        vec![
            [-x, low],
            [x, low],
            [x, up],
            [half, top],
            [-half, top],
            [-x, up],
        ]
    };
    let mut fails = Vec::new();
    for (side, flat, want) in [
        (5.0, 20.0, None),
        (10.0, 20.0, None),
        (10.0, 36.0, None),
        (30.0, 20.0, Some("45.0 deg")),
        (45.0, 10.0, Some("45.0 deg")),
    ] {
        for k in [2, 4] {
            let name = format!("tips {side}, cut {flat} wide, side {k}");
            fails.extend(wrong(&name, &hole(&outline(side, flat), k), want));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// An open slot in the sides does not make them shorter: the corner cuts stay cuts, while what is
/// left of the sides still holds the part.
#[test]
fn a_slot_in_the_sides_hides_no_odd_angle_of_a_hole_in_a_corner_cut() {
    let mut fails = Vec::new();
    for (wide, deep) in [(4.0, 8.0), (10.0, 8.0), (14.0, 5.0)] {
        for sides in [&[0, 2, 4, 6][..], &[0, 4][..], &[0][..]] {
            let outline = slotted(&chamfered(100.0, 100.0, [25.0; 4]), sides, wide, deep);
            let outline = from_side(&outline, outline.len() - 1);
            let b = hole_in_high(&outline, &ears(&outline), 20.0, [8.0, 15.0]);
            let name = format!("slots {wide} x {deep} in {sides:?}");
            fails.extend(wrong(&name, &b, Some("45.0 deg")));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The legs of a gusset stay its sides while they are longer than the cut at its square corner.
/// With a larger cut it is a bar with two slanted ends.
#[test]
fn a_hole_in_the_leg_of_a_gusset_has_no_odd_angle_until_the_cut_is_longer() {
    let mut fails = Vec::new();
    for (cut, want) in [
        (5.0, None),
        (20.0, None),
        (22.0, None),
        (24.0, None),
        (26.0, Some("45.0 deg")),
        (35.0, Some("45.0 deg")),
    ] {
        for k in [0, 2] {
            let name = format!("gusset, cut {cut}, leg {k}");
            // Not so deep that it leaves through the long side.
            let b = with_hole(&from_side(&gusset(60.0, cut), k), 8.0, 6.0);
            fails.extend(wrong(&name, &b, want));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// No flat of a regular polygon with an odd number of sides lies opposite or square to another, but
/// all are equal, so a hole square to one of them is square to the part.
#[test]
fn a_hole_in_a_flat_of_an_odd_polygon_has_no_odd_angle() {
    let mut fails = Vec::new();
    for n in [3, 5, 7, 9] {
        for wide in [80.0, 120.0] {
            let b = hole(&polygon(n, wide), 0);
            fails.extend(wrong(&format!("{n} flats, {wide}"), &b, None));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The sides of a pointed wedge are not equal flats: the part is measured from its axis, and a hole
/// square to a slanted side needs a tilt. The base is square to the axis.
#[test]
fn a_hole_in_the_slanted_side_of_a_wedge_keeps_its_odd_angle() {
    let wedge = |base: f64, tall: f64| {
        let (x, y) = (base / 2.0, tall / 3.0);
        vec![[-x, -y], [x, -y], [0.0, 2.0 * y]]
    };
    let mut fails = Vec::new();
    for (base, tall, want) in [(40.0, 80.0, "14.0 deg"), (60.0, 75.0, "21.8 deg")] {
        let outline = wedge(base, tall);
        for (k, want) in [(0, None), (1, Some(want)), (2, Some(want))] {
            let name = format!("wedge {base} x {tall}, side {k}");
            fails.extend(wrong(&name, &hole(&outline, k), want));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
