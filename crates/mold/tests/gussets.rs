//! Gussets (MOLD-GUSSET, CamCraftLabs#624), on the test parts of data/mold/test-parts
//! (tools/mold-parts/make_parts_gussets.py): an ABS plate 60 x 40 x 2 with a solid boss D10,
//! 15 mm high, in the middle and four gussets 4 mm long on the plate: 1.2 mm thick and 14 mm
//! high with R1 rounds to the boss (`gusset_ok`), one 15 mm high and flush with the boss top
//! (`gusset_tall`), one 2 mm thick (`gusset_thick`), one with a sharp corner at the boss
//! (`gusset_sharp`). The `gusset_wall` parts have one gusset on a 15 mm wall at the end of a floor.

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

fn gussets(c: &mold::Check) -> Vec<&Finding> {
    of(c, "MOLD-GUSSET")
}

fn costly(c: &mold::Check) -> Vec<&Finding> {
    gussets(c)
        .into_iter()
        .filter(|f| f.severity == Severity::Costly)
        .collect()
}

fn corners(c: &mold::Check) -> Vec<&Finding> {
    gussets(c)
        .into_iter()
        .filter(|f| f.what.contains("inside corner"))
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
fn a_gusset_in_proportion_gives_no_costly_finding_and_no_rib_finding() {
    let c = check("gusset_ok");
    assert!(costly(&c).is_empty(), "{}", listing(&c));
    assert!(of(&c, "MOLD-RIB").is_empty(), "{}", listing(&c));
    // 1.2 mm of a 2 mm wall is 0.6: a note for each of the four gussets, and nothing else
    let g = gussets(&c);
    assert_eq!(g.len(), 4, "{}", listing(&c));
    for f in g {
        assert_eq!(f.severity, Severity::Note, "{}", f.what);
        assert!(f.what.contains("thickness ratio 0.60"), "{}", f.what);
        assert!(f.what.contains("height ratio 0.93"), "{}", f.what);
    }
}

#[test]
fn the_rounded_corner_to_the_boss_gives_no_corner_note() {
    let c = check("gusset_ok");
    assert!(corners(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn a_gusset_flush_with_the_top_of_its_boss_is_a_costly_height_finding() {
    let c = check("gusset_tall");
    let f = costly(&c);
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert!(f[0].what.contains("15.0 mm high"), "{}", f[0].what);
    assert!(f[0].what.contains("height ratio 1.00"), "{}", f[0].what);
    let limit = f[0].why.limit.clone().unwrap_or_default();
    assert!(
        limit.contains("95 %") && limit.contains("14.2 mm"),
        "{limit}"
    );
    assert!(of(&c, "MOLD-RIB").is_empty(), "{}", listing(&c));
}

#[test]
fn a_gusset_as_thick_as_the_wall_is_a_costly_thickness_finding() {
    let c = check("gusset_thick");
    let f = costly(&c);
    assert_eq!(f.len(), 1, "{}", listing(&c));
    assert!(f[0].what.contains("2.00 mm thick"), "{}", f[0].what);
    assert!(f[0].what.contains("thickness ratio 1.00"), "{}", f[0].what);
    let limit = f[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("0.667 x the wall"), "{limit}");
    assert!(of(&c, "MOLD-RIB").is_empty(), "{}", listing(&c));
}

#[test]
fn a_sharp_inside_corner_at_the_boss_is_a_note_with_the_corner_radius() {
    let c = check("gusset_sharp");
    let n = corners(&c);
    assert_eq!(n.len(), 1, "{}", listing(&c));
    assert_eq!(n[0].severity, Severity::Note);
    let limit = n[0].why.limit.clone().unwrap_or_default();
    assert!(
        limit.contains("1.00 mm") && limit.contains("MOLD-CORNER"),
        "{limit}"
    );
    assert!(costly(&c).is_empty(), "{}", listing(&c));
    assert!(n[0].suggestions[0].fix.contains("Round the corner"));
}

#[test]
fn every_finding_carries_the_ratios_the_tip_and_the_source() {
    for name in ["gusset_ok", "gusset_tall", "gusset_thick", "gusset_sharp"] {
        let c = check(name);
        for f in gussets(&c) {
            assert!(f.what.contains("height ratio"), "{}", f.what);
            assert!(f.what.contains("thickness ratio"), "{}", f.what);
            assert!(f.why.text.contains("2 x the wall"), "{}", f.why.text);
            assert!(f.why.text.contains("a tip, not a limit"), "{}", f.why.text);
            let doc = f.why.source.document.clone().unwrap_or_default();
            assert!(doc.contains("EMME361"), "{doc}");
        }
        assert_eq!(c.marks.len(), c.report.findings.len());
    }
}

#[test]
fn a_gusset_on_a_wall_gives_the_same_result_wherever_the_part_sits() {
    for name in ["gusset_wall", "gusset_wall_far"] {
        let c = check(name);
        let f = costly(&c);
        assert_eq!(f.len(), 1, "{name}: {}", listing(&c));
        assert!(f[0].what.contains("14.9 mm high"), "{}", f[0].what);
        assert!(f[0].what.contains("height ratio 0.99"), "{}", f[0].what);
        assert!(of(&c, "MOLD-RIB").is_empty(), "{name}: {}", listing(&c));
    }
}

#[test]
fn a_chamfer_on_the_wall_top_does_not_lower_the_braced_height() {
    let c = check("gusset_wall_chamfer");
    assert!(costly(&c).is_empty(), "{}", listing(&c));
    let g = gussets(&c);
    assert!(!g.is_empty(), "{}", listing(&c));
    for f in g {
        assert!(f.what.contains("height ratio 0.93"), "{}", f.what);
    }
}
