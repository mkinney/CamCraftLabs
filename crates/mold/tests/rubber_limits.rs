//! The limits of the molded rubber rules (CamCraftLabs#619), each with a part just past it and one at
//! it: the flat of a round lip, the corner radii, the depth of a hole, and a rounded edge on the
//! parting plane. The parts are from tools/mold-parts/make_parts_rubber.py.

mod common;

use common::data;
use findings::{Finding, Severity};
use mold::Settings;

fn check(name: &str, pull: &str) -> mold::Check {
    let s = Settings {
        process: "rubber".into(),
        material: "rubber".into(),
        pull: mold::settings::parse_pull(pull).expect("pull"),
        ..Settings::default()
    };
    mold::check_file(&data(&format!("test-parts/{name}.brep.json")), &s).expect("check")
}

/// The findings of `rule`, as measure and severity, sorted.
fn measured(c: &mold::Check, rule: &str) -> Vec<(String, Severity)> {
    let of = |f: &Finding| (f.why.measured.clone().unwrap_or_default(), f.severity);
    let found = c.report.findings.iter().filter(|f| f.rule_id == rule);
    let mut out: Vec<_> = found.map(of).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn row(measure: &str, severity: Severity) -> (String, Severity) {
    (measure.to_string(), severity)
}

#[test]
fn a_round_lip_is_judged_by_the_true_width_of_its_flat() {
    // The flat of the ring is in two halves, and it is one lip with one finding.
    let c = check("rubber_ring_sliver", "+z");
    let k = measured(&c, "RUBBER-KNIFE-EDGE");
    assert_eq!(k, [row("flat 0.20 mm", Severity::WillFail)]);
    assert_eq!(c.report.findings.len(), 1);
    let c = check("rubber_ring_flat", "+z");
    assert!(c.report.findings.is_empty());
}

#[test]
fn corner_radii_are_costly_under_0_25_mm_and_a_note_up_to_1_27_mm() {
    let c = check("rubber_pad_corners", "+z");
    // R0.25 is at the limit: possible, so a note. R1.50 passes.
    assert_eq!(
        measured(&c, "RUBBER-CORNER"),
        [
            row("corner radius 0.10 mm", Severity::Costly),
            row("corner radius 0.25 mm", Severity::Note),
            row("corner radius 0.50 mm", Severity::Note),
        ]
    );
    assert_eq!(c.report.findings.len(), 3);
}

#[test]
fn a_rounded_edge_on_the_parting_plane_is_costly_and_one_off_it_is_not() {
    // Pulled along +X, the pad stands on its side x = 0: the rounds R0.10 and R0.25 at that side
    // touch the parting plane, the rounds R0.50 and R1.50 at x = 20 do not.
    let c = check("rubber_pad_corners", "+x");
    assert_eq!(
        measured(&c, "RUBBER-PARTING-EDGE"),
        [
            row("radius 0.10 mm on the parting line", Severity::Costly),
            row("radius 0.25 mm on the parting line", Severity::Costly),
        ]
    );
}

#[test]
fn a_hole_d2_x_5_is_over_twice_its_diameter_deep() {
    let c = check("rubber_grommet_2_5x", "+z");
    assert_eq!(
        measured(&c, "RUBBER-HOLE"),
        [row("depth 2.5 x diameter", Severity::Costly)]
    );
}

#[test]
fn a_rounded_tip_is_a_knife_edge_under_0_25_mm_across() {
    // A small round meets the sides of the lip with no sharp edge. On the straight lip it is a
    // cylinder, on the round lip a torus in two halves, which is one finding.
    for (name, pull) in [("rubber_seal_round", "+y"), ("rubber_ring_round", "+z")] {
        let c = check(&format!("{name}_020"), pull);
        assert_eq!(
            measured(&c, "RUBBER-KNIFE-EDGE"),
            [row("rounded tip 0.20 mm across", Severity::WillFail)],
            "{name}"
        );
        let c = check(&format!("{name}_025"), pull);
        assert!(measured(&c, "RUBBER-KNIFE-EDGE").is_empty(), "{name}");
    }
}

/// Hinge (CamCraftLabs#626) and thread (CamCraftLabs#644) marks are checked for injection only:
/// a rubber check refuses them rather than drop them unchecked.
#[test]
fn hinge_and_thread_marks_are_refused_for_rubber() {
    let part = data("test-parts/rubber_ring_flat.brep.json");
    let rubber = || Settings {
        process: "rubber".into(),
        material: "rubber".into(),
        ..Settings::default()
    };
    let s = Settings {
        hinges: vec![vec![0]],
        ..rubber()
    };
    let e = mold::check_file(&part, &s).expect_err("a hinge mark is refused");
    assert!(e.contains("hinge marks are for injection molding"), "{e}");
    let s = Settings {
        threads: mold::thread::parse_threads("F0:1.5").expect("thread"),
        ..rubber()
    };
    let e = mold::check_file(&part, &s).expect_err("a thread mark is refused");
    assert!(
        e.contains("MOLD-THREAD checks injection molding only"),
        "{e}"
    );
}

#[test]
fn the_round_bottom_edge_of_a_grommet_on_the_parting_plane_is_costly() {
    let c = check("rubber_grommet_round", "+z");
    let found = [row("radius 1.00 mm on the parting line", Severity::Costly)];
    assert_eq!(measured(&c, "RUBBER-PARTING-EDGE"), found);
    // The round narrows below the widest place of the part, so it is an undercut as well.
    assert_eq!(measured(&c, "RUBBER-UNDERCUT").len(), 1);
    assert_eq!(c.report.findings.len(), 2);
    // Pulled the other way, the parting plane is at the square edge of the top.
    let c = check("rubber_grommet_round", "-z");
    assert!(measured(&c, "RUBBER-PARTING-EDGE").is_empty());
}

#[test]
fn part_geometry_catalog_keeps_rendered_measurements_and_falls_back_to_english() {
    let hole = check("rubber_grommet_2_5x", "+z");
    let f = hole
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "RUBBER-HOLE")
        .expect("hole");
    assert!(
        f.what.contains("hole D2.00 x 5.0 mm deep at faces"),
        "{}",
        f.what
    );
    assert!(f.what.ends_with(": 2.5 x its diameter"));
    assert_eq!(f.why.measured.as_deref(), Some("depth 2.5 x diameter"));
    let round = check("rubber_grommet_round", "+z");
    let f = round
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "RUBBER-PARTING-EDGE")
        .expect("parting edge");
    assert!(f.what.contains("the edge of R1.00 at face"));
    assert!(f.what.ends_with("lies on the parting line and is rounded"));
    for (id, english) in mold::catalog::CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("rubber.part."))
    {
        assert_eq!(
            mold::catalog::CATALOGS.text("unknown-language", id),
            *english
        );
    }
}
