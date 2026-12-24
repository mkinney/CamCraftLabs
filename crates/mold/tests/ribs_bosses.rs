//! Rib spacing and bosses joined to a wall (CamCraftLabs#568), on the test parts of
//! data/mold/test-parts (tools/mold-parts/make_parts_ribs_bosses.py): two ribs 1 mm thick on a
//! 2 mm plate with centres 3, 5 and 10 mm apart, and a boss that runs into a wall, solid or
//! cored.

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

fn spacing(c: &mold::Check) -> Vec<&Finding> {
    of(c, "MOLD-RIB")
        .into_iter()
        .filter(|f| f.what.contains("apart"))
        .collect()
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
fn ribs_closer_than_twice_the_wall_are_a_costly_finding() {
    let c = check("ribs_close");
    let s = spacing(&c);
    assert_eq!(s.len(), 1, "{}", listing(&c));
    assert_eq!(s[0].severity, Severity::Costly);
    assert!(s[0].what.contains("3.00 mm apart"), "{}", s[0].what);
    let limit = s[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("2 x the wall"), "{limit}");
    // The rib itself is in proportion: no thickness or height finding.
    assert_eq!(of(&c, "MOLD-RIB").len(), 1, "{}", listing(&c));
}

#[test]
fn ribs_between_two_and_three_walls_apart_are_a_note() {
    let c = check("ribs_medium");
    let s = spacing(&c);
    assert_eq!(s.len(), 1, "{}", listing(&c));
    assert_eq!(s[0].severity, Severity::Note);
    assert!(s[0].what.contains("5.00 mm apart"), "{}", s[0].what);
    let limit = s[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("3 x the wall"), "{limit}");
}

#[test]
fn ribs_wide_apart_give_no_spacing_finding() {
    let c = check("ribs_wide");
    assert!(spacing(&c).is_empty(), "{}", listing(&c));
    assert!(of(&c, "MOLD-RIB").is_empty(), "{}", listing(&c));
}

#[test]
fn the_spacing_finding_cites_the_rib_spacing_source() {
    let c = check("ribs_close");
    let s = spacing(&c);
    let doc = s[0].why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("Malloy") && doc.contains("4.33"), "{doc}");
    assert!(s[0].why.text.contains("our own"), "{}", s[0].why.text);
}

#[test]
fn a_solid_boss_merged_into_a_wall_is_a_boss_not_a_thick_section() {
    let c = check("boss_wall_solid");
    assert!(of(&c, "MOLD-THICK").is_empty(), "{}", listing(&c));
    let b = of(&c, "MOLD-BOSS");
    // its wall (a solid D8 boss) and its thick joint with the wall
    assert_eq!(b.len(), 2, "{}", listing(&c));
    assert!(
        b.iter().any(|f| f.what.contains("solid D8.00 boss")),
        "{}",
        listing(&c)
    );
    let joint = b
        .iter()
        .find(|f| f.what.contains("merges into"))
        .unwrap_or_else(|| panic!("{}", listing(&c)));
    let fix = &joint.suggestions[0].fix;
    assert!(fix.contains("rib") && fix.contains("1.2"), "{fix}");
    assert!(
        !fix.contains("distance"),
        "no boss-to-wall distance is invented: {fix}"
    );
}

#[test]
fn a_cored_boss_with_a_thin_joint_is_a_boss_without_a_joint_finding() {
    let c = check("boss_wall_cored");
    assert!(of(&c, "MOLD-THICK").is_empty(), "{}", listing(&c));
    assert!(of(&c, "MOLD-BOSS").is_empty(), "{}", listing(&c));
    let path = data("test-parts/boss_wall_cored.brep.json");
    let brep = machinability::reader::load(&path).expect("part");
    let found = mold::bosses::find(&brep);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0].radius - 3.2).abs() < 1e-6);
    assert_eq!(found[0].hole.map(|h| (h * 10.0).round()), Some(20.0));
    assert!(
        !found[0].joined.is_empty(),
        "the boss is joined to the wall"
    );
}

#[test]
fn a_free_standing_boss_is_not_joined() {
    let brep = machinability::reader::load(&data("parts/boss.brep.json")).expect("part");
    let found = mold::bosses::find(&brep);
    assert_eq!(found.len(), 1);
    assert!(found[0].joined.is_empty(), "{:?}", found[0].joined);
}

/// CamCraftLabs#1112: the medallion's raised center (D24, Z 4.0 to 5.6, its top edge rounded
/// by 1 mm) is a boss 1.6 mm high. The cylinder face alone ends at Z 4.6, so the height must
/// run over the rounded edge to the top face.
#[test]
fn a_boss_with_a_rounded_top_is_as_high_as_its_top() {
    let brep =
        machinability::reader::load(&data("examples/medallion.brep.json")).expect("medallion");
    let found = mold::bosses::find(&brep);
    let center = found
        .iter()
        .find(|b| (b.radius - 12.0).abs() < 1e-6)
        .unwrap_or_else(|| panic!("no D24 boss in {found:?}"));
    assert!(
        (center.height - 1.6).abs() < 1e-6,
        "height {}, expected 1.6",
        center.height
    );
    let c = mold::check_file(
        &data("examples/medallion.brep.json"),
        &mold::Settings::default(),
    )
    .expect("check");
    let b = of(&c, "MOLD-BOSS");
    assert_eq!(b.len(), 1, "{}", listing(&c));
    assert!(b[0].what.contains("1.6 mm high"), "{}", listing(&c));
}

/// CamCraftLabs#1112: a boss with sharp edges keeps its height: the D12 core hole boss on a
/// 2 mm plate stands from Z 2.0 to Z 12.0.
#[test]
fn a_sharp_edged_boss_keeps_its_height() {
    let brep = machinability::reader::load(&data("parts/boss.brep.json")).expect("part");
    let found = mold::bosses::find(&brep);
    assert_eq!(found.len(), 1);
    assert!(
        (found[0].height - 10.0).abs() < 1e-6,
        "height {}, expected 10.0",
        found[0].height
    );
}
