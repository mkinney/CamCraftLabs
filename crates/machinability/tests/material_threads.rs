//! The checks of the web research pass (CamCraftLabs#33) that settings seed: the work material
//! (score factor, stricter limits) and the threads that the user names; and the geometry
//! helpers of the odd-angle and clamp checks.

mod common;

use common::data;
use findings::Severity;
use machinability::angles::tilt;
use machinability::settings::parse_thread;
use machinability::threads::{Tap, parse};
use machinability::{Settings, analyze_file, material};

fn with(material: &str, threads: &[&str]) -> Settings {
    Settings {
        material: material.into(),
        threads: threads
            .iter()
            .map(|t| parse_thread(t).expect("thread"))
            .collect(),
        ..Settings::default()
    }
}

#[test]
fn the_default_material_is_aluminium_6061_and_takes_no_points() {
    let s = Settings::default();
    assert_eq!(s.material, "aluminum-6061");
    let a = analyze_file(&data("parts/clean.brep.json"), &s).expect("analyze");
    assert_eq!(a.material, "aluminum-6061");
    assert_eq!(a.material_factor, 1.0);
    assert_eq!(a.score, 100.0);
}

#[test]
fn titanium_lowers_the_score_by_its_factor_and_says_why() {
    let a = analyze_file(&data("parts/clean.brep.json"), &with("titanium-6al4v", &[]))
        .expect("analyze");
    // rating 21: 0.6 + 0.4 x 0.21
    assert!(
        (a.material_factor - 0.684).abs() < 1e-9,
        "{}",
        a.material_factor
    );
    assert!((a.score - 68.4).abs() < 1e-9, "{}", a.score);
    let f = &a.report.findings[0];
    assert_eq!(f.rule_id, "MACH-MATERIAL");
    assert_eq!(f.severity, Severity::Costly);
    f.validate().expect("complete finding");
    let d = a.deductions.iter().find(|d| d.rule_id == "MACH-MATERIAL");
    assert!(
        d.is_some_and(|d| (d.points - 31.6).abs() < 1e-9),
        "{:?}",
        a.deductions
    );
}

#[test]
fn a_free_cutting_stainless_is_only_a_note_and_plastics_take_no_factor() {
    let a =
        analyze_file(&data("parts/clean.brep.json"), &with("stainless-303", &[])).expect("analyze");
    assert_eq!(a.report.findings[0].severity, Severity::Note);
    let a = analyze_file(&data("parts/clean.brep.json"), &with("acetal", &[])).expect("analyze");
    assert_eq!(a.material_factor, 1.0);
    let ids: Vec<_> = a
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(!ids.contains(&"MACH-MATERIAL"), "{ids:?}");
}

#[test]
fn plastics_and_titanium_make_the_limits_stricter() {
    let s = Settings::default();
    let (_, acetal) = material::lookup("Acetal").expect("acetal");
    let p = material::apply(&s, &acetal);
    assert!((p.min_wall - 1.5).abs() < 1e-9);
    assert!((p.max_hole_ratio - 2.0).abs() < 1e-3);
    let (_, ti) = material::lookup("titanium-6al4v").expect("ti");
    assert!((material::apply(&s, &ti).min_wall - 1.5).abs() < 1e-9);
    // a 1.2 mm wall passes in aluminium and fails in acetal
    let a = analyze_file(&data("parts/clean.brep.json"), &with("acetal", &[])).expect("analyze");
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| f.rule_id != "MACH-MATERIAL")
    );
}

#[test]
fn an_unknown_material_is_an_error_that_lists_the_choices() {
    let e = analyze_file(&data("parts/clean.brep.json"), &with("unobtainium", &[]))
        .expect_err("unknown");
    // The error lists the materials by the names the rating dialog shows, not their ids
    // (CamCraftLabs#1503).
    assert!(
        e.contains("Aluminium 6061-T6") && e.contains("Inconel 718"),
        "{e}"
    );
}

#[test]
fn thread_designations_are_read_and_their_tap_named() {
    let common = |s: &str| matches!(parse(s).expect(s).tap, Tap::Common(_));
    let less = |s: &str| matches!(parse(s).expect(s).tap, Tap::Less(..));
    let special = |s: &str| matches!(parse(s).expect(s).tap, Tap::Special(_));
    for s in [
        "M6x1",
        "M6",
        "m10 x 1.5",
        "1/4-20 UNC",
        "1/4-28",
        "#10-32",
        "10-24",
        "1-8",
        "1-1/2-6",
    ] {
        assert!(common(s), "{s}");
    }
    for s in [
        "M6x0.75",
        "M10x1",
        "1/4-32 UNEF",
        "M5.5x0.5",
        "1/8-27 NPT",
        "G 1/4",
    ] {
        assert!(less(s), "{s}");
    }
    for s in ["M6x0.8", "M7.5x1", "1/4-27", "1/8-20 NPT"] {
        assert!(special(s), "{s}");
    }
    let t = parse("M8x1 LH").expect("lh");
    assert!(t.left_hand && t.pitch_mm == 1.0 && t.dia_mm == 8.0);
    assert!((parse("#10-32").expect("10").dia_mm - 4.826).abs() < 1e-9);
    assert!(
        parse("M5.5").is_err(),
        "a diameter without a coarse pitch needs the pitch"
    );
    assert!(parse("hello").is_err());
    assert!(parse_thread("M6x1").is_err() && parse_thread("M6x1:0").is_err());
}

fn thread_findings(material: &str, t: &str) -> Vec<(Severity, String)> {
    let a = analyze_file(&data("parts/clean.brep.json"), &with(material, &[t])).expect("analyze");
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-THREAD")
        .inspect(|f| f.validate().expect("complete"))
        .map(|f| (f.severity, format!("{} {}", f.what, f.why.text)))
        .collect()
}

#[test]
fn a_standard_thread_with_room_gives_no_finding() {
    assert!(thread_findings("aluminum-6061", "M6x1:12:18").is_empty());
    assert!(thread_findings("aluminum-6061", "1/4-20 UNC:10").is_empty());
}

#[test]
fn deep_blind_small_and_special_threads_are_found() {
    let f = thread_findings("aluminum-6061", "M6x1:12:16");
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].0, Severity::Note);
    assert!(
        f[0].1.contains("4.0 threads of room")
            && f[0].1.contains("Tool: a M6x1 coarse tap (standard)"),
        "{f:?}"
    );
    let f = thread_findings("aluminum-6061", "M6x1:12:13");
    assert_eq!(f[0].0, Severity::Costly, "{f:?}");
    let f = thread_findings("aluminum-6061", "M6x1:20");
    assert!(
        f.iter()
            .any(|x| x.0 == Severity::Costly && x.1.contains("3.3 x its diameter")),
        "{f:?}"
    );
    let f = thread_findings("aluminum-6061", "M1.6x0.35:3");
    assert!(
        f.iter()
            .any(|x| x.0 == Severity::Costly && x.1.contains("small thread")),
        "{f:?}"
    );
    let f = thread_findings("aluminum-6061", "M6x0.8:8");
    assert!(
        f.iter()
            .any(|x| x.0 == Severity::Costly && x.1.contains("no standard tap")),
        "{f:?}"
    );
    let f = thread_findings("aluminum-6061", "M8x1 LH:10");
    assert!(f.iter().any(|x| x.1.contains("left-hand")), "{f:?}");
}

#[test]
fn tough_materials_make_tapping_harder() {
    let f = thread_findings("stainless-304", "M6x1:12:18");
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].1.contains("not a taper tap"), "{f:?}");
    // a blind thread over 2 diameters in a tough material is costly
    let f = thread_findings("titanium-6al4v", "M6x1:15:21");
    assert!(
        f.iter()
            .any(|x| x.0 == Severity::Costly && x.1.contains("2.5 x")),
        "{f:?}"
    );
}

#[test]
fn tilts_are_measured_from_the_nearest_axis() {
    assert_eq!(tilt([0.0, 0.0, 1.0]), None);
    let s = (20.0f64).to_radians();
    let t = tilt([s.sin(), 0.0, s.cos()]).expect("tilted");
    assert!((t.deg - 20.0).abs() < 1e-9 && t.from == "+Z" && !t.compound && t.about == Some("Y"));
    let n: [f64; 3] = [1.0, 1.0, 1.5];
    let m = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let t = tilt([n[0] / m, n[1] / m, n[2] / m]).expect("compound");
    assert!(t.compound && t.about.is_none());
}

#[test]
fn a_block_has_a_clamp_pair_and_the_no_clamp_part_has_none() {
    let load = |p: &str| machinability::reader::load(&data(p)).expect("load");
    assert!(machinability::workhold::has_clamp_pair(
        &load("parts/clean.brep.json"),
        3.0
    ));
    assert!(!machinability::workhold::has_clamp_pair(
        &load("parts/no_clamp.brep.json"),
        3.0
    ));
}

#[test]
fn a_web_source_shows_its_section_and_no_page_number() {
    let json = r#"{"weights":{"will_fail":25,"costly":8,"note":2,"repeat_factor":0.25,"repeat_cap":2,"impossible_score_cap":39},
      "rules":{"R":{"severity":"note","title":"t","why":"w","source":"A, B: c; Maker, Guide, https://example.org/guide",
      "source_checked":true,"pages":["312","section Drilling, read 2026-12-10"],"suggestions":[]}}}"#;
    let r = machinability::rules::parse_rules(json).expect("rules");
    assert_eq!(
        r.weights.material_floor, 1.0,
        "a table without the weight gives no material factor"
    );
    assert_eq!(
        r.rules["R"].document(),
        "A, B: c, p. 312; Maker, Guide, https://example.org/guide, section Drilling, read 2026-12-10"
    );
}
