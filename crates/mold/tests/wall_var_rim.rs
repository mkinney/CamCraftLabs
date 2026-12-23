//! MOLD-WALL-VAR (CamCraftLabs#1068): the rim of a box and the bead of a cup are not main walls;
//! a rim at least as wide as the nominal wall is a wall of its own. The sweep counts the runs whose
//! reported range ends outside the wall and the floor.
//! Provenance: our own test geometry; the issue's example box is CamCraftLabs#1068's.
#[allow(dead_code)] // The ledges are for `wall_var_ledge.rs`.
mod rim_parts;

use machinability::brep::Brep;
use mold::Settings;
use rim_parts::{rimmed_box, rimmed_cup};

/// The measured texts of the MOLD-WALL-VAR findings of a part.
fn measured(part: &Brep, material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

/// The two ends of a measured text: "variation 30.1 % (1.50 to 1.95 mm, nominal wall 1.50 mm)".
fn ends(measure: &str) -> (f64, f64) {
    let part = measure.split('(').nth(1).unwrap_or("");
    let nums: Vec<f64> = part
        .split(['(', ')', ','])
        .flat_map(|w| w.split(" to "))
        .filter_map(|w| w.split(' ').next().and_then(|t| t.parse().ok()))
        .collect();
    (nums[0], nums[1])
}

/// True when a run of the sweep is wrong: a finding whose range ends outside the wall and the
/// floor, or no finding where the wall and the floor differ and the floor is within the rule's
/// reach -- a floor over the thick limit of the nominal wall is MOLD-THICK's, not this rule's
/// (CamCraftLabs#1068).
fn wrong(found: &[String], wall: f64, floor: f64, spacing: f64) -> bool {
    let Some(m) = found.first() else {
        return (wall - floor).abs() > 1e-9 && floor <= wall / 0.6 + spacing / 2.0 + 0.01;
    };
    let (lo, hi) = ends(m);
    let near = |x: f64| (x - wall).abs() < 0.01 || (x - floor).abs() < 0.01;
    !near(lo) || !near(hi)
}

#[test]
fn the_rim_of_the_issue_box_is_not_a_wall() {
    // The issue's example: 45 x 45 x 15, wall 3.3, floor 5, rim 1.4 wide and 2.45 high. On the
    // closed mesh main gives 54.3 % (2.45 to 5.00 mm) at 1, 0.5 and 0.25 mm: the height of the rim
    // for a wall. The right answer is 3.30 to 5.00, the wall and the floor, at every spacing. The
    // nominal is the median wall measure, as on main: the floor has more samples than the walls,
    // so the median lands on the rim-and-wall measure, 4.70 mm, between them (main gives the same
    // nominal; the 3.30 mm of the older test mesh came from its inverted and missing triangles).
    let part = rimmed_box(45.0, 15.0, 3.3, 5.0, 1.4, 2.45);
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        let found = measured(&part, "pp", spacing);
        assert_eq!(
            found,
            vec!["variation 36.2 % (3.30 to 5.00 mm, nominal wall 4.70 mm)".to_string()],
            "{spacing}"
        );
    }
}

#[test]
fn the_mesh_check_finds_a_hole_an_overlap_and_a_turned_triangle() {
    // The parts above are checked closed when they are built; the check itself must refuse the
    // faults of the older test meshes (review of CamCraftLabs#1080).
    let good = rimmed_box(45.0, 15.0, 3.3, 5.0, 1.4, 2.45);
    let volume = 45.0 * 45.0 * 12.55 + 4.0 * 23.9 * 23.9 * 2.45 - 4.0 * 19.2 * 19.2 * 10.0;
    let refused =
        |b: Brep| std::panic::catch_unwind(|| rim_parts::assert_closed(&b, volume)).is_err();
    let mut hole = good.clone();
    hole.faces.pop();
    assert!(refused(hole), "a hole");
    let mut overlap = good.clone();
    let mut again = overlap.faces[0].clone();
    again.id = overlap.faces.len();
    overlap.faces.push(again);
    assert!(refused(overlap), "an overlap");
    let mut turned = good.clone();
    // The old winding fix: the quad (0, 2, 1, 3), two triangles that overlap and leave a hole.
    turned.faces[0].triangles = vec![[0, 2, 1], [0, 1, 3]];
    assert!(refused(turned), "a turned quad");
}

#[test]
fn the_floor_of_a_blind_hole_is_a_wall() {
    // A block 16 x 16 x 14 with a blind hole 4 mm across and 12 deep (the MOLD-CORE-PIN test part
    // of CamCraftLabs#610): the floor of the hole is narrower than the 6 mm walls round it, but the
    // part goes on past its edge under them, so its 2 mm is a wall, not the height of a ledge. Main
    // reports 2.00 mm to the walls; the first rim rule lost it (review of CamCraftLabs#1080).
    let path = format!(
        "{}/../../data/mold/test-parts/pin_blind_deep.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("the part reads");
    let part = Brep::from_json(&text).expect("the part parses");
    for spacing in [2.0, 1.0, 0.5] {
        let found = measured(&part, "pp", spacing);
        assert_eq!(found.len(), 1, "{spacing}: {found:?}");
        assert!(found[0].contains("(2.00 to 6."), "{spacing}: {found:?}");
    }
}

#[test]
fn the_bead_of_a_cup_is_not_a_wall() {
    // A cup with 1.5 mm wall and floor, 15 mm radius and height, a bead 1.2 mm wide and 1.95 high.
    // Main reports 30.1 % (1.50 to 1.95 mm) at every spacing: the height of the bead for a wall.
    // The bead is narrower than the wall, so its height is not a wall and the cup gives nothing.
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        let found = measured(&rimmed_cup(15.0, 15.0, 1.5, 1.5, 1.2, 1.95), "pp", spacing);
        assert!(found.is_empty(), "{spacing}: {found:?}");
    }
}

#[test]
fn a_rim_as_wide_as_the_wall_is_a_wall_of_its_own() {
    // A rim 2.5 mm wide on a 2 mm wall: wider than the nominal wall, it is a shelf the part stands
    // on, not a ledge (the decision of CamCraftLabs#1068). Its height counts as a wall, so the
    // range runs from the rim's height to the floor.
    let found = measured(&rimmed_box(30.0, 15.0, 2.0, 3.0, 2.5, 1.5), "pp", 1.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("1.50 to 3.00 mm"), "{found:?}");
}

#[test]
fn a_rim_exactly_as_wide_as_the_wall_is_a_wall_of_its_own() {
    // A rim 2 mm wide on a 2 mm wall and floor: exactly the nominal wall, so a wall of its own by
    // the rule, though its least chord comes out a hair under 2 mm in floating point (review of
    // CamCraftLabs#1080 at fd60e8eb). Main and the rule give 25.0 % (1.50 to 2.00 mm).
    for spacing in [1.0, 0.5] {
        let found = measured(&rimmed_box(30.0, 15.0, 2.0, 2.0, 2.0, 1.5), "pp", spacing);
        assert_eq!(found.len(), 1, "{spacing}: {found:?}");
        assert!(found[0].contains("1.50 to 2.00 mm"), "{spacing}: {found:?}");
    }
}

#[test]
fn the_width_of_a_rim_does_not_depend_on_how_the_part_is_turned() {
    // A rim 1.99 mm wide on a 2 mm wall is narrower than the wall, so its height is no wall. The
    // width was measured in directions fixed to the axes, up to 0.9 % too wide on a turned part
    // (review of CamCraftLabs#1080 at 1c085261).
    for degrees in [0.0_f64, 7.5, 20.0, 41.0] {
        let (s, c) = degrees.to_radians().sin_cos();
        let turn = |v: [f64; 3]| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
        let mut part = rimmed_box(30.0, 15.0, 2.0, 2.0, 1.99, 1.5);
        for f in &mut part.faces {
            f.normal = turn(f.normal);
            for v in &mut f.vertices {
                *v = turn(*v);
            }
        }
        for spacing in [1.0, 0.5] {
            let found = measured(&part, "pp", spacing);
            assert!(found.is_empty(), "{degrees} at {spacing}: {found:?}");
        }
    }
}

/// A sweep of the runs that were wrong on main: boxes and cups with a rim narrower than the wall,
/// two resins and three spacings. A run is wrong when its range ends outside the wall and the
/// floor, or when the wall and the floor differ and there is no finding.
fn sweep(
    boxes: &[(f64, f64, f64, f64, f64, f64)],
    cups: &[(f64, f64, f64, f64)],
    materials: &[&str],
    spacings: &[f64],
) -> Vec<String> {
    let mut bad = Vec::new();
    for &(s, h, w, f, rw, rh) in boxes {
        let part = rimmed_box(s, h, w, f, rw, rh);
        for m in materials {
            for &sp in spacings {
                let found = measured(&part, m, sp);
                if wrong(&found, w, f, sp) {
                    bad.push(format!(
                        "box {s}x{s}x{h} w{w} f{f} rim {rw}x{rh} {m} at {sp}: {found:?}"
                    ));
                }
            }
        }
    }
    for &(r, w, bw, bh) in cups {
        let part = rimmed_cup(r, r, w, w, bw, bh);
        for m in materials {
            for &sp in spacings {
                let found = measured(&part, m, sp);
                if wrong(&found, w, w, sp) {
                    bad.push(format!(
                        "cup r{r} w{w} bead {bw}x{bh} {m} at {sp}: {found:?}"
                    ));
                }
            }
        }
    }
    bad
}

/// A few boxes and cups at 1 mm and half a mm, in debug as well: the shape of the rule holds over
/// the sweep, not only on the two parts above.
#[test]
fn a_few_rimmed_boxes_and_cups_are_not_walls() {
    let boxes = [
        (30.0, 15.0, 2.0, 3.0, 0.8, 1.2),
        (45.0, 15.0, 3.0, 5.0, 1.6, 2.45),
        (60.0, 20.0, 2.0, 3.0, 1.2, 2.0),
    ];
    let cups = [(15.0, 1.5, 1.2, 1.95), (25.0, 2.5, 1.6, 1.2)];
    let bad = sweep(&boxes, &cups, &["pp"], &[1.0, 0.5]);
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}

/// Every box and cup of the grid, at 2, 1 and 0.5 mm. A debug build needs over half an hour, so
/// only a release build runs it (or `--include-ignored`); the few runs above run in both.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow in a debug build")]
fn the_sweep_of_rimmed_boxes_and_cups_is_right() {
    let mut boxes = Vec::new();
    for s in [30.0, 45.0, 60.0] {
        for w in [2.0, 3.0] {
            for f in [3.0, 5.0] {
                // A floor over the thick limit of the nominal wall is MOLD-THICK's, not this
                // rule's; with it out of reach the wall measure through the rim (w + rw), a real
                // thickness at the height of the rim, can be the thick end (CamCraftLabs#1068).
                if f > w / 0.6 + 1.0 {
                    continue;
                }
                for rw in [0.8, 1.2, 1.6] {
                    if rw < w {
                        for rh in [1.2, 2.0, 2.45] {
                            boxes.push((s, 15.0, w, f, rw, rh));
                        }
                    }
                }
            }
        }
    }
    let mut cups = Vec::new();
    for r in [15.0, 20.0, 25.0] {
        for w in [1.5, 2.0, 2.5] {
            for bw in [0.8, 1.2, 1.6] {
                if bw < w {
                    for bh in [1.2, 1.95] {
                        cups.push((r, w, bw, bh));
                    }
                }
            }
        }
    }
    let bad = sweep(&boxes, &cups, &["pp", "abs"], &[2.0, 1.0, 0.5]);
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}
