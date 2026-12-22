//! Gravity casting (CamCraftLabs#235): the feed sizes against the worked figures of the
//! sources, the feed and melt rules as checks, and the gravity mold of `mold make`.

mod make_common;

use findings::Severity;
use mold::cast_feed::{self, LB_IN3_PER_G_CM3};
use mold::cast_findings::{Crucible, FeedCheck, feed, melt};
use mold::data::{crucibles, materials};
use mold::make::{Made, MakeSettings, make};
use mold::rules::rules;
use mold::settings::Settings;

const IN: f64 = 25.4;

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn the_choke_formula_gives_chastains_worked_example() {
    // Chastain p. 89: 35 lb of aluminium at 4 lb/s through 7 in of round tapered sprue:
    // A = .783 in2, D = .99 in.
    let r = rules().expect("rules");
    let a = cast_feed::choke_area_in2(&r, 35.0, 4.0, 0.079, 7.0).expect("choke");
    assert!(close(a, 0.783, 0.001), "{a}");
    let d = (4.0 * a / std::f64::consts::PI).sqrt();
    assert!(close(d, 0.99, 0.01), "{d}");
    assert!(cast_feed::choke_area_in2(&r, 35.0, 0.0, 0.079, 7.0).is_err());
}

#[test]
fn the_aluminium_pour_rate_follows_the_thinnest_section() {
    // Chastain p. 91: 1.48, 1.25 (the printed .125 read on Graph 2, p. 94) and .698 x sqrt(W).
    let r = rules().expect("rules");
    let rate = |t: f64| cast_feed::al_pour_rate(&r, 100.0, t).expect("rate");
    assert!(close(rate(0.2), 14.8, 1e-9));
    assert!(close(rate(0.3), 12.5, 1e-9));
    assert!(close(rate(0.5), 6.98, 1e-9));
}

#[test]
fn riser_size_density_and_taper() {
    let d = cast_feed::riser_diameter(6.0, 60.0).expect("riser");
    assert!(close(cast_feed::riser_modulus(d, 60.0), 6.0, 1e-9));
    assert!(cast_feed::riser_diameter(6.0, 5.0).is_none());
    // 1 g/cm3 is 0.0361273 lb/in3.
    assert!(close(LB_IN3_PER_G_CM3, 0.036_127_3, 1e-7));
    let mats = materials().expect("materials");
    let (al, _) = cast_feed::density_lb_in3(&mats.rows["aluminium-a356"]).expect("al");
    assert!(
        close(al, 0.079, 1e-12),
        "the liquid density of Chastain p. 89"
    );
    let r = rules().expect("rules");
    let t = cast_feed::sprue_taper_deg(&r).expect("taper");
    assert!(close(t.to_radians().tan(), 0.008, 1e-12));
}

fn good_feed() -> FeedCheck {
    FeedCheck {
        choke_mm2: 100.0,
        sprue_taper: 0.008,
        narrow_end_down: true,
        well_mm2: 500.0,
        well_depth: 28.3,
        runner_mm2: 200.0,
        runner_depth: 14.142,
        gate_mm2: 500.0,
        basin_depth: 63.5,
        extension: 50.8,
        casting_modulus: 3.0,
        riser_moduli: vec![3.6],
        vents: 2,
        melt_mm3: 2.0e6,
    }
}

fn fired(f: &FeedCheck) -> Vec<String> {
    let r = rules().expect("rules");
    feed(&r, f, [0.0; 3])
        .expect("feed")
        .into_iter()
        .map(|h| h.finding.rule_id)
        .collect()
}

/// A rule and a change of the good feed that breaks it.
type Case = (&'static str, fn(&mut FeedCheck));

#[test]
fn each_feed_rule_fires_on_a_feed_that_breaks_it() {
    assert!(fired(&good_feed()).is_empty(), "{:?}", fired(&good_feed()));
    let cases: [Case; 8] = [
        ("CAST-SPRUE", |f| f.sprue_taper = 0.0),
        ("CAST-SPRUE", |f| f.narrow_end_down = false),
        ("CAST-WELL", |f| f.well_mm2 = 300.0),
        ("CAST-WELL", |f| f.well_depth = 14.0),
        ("CAST-BASIN", |f| f.basin_depth = 30.0),
        ("CAST-GATING", |f| f.gate_mm2 = 300.0),
        ("CAST-RUNNER-END", |f| f.extension = 10.0),
        ("CAST-RISER", |f| f.riser_moduli = vec![3.0]),
    ];
    for (rule, bad) in cases {
        let mut f = good_feed();
        bad(&mut f);
        assert_eq!(fired(&f), vec![rule.to_string()], "{rule}");
    }
    let mut f = good_feed();
    f.vents = 0;
    assert_eq!(fired(&f), vec!["CAST-VENT".to_string()]);
    // A basin is not asked for under 90 in3 (Chastain p. 79).
    let mut f = good_feed();
    f.basin_depth = 0.0;
    f.melt_mm3 = 80.0 * IN.powi(3);
    assert!(fired(&f).is_empty());
}

fn melt_of(metal: &str, mm3: f64, c: Option<Crucible>) -> Vec<(Severity, String)> {
    let (r, mats, cr) = (
        rules().expect("rules"),
        materials().expect("mats"),
        crucibles().expect("crucibles"),
    );
    melt(
        &r,
        &mats,
        &cr,
        (metal, &mats.rows[metal]),
        mm3,
        c.as_ref(),
        [0.0; 3],
    )
    .expect("melt")
    .into_iter()
    .map(|h| (h.finding.severity, h.finding.what))
    .collect()
}

#[test]
fn the_melt_is_checked_against_the_crucible_and_the_lift() {
    let no20 = || Some(Crucible::Row("no-20".into()));
    // 20 lb of aluminium at .079 lb/in3 is 253.2 in3, about 4149 cm3 (Ammen p. 173).
    let ok = melt_of("aluminium-a356", 1.0e6, no20());
    assert_eq!(ok.len(), 1);
    assert_eq!(ok[0].0, Severity::Note);
    assert!(ok[0].1.contains("4148.6 cm3"), "{}", ok[0].1);
    let big = melt_of("aluminium-a356", 5.0e6, no20());
    assert_eq!(big[0].0, Severity::WillFail, "{big:?}");
    // Zamak has no figure of its own: the crucible is taken by volume (our arithmetic).
    let z = melt_of("zamak-3", 1.0e6, no20());
    assert!(z[0].1.contains("by volume"), "{z:?}");
    let cm3 = melt_of("aluminium-a356", 1.0e6, Some(Crucible::Cm3(500.0)));
    assert_eq!(cm3[0].0, Severity::WillFail);
    let none = melt_of("aluminium-a356", 1.0e6, None);
    assert!(none[0].1.contains("no crucible was given"), "{none:?}");
    // Over 100 lb (Thomas p. 100): 130 lb of bronze is more than two people lift.
    let mats = materials().expect("m");
    let (d, _) = cast_feed::density_lb_in3(&mats.rows["bronze"]).expect("density");
    let lift = melt_of("bronze", 130.0 / d * IN.powi(3), None);
    assert!(
        lift.iter()
            .any(|(s, w)| *s == Severity::WillFail && w.contains("two people")),
        "{lift:?}"
    );
    let (r, mats, cr) = (
        rules().expect("r"),
        materials().expect("m"),
        crucibles().expect("c"),
    );
    let bad = Crucible::Row("no-99".into());
    let row = &mats.rows["bronze"];
    assert!(melt(&r, &mats, &cr, ("bronze", row), 1.0, Some(&bad), [0.0; 3]).is_err());
}

fn cast_made(part: &str, process: &str, metal: &str, crucible: Option<&str>) -> Made {
    let s = MakeSettings {
        cavities: 1,
        check: Settings {
            process: process.into(),
            material: metal.into(),
            ..Settings::default()
        },
        process: process.into(),
        mold_material: None,
        machine: String::new(),
        crucible: crucible.map(str::to_string),
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: part.into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    };
    make(&format!("{part}.brep.json"), &make_common::part(part), &s)
        .unwrap_or_else(|e| panic!("{part} by {process}: {e}"))
}

fn pieces(m: &Made, rule: &str) -> usize {
    m.plan.cuts.iter().filter(|c| c.rule == rule).count()
}

#[test]
fn the_gravity_mold_has_every_piece_of_the_feed_system() {
    for (part, process, metal) in [
        ("thick", "gravity-permanent", "aluminium-a356"),
        ("thick", "zamak-gravity", "zamak-3"),
    ] {
        let m = cast_made(part, process, metal, Some("no-20"));
        assert_eq!(m.plan.process, process);
        for rule in ["CAST-BASIN", "CAST-SPRUE", "CAST-WELL"] {
            assert_eq!(pieces(&m, rule), 1, "{process} {rule}");
        }
        assert!(
            pieces(&m, "CAST-GATING") >= 3,
            "runner, cross runner, ingates"
        );
        assert_eq!(pieces(&m, "CAST-RUNNER-END"), 2);
        assert_eq!(pieces(&m, "CAST-RISER"), 1, "the thick section's riser");
        assert_eq!(pieces(&m, "CAST-VENT"), 3);
        assert_eq!(pieces(&m, "MOLD-ALIGN"), 2);
        let c = m.plan.cast.as_ref().expect("cast plan");
        let f = &c.feed;
        // The sizes keep their rules: the feed rules give no finding on the mold's own feed
        // but CAST-GATING where the part's side is too small for 5 x the choke.
        assert!(close(f.sprue_taper, 0.008, 1e-12) && f.narrow_end_down);
        assert!(close(f.well_mm2, 5.0 * f.choke_mm2, 1e-6));
        assert!(close(f.well_depth, 2.0 * f.runner_depth, 1e-9));
        assert!(close(f.runner_mm2, 2.0 * f.choke_mm2, 1e-6));
        assert!(close(f.extension, 2.0 * IN, 1e-9) && close(f.basin_depth, 2.5 * IN, 1e-9));
        assert!(f.riser_moduli[0] >= 1.2 * f.casting_modulus * (1.0 - 1e-9));
        let rules_fired: Vec<&str> = m
            .report
            .findings
            .iter()
            .map(|x| x.rule_id.as_str())
            .collect();
        for r in [
            "CAST-SPRUE",
            "CAST-WELL",
            "CAST-BASIN",
            "CAST-RUNNER-END",
            "CAST-VENT",
        ] {
            assert!(
                !rules_fired.contains(&r),
                "{process}: {r} on the mold's own feed"
            );
        }
        assert!(rules_fired.contains(&"CAST-MELT"));
        // The shrinkage of the metal scales the cavity.
        let want = mold::cast_part::shrink_pct(&materials().expect("m").rows[metal])
            .expect("shrink")
            .0;
        assert!(close(m.plan.shrink_pct, want, 1e-12));
        let script = mold::make_script::script(&m.plan, None);
        let note = script["note"].as_str().expect("note");
        assert!(
            note.contains("CamCraftLabs#235") && note.contains(process),
            "{note}"
        );
        for c in script["commands"].as_array().expect("commands") {
            let cmd = c["command"].as_str().expect("command");
            assert!(mold::make_script::COMMANDS.contains(&cmd), "{cmd}");
        }
    }
}

#[test]
fn the_aluminium_choke_is_chastains_and_zinc_is_reported_not_known() {
    let al = cast_made("thick", "gravity-permanent", "aluminium-a356", None);
    let c = al.plan.cast.as_ref().expect("cast");
    assert!(c.choke.rate_lb_s.is_some() && c.choke.how.contains("Chastain"));
    let a = cast_feed::choke_area_in2(
        &rules().expect("r"),
        c.weight_lb,
        c.choke.rate_lb_s.expect("rate"),
        0.079,
        c.sprue_height_in,
    )
    .expect("a");
    assert!(close(a, c.choke.area_in2, 1e-12));
    let z = cast_made("thick", "zamak-gravity", "zamak-3", None);
    let zc = z.plan.cast.as_ref().expect("cast");
    assert!(zc.choke.how.starts_with("not known"), "{}", zc.choke.how);
    assert!(close(
        zc.choke.area_in2,
        std::f64::consts::PI * 0.25 * 0.25,
        1e-12
    ));
    // The Zamak gaps of section 10 are reported as not known.
    let dry = z
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "CAST-DRY")
        .expect("CAST-DRY");
    assert!(
        dry.what
            .contains("pour temperature of Zamak 3: not known (OPEN-ZAMAK-GRAVITY)")
            && dry
                .what
                .contains("mold preheat: not known (OPEN-ZAMAK-GRAVITY)"),
        "{}",
        dry.what
    );
}

#[test]
fn reference_processes_and_crossed_settings_are_refused() {
    let s = |process: &str, crucible: Option<&str>, machine: &str| MakeSettings {
        cavities: 1,
        check: Settings {
            process: process.into(),
            material: if process == "injection" {
                "pp".into()
            } else {
                "aluminium-a356".into()
            },
            ..Settings::default()
        },
        process: process.into(),
        mold_material: None,
        machine: machine.into(),
        crucible: crucible.map(str::to_string),
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: "thick".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    };
    let p = make_common::part("thick");
    let e = make("t", &p, &s("gravity-sand", None, "")).expect_err("sand");
    assert!(e.contains("reference row"), "{e}");
    let e = make("t", &p, &s("injection", Some("no-20"), "tormach")).expect_err("crucible");
    assert!(e.contains("gravity mold"), "{e}");
    let mut both = s("gravity-permanent", Some("no-20"), "");
    both.crucible_cm3 = Some(100.0);
    assert!(make("t", &p, &both).is_err());
}
