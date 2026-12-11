//! MACH-FINISH and the required finish setting (CamCraftLabs#292): the reader of the setting,
//! each band (Ra 6.3 and 3.2: nothing; 1.6: a note; 0.8: costly; 0.4 and 0.2: a second process
//! for each kind of face) and the second processes that each material and face kind gets.

mod common;

use common::data;
use findings::{Finding, Severity};
use machinability::finish::{self, Table, parse, processes_for};
use machinability::{Analysis, Settings, analyze_file};

fn run(part: &str, finish_ra: f64, material: &str) -> Analysis {
    let s = Settings {
        finish_ra,
        material: material.into(),
        ..common::six_sides()
    };
    analyze_file(&data(&format!("parts/{part}.brep.json")), &s).unwrap_or_else(|e| panic!("{e}"))
}

fn finish_findings(a: &Analysis) -> Vec<&Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-FINISH")
        .collect()
}

fn table() -> Table {
    finish::table().unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_setting_reads_standard_micrometres_and_microinches() {
    let near = |t: &str, want: f64| {
        let got = parse(t).unwrap_or_else(|e| panic!("{t}: {e}"));
        assert!((got - want).abs() < 1e-6, "{t}: {got} not {want}");
    };
    near("standard", 3.2);
    near("", 3.2);
    near("Default", 3.2);
    near("1.6", 1.6);
    near("0.8um", 0.8);
    near("Ra 0.4 µm", 0.4);
    near("0.2 μm", 0.2);
    near("63uin", 63.0 * 0.0254);
    near("125 µin", 125.0 * 0.0254);
    near("32 microinch", 32.0 * 0.0254);
    for bad in ["smooth", "-1", "0", "60um", "1e9uin", "nan"] {
        assert!(parse(bad).is_err(), "{bad} was taken");
    }
    // a plain 125 is a microinch value written without its unit: say so
    let e = parse("125").expect_err("125 um is no milled finish");
    assert!(e.contains("125uin"), "{e}");
    assert_eq!(
        Settings::default().finish_ra,
        3.2,
        "the default is standard"
    );
}

#[test]
fn the_six_choices_say_what_they_mean_with_their_microinches() {
    let t = table();
    let pairs: Vec<(f64, f64)> = t.grades.iter().map(|g| (g.ra_um, g.ra_uin)).collect();
    assert_eq!(
        pairs,
        [
            (6.3, 250.0),
            (3.2, 125.0),
            (1.6, 63.0),
            (0.8, 32.0),
            (0.4, 16.0),
            (0.2, 8.0)
        ]
    );
    for g in &t.grades {
        assert!(g.like.len() > 20 && g.use_.len() > 10, "{g:?}");
        // the µin value is the µm value within 3 % (63 µin is 1.6002 µm)
        assert!(
            (g.ra_uin * 0.0254 - g.ra_um).abs() <= 0.03 * g.ra_um,
            "{g:?}"
        );
        assert_eq!(
            finish::label(&t.grades, g.ra_um),
            format!("Ra {} µm ({} µin)", g.ra_um, g.ra_uin)
        );
    }
    assert!(
        t.ra.contains("smaller is smoother") && t.ra.contains("maximum"),
        "{}",
        t.ra
    );
    assert!(!t.ra_source.is_empty() && t.grades_source.contains("p. 210"));
    assert_eq!(finish::label(&t.grades, 1.0), "Ra 1 µm (39 µin)");
}

#[test]
fn the_standard_finish_and_a_rougher_one_give_no_finding() {
    for ra in [6.3, 3.2, 125.0 * 0.0254] {
        let a = run("deep_hole", ra, "aluminum-6061");
        assert!(finish_findings(&a).is_empty(), "Ra {ra}");
        assert!(
            !a.checks.iter().any(|c| c.contains("surface finish")),
            "Ra {ra}: {:?}",
            a.checks
        );
    }
}

#[test]
fn ra_1_6_is_a_note_for_a_finishing_pass_and_wipers() {
    let base = run("clean", 3.2, "aluminum-6061");
    for ra in [1.6, 63.0 * 0.0254, 2.5] {
        let a = run("clean", ra, "aluminum-6061");
        let f = finish_findings(&a);
        assert_eq!(f.len(), 1, "Ra {ra}");
        assert_eq!(f[0].severity, Severity::Note);
        assert!(
            f[0].why.text.contains("finishing pass") && f[0].why.text.contains("wiper"),
            "{}",
            f[0].why.text
        );
        assert!(
            f[0].why.text.contains("X-51"),
            "the band's source: {}",
            f[0].why.text
        );
        assert!(
            a.score < base.score,
            "Ra {ra}: {} vs {}",
            a.score,
            base.score
        );
        assert!(a.checks.iter().any(|c| c.contains("surface finish")));
    }
    let a = run("clean", 1.6, "aluminum-6061");
    let f = finish_findings(&a);
    assert!(f[0].what.contains("Ra 1.6 µm (63 µin)"), "{}", f[0].what);
    assert!(
        f[0].why.text.contains("faint marks"),
        "the meaning of the choice: {}",
        f[0].why.text
    );
    assert_eq!(f[0].why.measured.as_deref(), Some("Ra 1.6 µm (63 µin)"));
}

#[test]
fn ra_0_8_is_costly_with_slower_feeds_and_more_passes() {
    let note = run("clean", 1.6, "aluminum-6061");
    let a = run("clean", 0.8, "aluminum-6061");
    let f = finish_findings(&a);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].severity, Severity::Costly);
    assert!(
        f[0].why.text.contains("two finishing cuts") && f[0].why.text.contains("slower feeds"),
        "{}",
        f[0].why.text
    );
    assert!(f[0].why.text.contains("marks barely visible"));
    assert!(a.score < note.score);
}

#[test]
fn ra_0_4_and_0_2_need_a_second_process_for_each_kind_of_face() {
    for ra in [0.4, 0.2] {
        let a = run("deep_hole", ra, "steel-1018");
        let f = finish_findings(&a);
        assert_eq!(f.len(), 2, "Ra {ra}: a bore and the flat faces");
        assert!(f.iter().all(|f| f.severity == Severity::Costly));
        let bore = f
            .iter()
            .find(|f| f.what.contains("on bores"))
            .expect("bore finding");
        assert!(
            bore.what.contains("roller burnishing or honing"),
            "{}",
            bore.what
        );
        assert!(bore.why.text.contains("p. 739"), "{}", bore.why.text);
        let flat = f
            .iter()
            .find(|f| f.what.contains("on flat faces"))
            .expect("flat finding");
        assert!(
            flat.what
                .contains("roller burnishing or surface grinding or lapping"),
            "{}",
            flat.what
        );
        // the finding marks the faces of its kind
        let marks: Vec<&machinability::analysis::Mark> = a
            .marks
            .iter()
            .filter(|m| m.rule_id == "MACH-FINISH")
            .collect();
        assert!(marks.iter().all(|m| !m.faces.is_empty()));
    }
}

#[test]
fn each_material_gets_only_the_processes_that_fit_it() {
    let whats = |part: &str, ra: f64, m: &str| -> Vec<String> {
        finish_findings(&run(part, ra, m))
            .iter()
            .map(|f| format!("{} | {}", f.what, f.why.text))
            .collect()
    };
    // aluminium: no grinding (the wheel clogs) and no lapping (soft: less satisfactory, Bralla
    // p. 4.194, not impossible); burnishing and honing fit
    let al = whats("deep_hole", 0.4, "aluminum-6061");
    let flat = al
        .iter()
        .find(|w| w.contains("on flat faces"))
        .expect("flat");
    assert!(flat.starts_with("Finer surface finish than the standard milled one: Ra 0.4 µm (16 µin) on flat faces: needs roller burnishing after milling"), "{flat}");
    assert!(
        flat.contains("Left out: surface grinding: very soft metals such as aluminium"),
        "{flat}"
    );
    assert!(
        flat.contains(
            "lapping: soft materials such as aluminium and plastics can be lapped but are less satisfactory"
        ),
        "{flat}"
    );
    // brass is ground, though it is in the same group as aluminium
    let brass = whats("deep_hole", 0.4, "brass-c360");
    assert!(
        brass
            .iter()
            .any(|w| w.contains("on flat faces: needs roller burnishing or surface grinding")),
        "{brass:?}"
    );
    // titanium and nickel alloys (ISO S): any machinable material hones (Bralla p. 4.189), to
    // 0.25 µm easily (p. 4.190); almost any solid laps (p. 4.194); heat-resistant nickel alloys
    // grind (p. 4.177, Table 4.15.2); no source gives grinding data for titanium
    let ti = whats("deep_hole", 0.4, "titanium-6al4v");
    assert_eq!(ti.len(), 2);
    assert!(
        ti.iter()
            .any(|w| w.contains("on bores: needs honing after milling")),
        "{ti:?}"
    );
    let flat = ti
        .iter()
        .find(|w| w.contains("on flat faces"))
        .expect("flat");
    assert!(
        flat.contains("on flat faces: needs lapping after milling"),
        "{flat}"
    );
    assert!(
        flat.contains("surface grinding: very soft metals")
            && flat.contains("for titanium and wood the sources give no grinding data"),
        "{flat}"
    );
    for m in ["inconel-718", "inconel-625"] {
        let ni = whats("deep_hole", 0.4, m);
        assert!(
            ni.iter()
                .any(|w| w
                    .contains("on flat faces: needs surface grinding or lapping after milling")),
            "{m}: {ni:?}"
        );
        assert!(
            ni.iter()
                .any(|w| w.contains("on bores: needs honing after milling")),
            "{m}: {ni:?}"
        );
    }
    // at 0.2 a titanium bore is finer than honing's 0.25 µm, and the finding says why
    let ti2 = whats("deep_hole", 0.2, "titanium-6al4v");
    let bore = ti2.iter().find(|w| w.contains("on bores")).expect("bore");
    assert!(
        bore.contains("no listed second process fits this material")
            && bore.contains("honing reaches only about Ra 0.25 µm"),
        "{bore}"
    );
    assert!(
        ti2.iter()
            .any(|w| w.contains("on flat faces: needs lapping after milling")),
        "{ti2:?}"
    );
    // a plastic: honing for the bore, grinding for the flats, never burnishing
    let pom = whats("deep_hole", 0.4, "acetal");
    assert!(
        pom.iter()
            .any(|w| w.contains("on bores: needs honing after")),
        "{pom:?}"
    );
    assert!(
        pom.iter()
            .any(|w| w.contains("on flat faces: needs surface grinding after")),
        "{pom:?}"
    );
    assert!(
        pom.iter().all(|w| !w.contains("needs roller burnishing")),
        "{pom:?}"
    );
    // 3D faces: polishing for steel, nothing for aluminium
    let steel = whats("loft_boss", 0.4, "steel-1045");
    assert!(
        steel
            .iter()
            .any(|w| w.contains("on 3D faces") && w.contains("needs polishing")),
        "{steel:?}"
    );
    let al3d = whats("loft_boss", 0.4, "aluminum-6061");
    assert!(
        al3d.iter()
            .any(|w| w.contains("on 3D faces") && w.contains("no listed second process")),
        "{al3d:?}"
    );
}

/// Cast iron (ISO K, CamCraftLabs#289) burnishes to 18 to 24 µin only (Bralla p. 4.205), so
/// roller burnishing fits a cast iron bore at Ra 0.6 but not at Ra 0.4; honing fits both.
#[test]
fn cast_iron_burnishes_only_to_a_coarser_finish() {
    let t = table();
    let names = |ra: f64| -> (Vec<String>, Vec<String>) {
        let (fit, out) = processes_for(&t, "bore", "cast-iron-gray", "K", ra);
        (fit.iter().map(|p| p.name.clone()).collect(), out)
    };
    let (fit, out) = names(0.4);
    assert_eq!(fit, ["honing"]);
    assert!(
        out[0].starts_with("roller burnishing reaches only about Ra 0.46 µm (18 µin)"),
        "{out:?}"
    );
    let (fit, _) = names(0.6);
    assert_eq!(fit, ["roller burnishing", "honing"]);
    // wood, composites and other groups get no process and the reason of each
    let (fit, out) = processes_for(&t, "flat", "oak", "wood", 0.4);
    assert!(fit.is_empty() && out.len() == 3, "{out:?}");
}

#[test]
fn every_process_cites_a_printed_page_and_fits_a_face_kind() {
    let t = table();
    assert_eq!(t.bands.len(), 3);
    for b in &t.bands {
        assert!(
            b.source.contains("p. ") || b.source.contains("pp. "),
            "{}",
            b.source
        );
    }
    for p in &t.processes {
        assert!(
            p.source.contains("p. ") || p.source.contains("pp. "),
            "{}",
            p.name
        );
        assert!(
            !p.kinds.is_empty()
                && p.kinds
                    .iter()
                    .all(|k| ["bore", "flat", "3d"].contains(&k.as_str())),
            "{}",
            p.name
        );
        assert!(!p.reaches.is_empty() && !p.not_for.is_empty(), "{}", p.name);
    }
}
