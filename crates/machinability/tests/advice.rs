//! The shop advice in the fixes of findings that exist (CamCraftLabs#1290): each one speaks where
//! the geometry makes it good advice and is silent elsewhere.
//! Provenance: our own tests and our own test parts.

mod common;

use common::data;
use machinability::{Analysis, Settings, analyze_with_brep};

fn run(part: &str, s: &Settings) -> Analysis {
    let file = data(&format!("{part}.brep.json"));
    let read = analyze_with_brep(&file, s);
    read.unwrap_or_else(|e| panic!("{part}: {e}")).1
}

/// Whether each finding of `rule` has a fix with `words`.
fn told(a: &Analysis, rule: &str, words: &str) -> Vec<bool> {
    let all = a.report.findings.iter().filter(|f| f.rule_id == rule);
    all.map(|f| f.suggestions.iter().any(|g| g.fix.contains(words)))
        .collect()
}

fn plain(part: &str) -> Analysis {
    run(part, &Settings::default())
}

fn all(told: &[bool]) -> bool {
    !told.is_empty() && told.iter().all(|t| *t)
}

fn none(told: &[bool]) -> bool {
    !told.is_empty() && told.iter().all(|t| !*t)
}

const DRILL: &str = "Drill most of it away first";
const HALF: &str = "cut half from each side";

#[test]
fn a_deep_slot_is_drilled_first() {
    let a = plain("parts/deep_slot");
    for rule in ["MACH-DEEP-NARROW", "MACH-SLOT-DEPTH", "MACH-DEEP-RADIUS"] {
        assert!(all(&told(&a, rule, DRILL)), "{rule}");
        // The slot has a floor: no cut from the other side.
        assert!(none(&told(&a, rule, HALF)), "{rule}");
    }
    // The ends a drill reaches are the closed ones (CamCraftLabs#1290, the review of #1298).
    for rule in ["MACH-DEEP-NARROW", "MACH-SLOT-DEPTH"] {
        assert!(all(&told(&a, rule, "closed ends")), "{rule}");
    }
}

#[test]
fn a_corner_that_goes_right_through_is_cut_from_both_sides() {
    let a = plain("parts/sheet_holes_channel");
    assert!(all(&told(&a, "MACH-DEEP-RADIUS", HALF)));
    // The inside bend of an open angle is no pocket: nothing to drill away.
    let a = plain("parts/sheet_holes_bad");
    assert!(all(&told(&a, "MACH-DEEP-RADIUS", HALF)));
    assert!(none(&told(&a, "MACH-DEEP-RADIUS", DRILL)));
}

#[test]
fn a_deep_hole_is_pecked_and_its_flat_bottom_is_milled_last() {
    let a = plain("parts/deep_hole");
    assert!(all(&told(&a, "MACH-HOLE-DEEP", "pull out often")));
    let flat = told(&a, "MACH-HOLE-FLAT-BOTTOM", "drill first and stop short");
    assert!(all(&flat));
}

#[test]
fn only_a_blind_hole_is_made_deeper_than_its_pin() {
    let blind = plain("parts/machinability_demo");
    let through = plain("parts/odd_hole");
    let (rule, pin) = ("MACH-HOLE-SIZE", "deeper than the pin");
    for a in [&blind, &through] {
        assert!(all(&told(a, rule, "then ream it to size")));
    }
    assert!(all(&told(&blind, rule, pin)));
    assert!(none(&told(&through, rule, pin)));
    // The words hold for a blind and a through hole of one problem (CamCraftLabs#1290, the review
    // of #1298): the fix asks where the hole is blind, so the through place reads it right.
    assert!(all(&told(&blind, rule, "Where the hole is blind")));
}

#[test]
fn a_through_hole_whose_rim_is_split_is_not_called_blind() {
    // The solidcraft file splits the rim of the through hole into two edges whose middles are not
    // at the end of the hole, so the program cannot prove the hole open (CamCraftLabs#1290, the
    // review of #1298). The pin advice waits for a face that closes an end, so it stays silent.
    let a = plain("solidcraft/odd_hole");
    assert!(all(&told(&a, "MACH-HOLE-SIZE", "then ream it to size")));
    assert!(none(&told(&a, "MACH-HOLE-SIZE", "deeper than the pin")));
}

#[test]
fn a_part_with_holes_is_drilled_before_it_is_hardened() {
    let hard = Settings {
        material: "tool-steel-o1".into(),
        hardened: true,
        ..Settings::default()
    };
    let words = "before it is hardened";
    // One time in a report, however many findings the rule has.
    for part in ["parts/clean", "parts/machinability_demo"] {
        let t = told(&run(part, &hard), "MACH-HARDEN", words);
        assert_eq!(t.iter().filter(|t| **t).count(), 1, "{part}: {t:?}");
    }
    let no_hole = run("fixes/deep_groove", &hard);
    assert!(none(&told(&no_hole, "MACH-HARDEN", words)));
}

#[test]
fn sandblasting_spares_fine_passes_but_not_in_bores() {
    let fine = Settings {
        material: "stainless-304".into(),
        finish_ra: 0.4,
        ..Settings::default()
    };
    let words = "sandblasted";
    let block = run("fixes/deep_groove", &fine);
    assert!(all(&told(&block, "MACH-FINISH", words)));
    // The faces and the bore of this part are findings of their own.
    let holes = told(&run("parts/deep_hole", &fine), "MACH-FINISH", words);
    assert!(holes.contains(&true) && holes.contains(&false), "{holes:?}");
    let loft = plain("parts/loft_boss");
    assert!(all(&told(&loft, "MACH-FREEFORM-FINISH", words)));
}

#[test]
fn thin_parts_get_a_small_end_mill_and_a_part_with_no_hold_two_holes() {
    let words = "not a big face mill";
    let wall = plain("parts/thin_wall");
    assert!(all(&told(&wall, "MACH-THIN-WALL", words)));
    let plate = plain("parts/thin_plate");
    assert!(all(&told(&plate, "MACH-THIN-PART", words)));
    let loose = plain("parts/sheet_holes_bad");
    assert!(all(&told(&loose, "MACH-HOLD", "add two holes, far apart")));
}

#[test]
fn an_easy_part_gets_no_advice() {
    for part in ["parts/clean", "parts/plain_block"] {
        assert!(plain(part).report.findings.is_empty(), "{part}");
    }
}

#[test]
fn the_material_note_says_what_to_take_care_of() {
    let why = |material: &str| {
        let s = Settings {
            material: material.into(),
            ..Settings::default()
        };
        let a = run("parts/clean", &s);
        let mut found = a.report.findings.iter();
        let found = found.find(|f| f.rule_id == "MACH-MATERIAL");
        found.map(|f| f.why.text.clone()).unwrap_or_default()
    };
    for (material, words) in [
        ("copper-c110", "Copper is gummy"),
        ("stainless-303", "Keep the drill feeding"),
        ("stainless-304", "Keep the drill feeding"),
        ("stainless-316", "Keep the drill feeding"),
        ("steel-a36", "mill scale"),
    ] {
        let why = why(material);
        assert!(why.contains(words), "{material}: {why}");
    }
    for material in ["steel-1018", "aluminum-6061"] {
        let why = why(material);
        for words in ["gummy", "Keep the drill feeding", "mill scale"] {
            assert!(!why.contains(words), "{material}: {why}");
        }
    }
}
