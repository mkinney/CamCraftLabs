//! The root of a picked snap-fit arm (MOLD-SNAP-ROOT, CamCraftLabs#615), on the test parts of
//! data/mold/test-parts (tools/mold-parts/make_parts_snap.py): an arm 2 mm thick, 22 mm long to
//! its hook and 10 mm wide, on a plate, its faces F0 to F6.

mod common;

use common::data;
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use mold::snap::measure;
use mold::snap_root::{corner_radius, wall_behind};
use mold::{Check, Settings};

const ARM: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];
const RULE: &str = "MOLD-SNAP-ROOT";

fn part(name: &str) -> Brep {
    let path = data(&format!("test-parts/{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("part")).expect("brep")
}

fn run_part(b: &Brep, arms: &[&[usize]]) -> Check {
    let s = Settings {
        snap_arms: arms.iter().map(|a| a.to_vec()).collect(),
        material: "abs".into(),
        // Along X, parted at the arm's back, the hook leaves the mold: the part gets a score.
        pull: [1.0, 0.0, 0.0],
        parting: Some(-1.0),
        ..Settings::default()
    };
    mold::check("part", b, &s).expect("check")
}

fn roots(c: &Check) -> Vec<&Finding> {
    let all = c.report.findings.iter();
    all.filter(|f| f.rule_id == RULE).collect()
}

/// The part turned so that X, Y, Z become Y, Z, X (a rotation).
fn turned(mut b: Brep) -> Brep {
    let t = |p: V| [p[2], p[0], p[1]];
    for f in &mut b.faces {
        f.normal = t(f.normal);
        f.origin = f.origin.map(t);
        f.axis = f.axis.map(t);
        f.vertices = f.vertices.iter().map(|v| t(*v)).collect();
    }
    for e in &mut b.edges {
        (e.a, e.b, e.mid) = (t(e.a), t(e.b), t(e.mid));
    }
    b
}

#[test]
fn the_wall_and_the_root_radii_are_measured_either_way_the_arm_lies() {
    for (name, wall, radii) in [
        ("snap_root_ok", 4.0, [0.5, 0.5]),
        ("snap_root_sink", 3.2, [0.5, 0.5]),
        ("snap_root_thick", 2.5, [0.5, 0.5]),
        ("snap_root_sharp", 4.0, [0.0, 0.0]),
        ("snap_root_tight", 4.0, [0.2, 0.5]),
    ] {
        for b in [part(name), turned(part(name))] {
            let arm = measure(&b, &ARM).expect("arm");
            assert!((arm.length - 22.0).abs() < 1e-6, "{name}: {arm:?}");
            assert!((arm.thickness - 2.0).abs() < 1e-6, "{name}: {arm:?}");
            let t = wall_behind(&Mesh::from_brep(&b), &arm).expect("wall");
            assert!((t - wall).abs() < 1e-6, "{name}: {t}");
            let mut got = [1.0, -1.0].map(|s| corner_radius(&b, &arm, s).expect("corner"));
            got.sort_by(f64::total_cmp);
            assert_eq!(got, radii, "{name}");
        }
    }
}

#[test]
fn half_the_wall_with_a_round_root_gives_nothing() {
    let c = run_part(&part("snap_root_ok"), &[&ARM]);
    assert!(roots(&c).is_empty(), "{:?}", roots(&c));
    // The arm itself is measured.
    assert!(c.report.findings.iter().any(|f| f.rule_id == "MOLD-SNAP"));
}

#[test]
fn an_arm_between_half_and_two_thirds_of_the_wall_is_a_note() {
    let c = run_part(&part("snap_root_sink"), &[&ARM]);
    let f = roots(&c);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].severity, Severity::Note);
    assert!(f[0].what.contains("a sink may show"), "{}", f[0].what);
    assert_eq!(
        f[0].why.measured.as_deref(),
        Some("thickness 2.00 mm (0.62 x the wall of 3.20 mm)")
    );
}

/// The arm is too thick once in the score, whichever rule reports it.
#[test]
fn an_arm_over_two_thirds_of_the_wall_costs_once() {
    let b = part("snap_root_thick");
    let c = run_part(&b, &[&ARM]);
    let f = roots(&c);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("more than 2/3"), "{}", f[0].what);
    let limit = f[0].why.limit.clone().unwrap_or_default();
    assert!(limit.contains("1.67 mm"), "{limit}");
    let too_thick = |c: &Check| {
        let all = c.report.findings.iter();
        all.filter(|f| f.severity == Severity::Costly)
            .filter(|f| {
                let m = f.why.measured.as_deref().unwrap_or_default();
                [RULE, "MOLD-RIB"].contains(&f.rule_id.as_str()) && m.starts_with("thickness")
            })
            .count()
    };
    assert_eq!(too_thick(&c), 1, "{:?}", c.report.findings);
    // The pick neither hides a cost nor counts it twice.
    assert!(c.rating.score.is_some(), "{}", c.rating.text);
    assert_eq!(c.rating.score, run_part(&b, &[]).rating.score);
}

/// With no rib finding for the arm, the rule itself is the cost.
#[test]
fn an_arm_that_is_no_rib_is_costly_by_itself() {
    let r = mold::rules::rules().expect("rules");
    let b = part("snap_root_thick");
    let mesh = Mesh::from_brep(&b);
    let hits = mold::snap_root::check(&r, &b, &mesh, &[ARM.to_vec()], &[]).expect("check");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].finding.severity, Severity::Costly);
    assert_eq!(hits[0].faces, ARM.to_vec());
}

#[test]
fn a_sharp_or_a_tight_root_is_a_note_with_its_radius() {
    for (name, words) in [
        ("snap_root_sharp", "is sharp"),
        ("snap_root_tight", "has a radius of 0.20 mm"),
    ] {
        let c = run_part(&part(name), &[&ARM]);
        let f = roots(&c);
        assert_eq!(f.len(), 1, "{name}: {f:?}");
        assert_eq!(f[0].severity, Severity::Note);
        assert!(f[0].what.contains(words), "{name}: {}", f[0].what);
        assert!(f[0].what.contains("0.38 mm"), "{name}: {}", f[0].what);
        // MOLD-CORNER is the cost, so the note does not hide one.
        assert!(
            c.report
                .findings
                .iter()
                .any(|f| f.rule_id == "MOLD-CORNER" && f.severity == Severity::Costly),
            "{name}"
        );
    }
}

/// An arm that goes on in line with a wall's edge has no wall beside it to compare with.
#[test]
fn an_arm_in_line_with_its_wall_has_no_wall_thickness() {
    let mut b = part("snap_root_ok");
    let arm = measure(&b, &ARM).expect("arm");
    // Only the arm is left: nothing beside it.
    b.faces.truncate(7);
    assert_eq!(wall_behind(&Mesh::from_brep(&b), &arm), None);
}

#[test]
fn the_finding_says_that_its_page_is_not_yet_checked() {
    let c = run_part(&part("snap_root_sharp"), &[&ARM]);
    let doc = roots(&c)[0].why.source.document.clone().unwrap_or_default();
    assert!(
        doc.contains("Bayer") && doc.contains("page not yet checked"),
        "{doc}"
    );
}

#[test]
fn without_a_pick_the_rule_is_silent() {
    for name in ["snap_root_thick", "snap_root_sharp"] {
        assert!(roots(&run_part(&part(name), &[])).is_empty(), "{name}");
    }
}
