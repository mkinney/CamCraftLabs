//! Boss gaps (MOLD-BOSS-GAP, CamCraftLabs#625), on the test parts of data/mold/test-parts
//! (tools/mold-parts/make_parts_boss_gaps.py): an ABS plate 60 x 40 x 2 with solid bosses D8,
//! 10 mm high. One boss next to a wall 1.5 mm and 4 mm away (limit 3 mm), and 1.5 mm away
//! with a rib that joins it to the wall; two bosses 3 mm and 5 mm apart (limit 4 mm). From
//! make_parts_boss_walls.py: a rib lower than the wall, a second wall with no rib, and a pocket
//! in the boss. From make_parts_boss_dots.py: a row of four dots D1.6, as low lettering and as
//! 10 mm pins.

mod common;

use common::data;
use findings::{Finding, Severity};

fn check(name: &str) -> mold::Check {
    let path = data(&format!("test-parts/{name}.brep.json"));
    mold::check_file(&path, &mold::Settings::default()).expect("check")
}

fn of<'a>(c: &'a mold::Check, rule: &str) -> Vec<&'a Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

fn gaps(c: &mold::Check) -> Vec<&Finding> {
    of(c, "MOLD-BOSS-GAP")
}

fn marks(c: &mold::Check) -> &mold::check::Mark {
    c.marks
        .iter()
        .find(|m| m.rule_id == "MOLD-BOSS-GAP")
        .expect("a mark")
}

fn listing(c: &mold::Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| format!("{} {:?}: {}", f.rule_id, f.severity, f.what))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_boss_1_5_mm_from_the_wall_is_costly_and_marks_boss_and_wall() {
    let c = check("boss_wall_near");
    let g = gaps(&c);
    assert_eq!(g.len(), 1, "{}", listing(&c));
    assert_eq!(g[0].severity, Severity::Costly);
    assert!(g[0].what.contains("1.50 mm from the wall"), "{}", g[0].what);
    let w = &g[0].why;
    assert!(w.measured.as_deref().is_some_and(|m| m.contains("1.50 mm")));
    assert!(w.limit.as_deref().is_some_and(|l| l.contains("3.00 mm")));
    // the boss (four quarter cylinders) and the wall: more than the boss alone
    let m = marks(&c);
    assert!(m.faces.len() >= 5, "{:?}", m.faces);
    // not a merged boss: MOLD-BOSS has no joint finding here
    assert!(
        of(&c, "MOLD-BOSS")
            .iter()
            .all(|f| !f.what.contains("merges into")),
        "{}",
        listing(&c)
    );
}

#[test]
fn a_boss_4_mm_from_the_wall_passes() {
    let c = check("boss_wall_far");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn a_boss_tied_to_the_wall_by_a_rib_passes() {
    let c = check("boss_wall_rib");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn two_bosses_3_mm_apart_are_costly_against_a_limit_of_4_mm() {
    let c = check("boss_pair_near");
    let g = gaps(&c);
    assert_eq!(g.len(), 1, "{}", listing(&c));
    assert_eq!(g[0].severity, Severity::Costly);
    assert!(g[0].what.contains("3.00 mm apart"), "{}", g[0].what);
    let w = &g[0].why;
    assert!(w.measured.as_deref().is_some_and(|m| m.contains("3.00 mm")));
    assert!(w.limit.as_deref().is_some_and(|l| l.contains("4.00 mm")));
    // both bosses are marked: eight quarter cylinders
    let m = marks(&c);
    assert!(m.faces.len() >= 8, "{:?}", m.faces);
}

#[test]
fn a_reversed_boss_axis_does_not_hide_the_pair() {
    // the same geometry: a cylinder's axis may point either way
    let path = data("test-parts/boss_pair_near.brep.json");
    let text = std::fs::read_to_string(path).expect("read");
    let brep: machinability::brep::Brep = serde_json::from_str(&text).expect("brep");
    let mut bosses = mold::bosses::find(&brep);
    assert_eq!(bosses.len(), 2);
    bosses[1].axis = bosses[1].axis.map(|v| -v);
    let rules = mold::rules::rules().expect("rules");
    let hits = mold::boss_gaps::check(&rules, &brep, &bosses, 2.0).expect("check");
    assert_eq!(hits.len(), 1);
}

#[test]
fn two_bosses_5_mm_apart_pass() {
    let c = check("boss_pair_far");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn a_boss_merged_into_the_wall_is_not_reported_twice() {
    // boss_wall_solid (CamCraftLabs#568): the boss runs into the wall, a gap of 0
    let c = check("boss_wall_solid");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
    assert!(!of(&c, "MOLD-BOSS").is_empty(), "{}", listing(&c));
}

#[test]
fn a_rib_lower_than_the_wall_ties_the_boss_to_it() {
    // the wall is one face and the boss stands in front of it, so only the rib excuses the gap
    let c = check("boss_wall_rib_low");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn a_rib_to_one_wall_does_not_hide_the_gap_to_another() {
    let name = "boss_two_walls_rib";
    let text = std::fs::read_to_string(data(&format!("test-parts/{name}.brep.json")));
    let brep: serde_json::Value = serde_json::from_str(&text.expect("read")).expect("json");
    // the second wall's inside face: at y = 7, turned to +Y
    let wall = brep["faces"]
        .as_array()
        .expect("faces")
        .iter()
        .find(|f| f["normal"][1] == 1.0 && f["origin"][1] == 7.0)
        .expect("the second wall")["id"]
        .clone();
    let c = check(name);
    let g = gaps(&c);
    assert_eq!(g.len(), 1, "{}", listing(&c));
    let want = format!("1.50 mm from the wall F{wall},");
    assert!(g[0].what.contains(&want), "{}", g[0].what);
}

#[test]
fn a_pocket_in_the_boss_does_not_hide_the_wall() {
    let c = check("boss_wall_pocket");
    let g = gaps(&c);
    assert_eq!(g.len(), 1, "{}", listing(&c));
    assert!(g[0].what.contains("1.50 mm from the wall"), "{}", g[0].what);
}

#[test]
fn a_row_of_low_dots_is_lettering_and_not_bosses_too_close() {
    let c = check("boss_dots_low");
    assert!(gaps(&c).is_empty(), "{}", listing(&c));
    // the dots are still judged, as one piece of lettering
    assert_eq!(of(&c, "MOLD-TEXT").len(), 1, "{}", listing(&c));
}

#[test]
fn the_same_row_as_10_mm_pins_is_reported() {
    // gaps of 0.9 mm (3 pairs) and 3.4 mm (2 pairs) are under 4 mm; the outer pair is 5.9 mm apart
    let c = check("boss_pins_row");
    assert_eq!(gaps(&c).len(), 5, "{}", listing(&c));
    assert!(of(&c, "MOLD-TEXT").is_empty(), "{}", listing(&c));
}
