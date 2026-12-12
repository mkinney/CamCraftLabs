//! MACH-FREEFORM-FINISH (CamCraftLabs#335): the cost of freeform and sloped faces finished in 3D.

mod common;

use common::data;
use machinability::{Analysis, Settings, analyze_file};

const RULE: &str = "MACH-FREEFORM-FINISH";

fn run(part: &str, s: &Settings) -> Analysis {
    analyze_file(&data(&format!("parts/{part}.brep.json")), s).expect("analyze")
}

fn freeform(a: &Analysis) -> Vec<&findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .collect()
}

/// The number before " passes" in a finding's title.
fn passes(f: &findings::Finding) -> u64 {
    let head = f.what.split(" passes").next().unwrap_or("");
    head.rsplit(' ')
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no pass count in {}", f.what))
}

#[test]
fn the_loft_boss_is_no_longer_easy() {
    let a = run("loft_boss", &Settings::default());
    assert_ne!(a.verdict, "easy", "score {}", a.score);
    assert!(a.score < 90.0, "{}", a.score);
    let f = freeform(&a);
    assert_eq!(f.len(), 1, "{:?}", a.report.findings);
    let f = f[0];
    assert_eq!(f.severity, findings::Severity::Costly);
    assert!(f.what.contains("passes over"), "{}", f.what);
    assert!(passes(f) > 10, "{}", f.what);
    // the estimate: the area, its height, the step for the scallop of the finish, and a time
    let why = &f.why.text;
    for want in [
        "mm² of faces over 18.0 mm of height",
        "with an R3 ball",
        "12.8 µm scallop",
        "times one facing pass",
        "min of cutting",
        "Lakeshore Carbide",
    ] {
        assert!(why.contains(want), "{want}: {why}");
    }
    // it can be made: never a will-fail
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| f.severity != findings::Severity::WillFail)
    );
    // its points are whole and within the rule's cap
    let d = a
        .deductions
        .iter()
        .find(|d| d.rule_id == RULE)
        .expect("deduction");
    assert_eq!(d.points, d.points.round());
    assert!(d.points > 10.0 && d.points <= 16.0, "{}", d.points);
}

#[test]
fn a_box_and_parts_of_vertical_walls_and_flat_floors_keep_their_scores() {
    // clean is a plain box; the others have only walls along the tool and flat floors (or
    // B-spline walls straight along the tool, spline_logo)
    for part in [
        "clean",
        "sharp_corner",
        "three_setups",
        "slot_plate",
        "spline_logo",
        "small_features",
    ] {
        let a = run(part, &common::six_sides());
        assert!(freeform(&a).is_empty(), "{part}: {:?}", freeform(&a));
    }
    let clean = run("clean", &Settings::default());
    assert_eq!((clean.score, clean.verdict.as_str()), (100.0, "easy"));
}

#[test]
fn a_small_edge_fillet_is_not_flagged() {
    // edge_round: an R3.175 and an R7 round, MACH-EDGE-ROUND's, and a chamfer, MACH-EDGE-CHAMFER's
    // as edge_chamfer's two (CamCraftLabs#425); a round tube wall
    for part in ["edge_round", "edge_chamfer", "thin_tube", "deep_hole"] {
        let a = run(part, &common::six_sides());
        assert!(freeform(&a).is_empty(), "{part}: {:?}", freeform(&a));
    }
}

#[test]
fn a_finer_finish_needs_more_passes_and_a_rougher_one_fewer() {
    let at = |ra: f64| {
        let s = Settings {
            finish_ra: ra,
            ..Settings::default()
        };
        let a = run("loft_boss", &s);
        passes(freeform(&a)[0])
    };
    let (rough, standard, fine) = (at(6.3), at(3.2), at(1.6));
    assert!(
        rough < standard && standard < fine,
        "{rough} {standard} {fine}"
    );
}

#[test]
fn the_time_follows_the_material_and_says_when_it_has_no_feed() {
    let why = |m: &str| {
        let s = Settings {
            material: m.into(),
            ..Settings::default()
        };
        freeform(&run("loft_boss", &s))[0].why.text.clone()
    };
    assert!(why("aluminum-6061").contains("ball in aluminium"));
    assert!(why("steel-1045").contains("ball in steel"));
    let ti = why("titanium-6al4v");
    assert!(ti.contains("no ball end mill feed"), "{ti}");
    assert!(!ti.contains("min of cutting"), "{ti}");
    // a ball below every catalogue row
    let s = Settings {
        tool_min_radius: 1.0,
        ..Settings::default()
    };
    let small = freeform(&run("loft_boss", &s))[0].why.text.clone();
    assert!(
        small.contains("no aluminium feed for a ball as small as 2.0 mm"),
        "{small}"
    );
}

#[test]
fn a_sloped_flat_face_stays_odd_angle_with_the_3d_estimate() {
    let a = run("compound_angle", &common::six_sides());
    assert!(freeform(&a).is_empty());
    let odd: Vec<_> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-ODD-ANGLE")
        .collect();
    assert_eq!(odd.len(), 2);
    for f in odd {
        assert!(
            f.why
                .text
                .contains("Finished in 3D instead of tilted: about"),
            "{}",
            f.why.text
        );
    }
}

#[test]
fn the_rule_has_a_sketch_and_checked_sources() {
    assert!(machinability::pictures::sketch(RULE).is_some());
    let r = machinability::rules::rules().expect("rules");
    let rule = &r.rules[RULE];
    assert!(rule.source_checked);
    let doc = rule.document();
    for want in [
        "Qu and Stucker",
        "p. 307",
        "pp. 313, 315",
        "pp. X-29, X-108",
        "pp. 20, 21, 24, 25",
    ] {
        assert!(doc.contains(want), "{want}: {doc}");
    }
}
