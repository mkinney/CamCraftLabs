//! Drafted walls (CamCraftLabs#426): the walls of one draft angle are one finding, MACH-DRAFT at
//! the angle of a stock tapered end mill (a setting), else one MACH-ODD-ANGLE; and a rule's sketch
//! shows once on a page.

mod common;

use common::{data, six_sides};
use machinability::{Analysis, Settings, analyze_with_brep, card, page, pictures};

fn analyze(part: &str, s: &Settings) -> (machinability::brep::Brep, Analysis) {
    analyze_with_brep(&data(&format!("parts/{part}.brep.json")), s).expect("analysis")
}

fn rules(a: &Analysis) -> Vec<&str> {
    a.report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect()
}

/// The faces of the one finding of `a`, sorted.
fn faces(a: &Analysis) -> Vec<usize> {
    let mut f = a.marks[0].faces.clone();
    f.sort_unstable();
    f
}

#[test]
fn the_drafted_rib_is_one_draft_note_and_no_odd_angle() {
    for s in [Settings::default(), six_sides()] {
        let (_, a) = analyze("drafted_rib", &s);
        assert_eq!(rules(&a), ["MACH-DRAFT"], "{:?}", a.report.findings);
        let f = &a.report.findings[0];
        assert_eq!(f.severity, findings::Severity::Note);
        assert_eq!(
            f.what,
            "Drafted walls: 3.0 deg, 4 sides, 12 faces: a tapered end mill of 3 deg per side from the top"
        );
        assert_eq!(faces(&a).len(), 12);
        assert_eq!(a.groups.len(), 1);
        // A note costs the note weight, 2 points, once.
        assert_eq!(a.score, 98.0);
    }
}

#[test]
fn the_odd_draft_rib_is_one_odd_angle_listing_all_its_faces() {
    let (b, a) = analyze("odd_draft_rib", &six_sides());
    assert_eq!(rules(&a), ["MACH-ODD-ANGLE"], "{:?}", a.report.findings);
    let f = &a.report.findings[0];
    assert!(
        f.what
            .contains("drafted walls at 2.3 deg, 4 sides, 12 faces"),
        "{}",
        f.what
    );
    let drafted: Vec<usize> = b
        .faces
        .iter()
        .filter(|x| x.kind == "plane" && x.normal[2] > 1e-6 && x.normal[2] < 0.5)
        .map(|x| x.id)
        .collect();
    assert_eq!(drafted.len(), 12);
    assert_eq!(faces(&a), drafted);
    let detail = f.location.detail.as_deref().unwrap_or("");
    for id in &drafted {
        assert!(detail.contains(&format!("F{id}")), "{detail}");
    }
    // The other way to make it: the 3D estimate of MACH-FREEFORM-FINISH, for all twelve faces.
    assert!(f.why.text.contains("ball end mill"), "{}", f.why.text);
    assert!(f.why.text.contains("Finished in 3D"), "{}", f.why.text);
}

#[test]
fn the_stock_angle_list_is_a_setting() {
    // No stock taper: the 3 degree rib is an odd angle, still one finding.
    let none = Settings {
        draft_angles: Vec::new(),
        ..Settings::default()
    };
    let (_, a) = analyze("drafted_rib", &none);
    assert_eq!(rules(&a), ["MACH-ODD-ANGLE"]);
    // A shop that has a 2.3 degree taper mill: the odd draft becomes a note of its own rule.
    let own = Settings {
        draft_angles: vec![2.3],
        ..Settings::default()
    };
    let (_, a) = analyze("odd_draft_rib", &own);
    assert_eq!(rules(&a), ["MACH-DRAFT"]);
    assert!(a.report.findings[0].what.contains("of 2.3 deg per side"));
    // A wider tolerance takes 2.3 as a 2 degree mill; the default does not.
    let wide = Settings {
        draft_tolerance: 0.5,
        ..Settings::default()
    };
    let (_, a) = analyze("odd_draft_rib", &wide);
    assert_eq!(rules(&a), ["MACH-DRAFT"]);
    assert!(a.report.findings[0].what.contains("of 2 deg per side"));
}

/// The sketch of a rule is the same for all its findings: the page shows it once, on the card of
/// the rule's first problem, however many problems the rule has.
#[test]
fn a_rule_sketch_shows_once_on_a_page() {
    for part in ["compound_angle", "sheet_bracket", "undercut", "drafted_rib"] {
        let (b, a) = analyze(part, &six_sides());
        let p = page::html(&b, &a);
        let cards = card::cards(&b, &a);
        let mut seen: Vec<&str> = Vec::new();
        for (i, f) in a.report.findings.iter().enumerate() {
            let svg = pictures::sketch(&f.rule_id).expect("sketch");
            assert_eq!(p.matches(svg).count(), 1, "{part}: {}", f.rule_id);
            let first = !seen.contains(&f.rule_id.as_str());
            seen.push(&f.rule_id);
            assert_eq!(cards[i].sketch.is_empty(), !first, "{part}: card {i}");
        }
    }
    // A part with more problems than rules, so the test above sees a repeated rule.
    let (_, a) = analyze("compound_angle", &six_sides());
    let odd = a
        .groups
        .iter()
        .filter(|g| g.rule_id == "MACH-ODD-ANGLE")
        .count();
    assert_eq!(odd, 2);
}
