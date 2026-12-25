//! A thin post or a tall block as its own piece (CamCraftLabs#1293): the fix speaks where such a
//! piece causes the finding, and is silent on common parts and where nothing is wrong.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;

use common::{data, transform};
use drilled::{Cut, flat, strips};
use machinability::brep::Brep;
use machinability::{Settings, analyze, reader};
use posts::{in_pocket, near_wall, post, stepped};

const PIN: &str = "press in a ground pin";
const BLOCK: &str = "Make the tall block as its own piece";
const PLATE: (f64, f64, f64) = (60.0, 60.0, 5.0);

/// A finding, and whether it advises a pin and a block of its own.
type Told = (String, bool, bool);

fn told_with(b: &Brep, s: &Settings) -> Vec<Told> {
    let a = analyze("part", b, s).expect("analyze");
    let all = a.report.findings.iter().map(|f| {
        let has = |words: &str| f.suggestions.iter().any(|g| g.fix.contains(words));
        (f.rule_id.clone(), has(PIN), has(BLOCK))
    });
    all.collect()
}

fn told(b: &Brep) -> Vec<Told> {
    told_with(b, &Settings::default())
}

/// The advice of the first finding of `rule`: a pin, a block.
fn of(found: &[Told], rule: &str) -> Option<(bool, bool)> {
    found.iter().find(|f| f.0 == rule).map(|f| (f.1, f.2))
}

fn silent(found: &[Told]) -> bool {
    found.iter().all(|f| !f.1 && !f.2)
}

fn waste(pin: bool, block: bool) -> Vec<Told> {
    vec![("MACH-WASTE".to_string(), pin, block)]
}

#[test]
fn a_thin_post_that_turns_the_block_into_chips_is_a_pin() {
    let b = post(PLATE, (3.0, 30.0));
    assert_eq!(told(&b), waste(true, false));
    // The advice costs nothing: 100 less the one costly finding.
    let a = analyze("part", &b, &Settings::default()).expect("analyze");
    assert_eq!(a.score, 92.0);
}

#[test]
fn the_advice_does_not_depend_on_how_the_part_lies() {
    let b = post(PLATE, (3.0, 30.0));
    let (sin, cos) = 0.6_f64.sin_cos();
    let turn = |p: [f64; 3]| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]];
    assert_eq!(told(&transform(&b, turn, false)), waste(true, false));
    let over = transform(&b, |p| [p[0], -p[1], -p[2]], false);
    assert_eq!(of(&told(&over), "MACH-WASTE"), Some((true, false)));
}

#[test]
fn a_post_with_no_finding_gets_no_advice() {
    assert_eq!(told(&post((40.0, 40.0, 10.0), (3.0, 15.0))), []);
    // A short, thick boss is fine as it is.
    assert_eq!(told(&post((40.0, 40.0, 10.0), (12.0, 10.0))), []);
}

#[test]
fn only_a_plain_thin_post_of_a_drill_size_is_a_pin() {
    // Below the smallest practical drill, 3 mm.
    assert_eq!(told(&post(PLATE, (1.0, 30.0))), waste(false, false));
    // Two steps: no ground pin, and too thin for a screw.
    let two = stepped(PLATE, &[(5.0, 20.0), (3.0, 10.0)]);
    assert_eq!(told(&two), waste(false, false));
    // 3.75 x its width: not thin. It is a block then.
    assert_eq!(
        told(&post((80.0, 80.0, 5.0), (8.0, 30.0))),
        waste(false, true)
    );
}

#[test]
fn a_tall_block_on_a_plate_is_made_apart() {
    let tall = shapes::bossed((100.0, 100.0, 8.0), (20.0, 70.0));
    assert_eq!(of(&told(&tall), "MACH-WASTE"), Some((false, true)));
}

#[test]
fn a_part_that_is_mostly_chips_for_another_reason_gets_no_advice() {
    // An upright wall at the edge goes down the side of the plate: it does not stand on it.
    let low = flat([-50.0, 47.0], 4.0, Cut::None);
    let wall = flat([47.0, 50.0], 60.0, Cut::None);
    let found = told(&strips(&[low, wall], 80.0));
    assert!(of(&found, "MACH-WASTE").is_some(), "{found:?}");
    assert!(silent(&found), "{found:?}");
}

#[test]
fn a_thin_post_in_a_narrow_pocket_is_a_pin() {
    let base = (40.0, 40.0, 25.0);
    let found = told(&in_pocket(base, (12.0, 20.0), (4.0, 20.0)));
    let gap = of(&found, "MACH-SMALL-FEATURE");
    assert_eq!(gap, Some((true, false)), "{found:?}");
    // A short, thick boss in the same gap is no pin.
    let found = told(&in_pocket(base, (18.0, 10.0), (10.0, 10.0)));
    assert!(of(&found, "MACH-SMALL-FEATURE").is_some(), "{found:?}");
    assert!(silent(&found), "{found:?}");
}

#[test]
fn a_thin_post_too_close_to_a_wall_is_a_pin() {
    // 1.5 mm to the wall on one side: no tool gets in there, but the pocket is wide.
    let base = (50.0, 50.0, 25.0);
    let found = told(&near_wall(base, (30.0, 20.0), (4.0, 20.0), 11.5));
    let of_rule = found.iter().filter(|f| f.0 == "MACH-UNDERCUT");
    let undercuts: Vec<(bool, bool)> = of_rule.map(|f| (f.1, f.2)).collect();
    // The first is the wall of the pocket, the second is the post.
    assert_eq!(undercuts, [(false, false), (true, false)], "{found:?}");
    // A thick boss as close to the wall is no pin.
    let found = told(&near_wall(base, (30.0, 20.0), (10.0, 20.0), 8.5));
    assert!(of(&found, "MACH-UNDERCUT").is_some(), "{found:?}");
    assert!(silent(&found), "{found:?}");
}

#[test]
fn common_parts_stay_silent() {
    let six = Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    for name in ["small_features", "thin_wall", "sheet_bracket", "odd_hole"] {
        let b = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load");
        for s in [&Settings::default(), &six] {
            let found = told_with(&b, s);
            assert!(!found.is_empty(), "{name}");
            assert!(silent(&found), "{name}: {found:?}");
        }
    }
}
