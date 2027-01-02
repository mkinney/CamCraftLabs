//! The rating does not depend on how the part is turned about the vertical axis of its setup
//! (CamCraftLabs#1212): every stored part, turned 30 and 45 degrees about Z, gets the same rules,
//! the same severities and the same score as the same part lying straight. So do a plate with
//! turned pockets at other angles, and parts whose tool comes from a side and turns with them.
//! Provenance: our own geometry over the stored B-reps of `data/` and a plate built here, against
//! the crate's own analysis.

mod common;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/plates.rs"]
mod plates;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use machinability::brep::Brep;
use machinability::geom::dot;
use machinability::plan::Hold;
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, analyze, drafts};
use plates::{gusset, plate, pocketed, pointed, taper};
use shapes::tray;
use turned::{about_z, compare, from, has, rated, signature, turn};

/// Every `*.brep.json` under `dir`, in order.
fn stored(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            stored(&p, out);
        } else if p.extension().is_some_and(|x| x == "json")
            && p.to_string_lossy().ends_with(".brep.json")
        {
            out.push(p);
        }
    }
}

#[test]
fn turned_parts_rate_as_straight() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    stored(&root, &mut paths);
    paths.sort();
    assert!(
        paths.len() >= 100,
        "only {} stored parts under {}",
        paths.len(),
        root.display()
    );
    let s = Settings::default();
    let mut fails: Vec<String> = Vec::new();
    for path in &paths {
        let text =
            std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let b = Brep::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let base = signature(&analyze(path.to_string_lossy().as_ref(), &b, &s).expect("analysis"));
        for deg in [30.0, 45.0] {
            let turned = turn(&b, deg);
            let got = signature(
                &analyze(path.to_string_lossy().as_ref(), &turned, &s).expect("analysis"),
            );
            if let Some(why) = compare(&base, &got, deg) {
                fails.push(format!("{}: {why}", path.display()));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The part laid on its side: its top looks to +X.
fn on_its_side(b: &Brep) -> Brep {
    common::transform(b, |v| [v[2], v[1], -v[0]], false)
}

/// The walls of the deep pockets have more area than the outer sides of the plate. The plate
/// lies straight all the same: its outer sides are the stock, and there is a face to hold it by.
#[test]
fn pocket_walls_do_not_turn_the_stock() {
    for angle in [0.0, 20.0, 30.0, 45.0] {
        let a = analyze("plate", &pocketed(angle, 15.0), &Settings::default()).expect("analysis");
        assert!(
            !has(&a, "MACH-HOLD"),
            "pockets turned {angle}: score {}",
            a.score
        );
    }
}

/// Each slanted side of these tapers has more area than the two ends together. The plate still
/// lies along its ends: a vise closes on them, and both sides lean by half the taper for a tool from
/// the sides. The side of a tool from the top cuts them as they are (CamCraftLabs#1639).
#[test]
fn a_tapered_plate_lies_along_its_ends() {
    let up = &[[0.0, 0.0, 1.0]];
    let mut fails: Vec<String> = Vec::new();
    for (long, wide, narrow) in [
        (100.0, 40.0, 30.0),
        (90.0, 40.0, 20.0),
        (100.0, 60.0, 30.0),
        (80.0, 30.0, 25.0),
        (100.0, 30.0, 40.0),
    ] {
        let b = plate(&taper(long, wide, narrow), false);
        let lean = ((wide - narrow) / 2.0 / long).atan().to_degrees().abs();
        let lean = format!("{lean:.1} deg");
        let base = signature(&rated(&b, up, 0.0));
        for deg in [0.0, 7.0, 30.0, 45.0, 73.0, 90.0] {
            let a = rated(&b, up, deg);
            let on_ends = matches!(&a.setup_plan[0].hold,
                Hold::Vise { faces } | Hold::WideVise { faces, .. }
                    if faces.contains(&2) && faces.contains(&4));
            let from_sides = rated(&b, &six_axes()[2..], deg);
            let odd = from_sides.report.findings.iter();
            let odd: Vec<&str> = odd
                .filter(|f| f.rule_id == "MACH-ODD-ANGLE")
                .map(|f| f.what.as_str())
                .collect();
            let right = !odd.is_empty() && odd.iter().all(|w| w.contains(&lean));
            if !on_ends || !right || has(&a, "MACH-ODD-ANGLE") {
                let plan = &a.setup_plan_text;
                fails.push(format!(
                    "{long} x {wide}/{narrow} at {deg}: {plan}; {odd:?}"
                ));
            }
            fails.extend(compare(&base, &signature(&a), deg));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The two sides of the point are square to each other and have more area than the base and the two
/// parallel sides together. The vise closes on the parallel sides all the same, and with a deep
/// pocket and only a small foot there is no false MACH-HOLD.
#[test]
fn a_pointed_plate_is_held_on_its_parallel_sides() {
    let up = &[[0.0, 0.0, 1.0]];
    let mut fails: Vec<String> = Vec::new();
    let sizes = [(100.0, 5.0), (100.0, 10.0), (100.0, 20.0), (60.0, 8.0)];
    for (wide, side) in sizes.into_iter().chain([(100.0, 40.0)]) {
        for foot in [false, true] {
            let b = plate(&pointed(wide, side), foot);
            let base = signature(&rated(&b, up, 0.0));
            for deg in [0.0, 17.0, 30.0, 45.0, 73.0, 90.0] {
                let a = rated(&b, up, deg);
                let hold = &a.setup_plan[0].hold;
                // With a foot, its walls come after the five sides of the plate.
                let on_sides = matches!(hold,
                    Hold::Vise { faces } | Hold::WideVise { faces, .. }
                        if faces.contains(&2) && faces.contains(&5));
                if !on_sides || has(&a, "MACH-HOLD") {
                    let plan = &a.setup_plan_text;
                    fails.push(format!("{wide}/{side}, foot {foot}, at {deg}: {plan}"));
                }
                fails.extend(compare(&base, &signature(&a), deg));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// Two faces that a vise can close on come before two larger ones that are square to each other: a
/// taper with 45 degree sides, and the same shape lying on its legs, a gusset with a cut corner.
#[test]
fn parallel_faces_come_before_square_ones() {
    let up = &[[0.0, 0.0, 1.0]];
    for (name, outline) in [
        ("taper", taper(45.0, 100.0, 10.0)),
        ("gusset", gusset(60.0, 5.0)),
    ] {
        let b = plate(&outline, true);
        for deg in [0.0, 17.0, 45.0, 73.0] {
            let a = rated(&b, up, deg);
            let plan = &a.setup_plan_text;
            let held = matches!(&a.setup_plan[0].hold, Hold::Vise { faces }
                if faces.contains(&2) && faces.contains(&4));
            assert!(held && !has(&a, "MACH-HOLD"), "{name} at {deg}: {plan}");
        }
    }
}

/// A tapered plate with a deep pocket and only a small foot to sit on: without the vise on its ends there
/// is no way left to hold it, a false MACH-HOLD.
#[test]
fn a_tapered_plate_on_a_small_foot_can_be_held() {
    for deg in [0.0, 17.0, 45.0] {
        let b = plate(&taper(100.0, 60.0, 40.0), true);
        let a = rated(&b, &[[0.0, 0.0, 1.0]], deg);
        assert!(!has(&a, "MACH-HOLD"), "turned {deg}: score {}", a.score);
    }
}

/// The tool misses exactly 2 % of one pocket wall of this plate, the most that is no undercut:
/// the rounding of a turn must not decide.
#[test]
fn a_wall_at_the_undercut_bound_rates_the_same_at_every_turn() {
    let b = plate(&taper(80.0, 80.0, 50.0), true);
    let up = &[[0.0, 0.0, 1.0]];
    let base = signature(&rated(&b, up, 0.0));
    let turns = [-1e-12, 7.0, 30.0, 45.0, 73.0, 90.0];
    let fails = turns.map(|deg| compare(&base, &signature(&rated(&b, up, deg)), deg));
    let fails: Vec<String> = fails.into_iter().flatten().collect();
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// At no turn does rounding choose between the sides of the plate and the walls of its pockets.
#[test]
fn a_plate_with_turned_pockets_rates_the_same_at_every_turn() {
    let b = pocketed(20.5, 9.0);
    let mut fails: Vec<String> = Vec::new();
    for directions in [
        &[[0.0, 0.0, 1.0]][..],
        &[[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]][..],
    ] {
        let base = signature(&rated(&b, directions, 0.0));
        for deg in [7.0, 10.0, 13.0, 25.0, 30.0, 45.0, 60.0, 77.0] {
            fails.extend(compare(&base, &signature(&rated(&b, directions, deg)), deg));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The tool comes from the side that the slot opens to. A turn of -1e-12 degrees is a straight
/// part with rounding in its normals.
#[test]
fn a_tool_from_a_side_finds_the_same_when_it_turns_with_the_part() {
    let mut fails: Vec<String> = Vec::new();
    for name in ["deep_slot", "slot_plate"] {
        let path = common::data(&format!("parts/{name}.brep.json"));
        let b = on_its_side(&machinability::reader::load(&path).expect("load"));
        let straight = rated(&b, &[[1.0, 0.0, 0.0]], 0.0);
        assert!(name != "deep_slot" || has(&straight, "MACH-DEEP-NARROW"));
        let base = signature(&straight);
        for deg in [-1e-12, 10.0, 30.0, 45.0, 77.0] {
            let got = signature(&rated(&b, &[[1.0, 0.0, 0.0]], deg));
            fails.extend(compare(&base, &got, deg).map(|why| format!("{name}: {why}")));
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The block of MACH-WASTE follows the side that is up (CamCraftLabs#1663): the tube turned 30
/// degrees about Z, checked from the right, keeps the share of the block the part really rotated
/// so that its right side is up keeps, and the two rate the same.
#[test]
fn the_waste_block_follows_the_side_that_is_up() {
    let path = common::data("parts/thin_tube.brep.json");
    let b = turn(&machinability::reader::load(&path).expect("load"), 30.0);
    let up = [1.0, 0.0, 0.0];
    let side = rated(&b, &[up], 0.0);
    let really =
        analyze(&path, &laid::upright(&b, up), &from(&[[0.0, 0.0, 1.0]])).expect("analysis");
    let (base, got) = (signature(&really), signature(&side));
    if let Some(why) = compare(&base, &got, 0.0) {
        panic!("side vs really rotated: {why}");
    }
    let waste = |a: &Analysis| {
        a.report
            .findings
            .iter()
            .find(|f| f.rule_id == "MACH-WASTE")
            .map(|f| f.what.clone())
    };
    let side_waste = waste(&side);
    assert_eq!(side_waste, waste(&really));
    assert!(side_waste.is_some(), "no MACH-WASTE from the side");
    // The same job written the other way: the part laid with its top to the right, checked from
    // +x, is the part as stored checked from the top, with no waste of the block.
    let from_the_right =
        analyze(&path, &on_its_side(&b), &from(&[[1.0, 0.0, 0.0]])).expect("analysis");
    let from_the_top = analyze(&path, &b, &from(&[[0.0, 0.0, 1.0]])).expect("analysis");
    let (base, got) = (signature(&from_the_top), signature(&from_the_right));
    if let Some(why) = compare(&base, &got, 0.0) {
        panic!("laid from +x vs as stored from top: {why}");
    }
    assert!(!has(&from_the_right, "MACH-WASTE"));
}

/// A drafted wall names the tool direction as the settings give it, not as the part's own frame
/// sees it. The sides of the tray look to its bottom, which looks to -X here.
#[test]
fn a_draft_names_the_tool_direction_of_the_file() {
    let b = on_its_side(&tray(1.0));
    for deg in [0.0, -1e-12, 30.0, 60.0] {
        let d = about_z([-1.0, 0.0, 0.0], deg);
        let found = drafts::faces(&turn(&b, deg), &from(&[d]));
        assert!(!found.is_empty(), "turned {deg}: no drafted wall");
        let named = found.iter().all(|f| dot(f.toward, d) > 1.0 - 1e-9);
        assert!(named, "turned {deg}: {:?}", found[0].toward);
    }
}
