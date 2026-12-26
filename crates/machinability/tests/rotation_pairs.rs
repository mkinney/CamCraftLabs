//! The direction of the part comes from the two sides that a vise can close on: walls that lie
//! opposite each other, not walls that only face apart (CamCraftLabs#1212). What the part's frame
//! measures keeps its answer at every turn: a hole square to a side of the part and a slot along a
//! leg keep their findings whatever the frame follows, and so does a hole square to a corner cut
//! (CamCraftLabs#1255).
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

use cuts::{chamfered, hole_in_high, slotted, two_points, with_hole, with_slot};
use machinability::geom::V;
use machinability::plan::Hold;
use open_slots::ears;
use plates::{gusset, plate, pointed, polygon};
use shapes::P;
use turned::{compare, has, rated, signature};

const UP: [V; 1] = [[0.0, 0.0, 1.0]];
const TURNS: [f64; 7] = [0.0, -1e-12, 7.0, 17.0, 45.0, 73.0, 90.0];

/// What is wrong with the plate, plain and with a pocket and a small foot, when it must be held on
/// the two `sides` at every turn, with no MACH-HOLD.
fn not_held(name: &str, outline: &[P], sides: [usize; 2]) -> Vec<String> {
    let mut fails = Vec::new();
    for foot in [false, true] {
        let b = plate(outline, foot);
        let base = signature(&rated(&b, &UP, 0.0));
        for deg in TURNS {
            let a = rated(&b, &UP, deg);
            let on_sides = matches!(&a.setup_plan[0].hold,
                Hold::Vise { faces } | Hold::WideVise { faces, .. }
                    if sides.iter().all(|f| faces.contains(f)));
            if !on_sides || has(&a, "MACH-HOLD") {
                let plan = &a.setup_plan_text;
                fails.push(format!("{name}, foot {foot}, at {deg}: {plan}"));
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
    }
    fails
}

/// The slanted sides of the two points face apart and have more area than the side walls, but they
/// lie past each other: a vise closes on the side walls only.
#[test]
fn a_plate_with_two_points_is_held_on_its_side_walls() {
    let mut fails = Vec::new();
    for (side, wide) in [
        (60.0, 60.0),
        (84.0, 60.0),
        (35.0, 30.0),
        (120.0, 100.0),
        (70.0, 50.0),
        (50.0, 40.0),
    ] {
        let name = format!("two points {side}/{wide}");
        fails.extend(not_held(&name, &two_points(side, wide), [1, 4]));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The same with four large corner chamfers.
#[test]
fn a_plate_with_large_chamfers_is_held_on_its_long_sides() {
    let mut fails = Vec::new();
    for (x, y, c) in [(110.0, 60.0, 26.0), (120.0, 60.0, 28.0), (80.0, 40.0, 19.0)] {
        let name = format!("{x} x {y} chamfer {c}");
        fails.extend(not_held(&name, &chamfered(x, y, [c; 4]), [1, 5]));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// A chamfer too narrow for a vise at the square corner of a gusset does not turn the direction of
/// the part: a narrow slot along a leg keeps its width and its finding.
#[test]
fn a_small_chamfer_on_a_gusset_hides_no_narrow_slot() {
    let mut fails = Vec::new();
    let (short, long) = (([-10.0, -8.0], [14.0, -5.0]), ([-15.0, -1.5], [15.0, 1.5]));
    for (leg, cut, slot) in [
        (60.0, 0.5, short),
        (60.0, 2.0, short),
        (90.0, 0.5, long),
        (90.0, 2.0, long),
    ] {
        let b = with_slot(&gusset(leg, cut), slot, 14.0);
        let base = signature(&rated(&b, &UP, 0.0));
        for deg in TURNS {
            let a = rated(&b, &UP, deg);
            let mut found = a.report.findings.iter();
            let narrow = found.find(|f| f.rule_id == "MACH-DEEP-NARROW");
            if !narrow.is_some_and(|f| f.what.contains("3.0 mm")) {
                let what = narrow.map(|f| &f.what);
                fails.push(format!("leg {leg}, cut {cut}, at {deg}: {what:?}"));
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// Nor does a hole that is square to the leg get an odd angle.
#[test]
fn a_small_chamfer_on_a_gusset_tilts_no_hole() {
    let six: [V; 6] = [
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let mut fails = Vec::new();
    for cut in [0.5, 2.0] {
        let b = with_hole(&gusset(60.0, cut), 8.0, 15.0);
        for directions in [&six[..1], &six[..2], &six[..]] {
            for deg in TURNS {
                let a = rated(&b, directions, deg);
                for f in a.report.findings.iter() {
                    if f.what.contains("hole axis") {
                        let n = directions.len();
                        fails.push(format!("cut {cut}, {n} directions, at {deg}: {}", f.what));
                    }
                }
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// A chamfer wide enough for a vise turns the direction of the part to the hypotenuse and the cut,
/// but the hole square to the leg and the slot along it keep their findings at every turn
/// (CamCraftLabs#1255): the hole gets no odd angle, and the slot keeps MACH-DEEP-NARROW at
/// 3.0 mm. Before the fix the hole was measured at 45 degrees from the part's own frame.
#[test]
fn a_large_chamfer_on_a_gusset_keeps_its_hole_and_slot() {
    let up = &[[0.0, 0.0, 1.0]];
    let mut fails = Vec::new();
    for cut in [5.0, 10.0, 20.0] {
        let slot = with_slot(&gusset(60.0, cut), ([-12.0, -1.5], [12.0, 1.5]), 14.0);
        let base = signature(&rated(&slot, up, 0.0));
        for deg in TURNS {
            let a = rated(&slot, up, deg);
            let narrow = a
                .report
                .findings
                .iter()
                .find(|f| f.rule_id == "MACH-DEEP-NARROW");
            if !narrow.is_some_and(|f| f.what.contains("3.0 mm")) {
                let what = narrow.map(|f| &f.what);
                fails.push(format!("gusset cut {cut}, slot, at {deg}: {what:?}"));
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
        let hole = with_hole(&gusset(60.0, cut), 8.0, 15.0);
        let base = signature(&rated(&hole, up, 0.0));
        for deg in TURNS {
            let a = rated(&hole, up, deg);
            for f in a.report.findings.iter() {
                if f.what.contains("hole axis") {
                    fails.push(format!("gusset cut {cut}, hole, at {deg}: {}", f.what));
                }
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The same for the three plates whose 45 degree sides would turn the direction of the part: the
/// corner chamfers longer than the sides that are left, the two points with short side walls, and
/// the point with side walls under 3 mm (CamCraftLabs#1255). The slot along X keeps its width and
/// its finding; the hole square to the side gets no odd angle.
#[test]
fn the_plates_with_45_degree_sides_keep_their_hole_and_slot() {
    let up = &[[0.0, 0.0, 1.0]];
    let mut fails = Vec::new();
    let outlines: [(&str, Vec<P>); 3] = [
        ("chamfered", chamfered(60.0, 60.0, [18.0; 4])),
        ("two points", two_points(24.0, 60.0)),
        ("pointed", pointed(100.0, 2.0)),
    ];
    for (name, outline) in outlines {
        let slot = with_slot(&outline, ([-10.0, -1.5], [10.0, 1.5]), 14.0);
        let base = signature(&rated(&slot, up, 0.0));
        for deg in TURNS {
            let a = rated(&slot, up, deg);
            let narrow = a
                .report
                .findings
                .iter()
                .find(|f| f.rule_id == "MACH-DEEP-NARROW");
            if !narrow.is_some_and(|f| f.what.contains("3.0 mm")) {
                let what = narrow.map(|f| &f.what);
                fails.push(format!("{name}, slot, at {deg}: {what:?}"));
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
        let hole = with_hole(&outline, 8.0, 15.0);
        let base = signature(&rated(&hole, up, 0.0));
        for deg in TURNS {
            let a = rated(&hole, up, deg);
            for f in a.report.findings.iter() {
                if f.what.contains("hole axis") {
                    fails.push(format!("{name}, hole, at {deg}: {}", f.what));
                }
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The `outline` turned so that its side `k` is the first one, along X and looking to -Y, as
/// `with_hole` expects.
fn from_side(outline: &[P], k: usize) -> Vec<P> {
    let n = outline.len();
    let (a, b) = (outline[k], outline[(k + 1) % n]);
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let long = x.hypot(y);
    let (c, s) = (x / long, y / long);
    (0..n)
        .map(|i| outline[(k + i) % n])
        .map(|p| [c * p[0] + s * p[1], c * p[1] - s * p[0]])
        .collect()
}

/// A corner cut is an outer wall too, but a hole square to it needs the part tilted: the part keeps
/// the direction of its long sides, and the hole keeps its odd angle at every turn. One cut, a cut
/// at 20 degrees, two cuts beside each other, two opposite each other, and four, up to the size
/// where the cuts are longer than the short sides that are left, also with an open slot in the sides,
/// on a long plate where the opposite cuts lie past each other or nearly so, and on a plate thinner
/// than a vise needs (CamCraftLabs#1255).
#[test]
fn a_hole_square_to_a_corner_cut_keeps_its_odd_angle() {
    let along = [[0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
    let (x, y, b) = (50.0, 40.0, 50.0);
    let a = b * 20f64.to_radians().tan();
    let one = |a: f64, b: f64| vec![[a - x, -y], [x, -y], [x, y], [-x, y], [-x, b - y]];
    let two = |c: f64| {
        vec![
            [c - x, -y],
            [x - c, -y],
            [x, c - y],
            [x, y],
            [-x, y],
            [-x, c - y],
        ]
    };
    let apart = |c: f64| {
        vec![
            [c - x, -y],
            [x, -y],
            [x, y - c],
            [x - c, y],
            [-x, y],
            [-x, c - y],
        ]
    };
    let four = |c: f64| chamfered(100.0, 80.0, [c; 4]);
    let square = || chamfered(100.0, 100.0, [20.0; 4]);
    let long = |x: f64, y: f64, c: f64| chamfered(x, y, [c; 4]);
    // The sides of `chamfered` that are not cuts, the two along X first.
    let all = [0, 4, 2, 6];
    let slots = |o: Vec<P>, sides: &[usize], deep: f64| slotted(&o, sides, 10.0, deep);
    let mut fails = Vec::new();
    for (name, outline, deg_off) in [
        ("one cut", one(30.0, 30.0), "45.0 deg"),
        ("one cut at 20 degrees", one(a, b), "20.0 deg"),
        ("two cuts", two(25.0), "45.0 deg"),
        ("two large cuts", two(39.0), "45.0 deg"),
        ("two opposite cuts", apart(30.0), "45.0 deg"),
        ("four cuts", four(20.0), "45.0 deg"),
        ("four large cuts", four(25.0), "45.0 deg"),
        ("a square", square(), "45.0 deg"),
        // A slot leaves each side in two faces, both shorter than a cut: they count together.
        ("slots all round", slots(square(), &all, 12.0), "45.0 deg"),
        ("slots, 100 x 80", slots(four(25.0), &all, 8.0), "45.0 deg"),
        (
            "slots, long sides",
            slots(four(26.0), &all[..2], 8.0),
            "45.0 deg",
        ),
        // Opposite cuts lie past each other, or are opposite each other for a few mm only.
        ("long, 200 x 100", long(200.0, 100.0, 38.0), "45.0 deg"),
        ("long, 150 x 90", long(150.0, 90.0, 30.0), "45.0 deg"),
        ("long, 100 x 50", long(100.0, 50.0, 19.0), "45.0 deg"),
        ("long, 160 x 100", long(160.0, 100.0, 33.0), "45.0 deg"),
        ("long, 160 x 100, 31", long(160.0, 100.0, 31.0), "45.0 deg"),
        ("thin", long(70.0, 56.0, 4.2), "45.0 deg"),
        ("thin, large cuts", four(25.0), "45.0 deg"),
        ("thin, long", long(200.0, 100.0, 38.0), "45.0 deg"),
    ] {
        let thin = name.starts_with("thin");
        let (high, hole) = if thin {
            (2.8, [1.1, 4.0])
        } else {
            (20.0, [8.0, 15.0])
        };
        let outline = from_side(&outline, outline.len() - 1);
        let b = hole_in_high(&outline, &ears(&outline), high, hole);
        for directions in [&along[..1], &along[..]] {
            let base = signature(&rated(&b, directions, 0.0));
            for deg in TURNS {
                let a = rated(&b, directions, deg);
                let holes = a.report.findings.iter().map(|f| &f.what);
                let holes: Vec<&String> = holes.filter(|w| w.contains("hole axis")).collect();
                if holes.len() != 1 || !holes[0].contains(deg_off) {
                    let n = directions.len();
                    fails.push(format!("{name}, {n} directions, at {deg}: {holes:?}"));
                }
                fails.extend(compare(&base, &signature(&a), deg));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// A regular hexagon or octagon with a hole square to one of its flats: all pairs of flats are
/// equal, but the hole takes area away from its own flat, so another pair gives the direction of
/// the part; the hole is square to the part itself and gets no odd angle at any turn, with the
/// tool from the top, from the top and bottom, or from the six sides (CamCraftLabs#1255).
#[test]
fn a_polygon_hole_square_to_its_flat_gets_no_odd_angle() {
    let six: [V; 6] = [
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let mut fails = Vec::new();
    for (name, n) in [("hexagon", 6usize), ("octagon", 8)] {
        for wide in [56.0, 80.0, 120.0] {
            let b = with_hole(&polygon(n, wide), 8.0, 12.0);
            for directions in [&six[..1], &six[..2], &six[..]] {
                let base = signature(&rated(&b, directions, 0.0));
                for deg in TURNS {
                    let a = rated(&b, directions, deg);
                    for f in a.report.findings.iter() {
                        if f.what.contains("hole axis") {
                            let sides = directions.len();
                            fails.push(format!(
                                "{name} {wide}, {sides} directions, at {deg}: {}",
                                f.what
                            ));
                        }
                    }
                    fails.extend(compare(&base, &signature(&a), deg));
                }
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
