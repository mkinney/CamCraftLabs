//! The check of a part for a silicone mold as a process of `mold check` (CamCraftLabs#961), on the
//! example parts of CamCraftLabs#970 with their known answers.
//! Provenance: our own tests on our own parts (data/mold/examples).

use machinability::brep::Brep;
use mold::silicone_ask::{SiliconeAsk, Typed};
use mold::silicone_check::{CAST, FILLED, OVER_MM, PROCESS};
use mold::{Check, Settings};
use std::path::PathBuf;

fn example(name: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/examples")
        .join(format!("{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a brep")
}

fn settings(pull: [f64; 3], ask: SiliconeAsk) -> Settings {
    Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull,
        silicone: ask,
        ..Settings::default()
    }
}

fn check(name: &str, pull: [f64; 3], ask: SiliconeAsk) -> Check {
    mold::check(name, &example(name), &settings(pull, ask)).expect("a check")
}

fn rules(c: &Check) -> Vec<&str> {
    c.report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect()
}

fn text(c: &Check) -> String {
    c.silicone.as_ref().expect("facts").lines.join("\n")
}

/// The blind pocket of CamCraftLabs#970: 20 x 15 x 12 mm = 3.6 cm3. Facing down with the master
/// held off the board, the silicone closes round its air. On the board, the board closes it and
/// no silicone gets in. Facing up, it fills. The pocket of the example opens toward -Z, so it
/// faces down when +Z is up.
#[test]
fn the_blind_pocket_traps_its_air_only_when_it_faces_down() {
    let off_the_board = SiliconeAsk {
        board: false,
        ..SiliconeAsk::default()
    };
    let down = check("blind-pocket", [0.0, 0.0, 1.0], off_the_board);
    assert_eq!(rules(&down), ["RESIN-AIR"]);
    let facts = down.silicone.as_ref().expect("facts");
    assert_eq!(facts.pockets, [1, 0]);
    assert!((facts.air_cm3[0] - 3.6).abs() < 0.05, "{:?}", facts.air_cm3);
    // The finding marks the roof of the pocket, so a click selects it.
    assert_eq!(down.marks.len(), 1);
    assert!(!down.marks[0].faces.is_empty());

    let on_the_board = check("blind-pocket", [0.0, 0.0, 1.0], SiliconeAsk::default());
    assert!(rules(&on_the_board).is_empty());
    let facts = on_the_board.silicone.as_ref().expect("facts");
    assert!((facts.board_cm3 - 3.6).abs() < 0.05, "{}", facts.board_cm3);
    assert!(text(&on_the_board).contains("The board closes 3.60 cm3"));

    let up = check("blind-pocket", [0.0, 0.0, -1.0], SiliconeAsk::default());
    assert!(rules(&up).is_empty());
    assert!(
        text(&up).contains("0 pocket(s) with 0.00 cm3"),
        "{}",
        text(&up)
    );
}

/// The grooved ring: the groove of 32 mm under a rim of 40 mm is a stretch of 25 %. With a face
/// coat of 300 % and a backing of 1000 % it is a note and the face coat sets the limit; a face
/// coat that breaks at 20 % cannot come off.
#[test]
fn the_grooved_ring_is_compared_with_both_layers_of_the_mold() {
    let layers = SiliconeAsk {
        silicone: Some("smooth-sil-940".into()),
        backing: Some("bbdino-super-elastic".into()),
        ..SiliconeAsk::default()
    };
    let c = check("grooved-ring", [0.0, 0.0, 1.0], layers.clone());
    assert_eq!(rules(&c), ["RESIN-STRETCH"]);
    let f = &c.report.findings[0];
    assert_eq!(f.severity, findings::Severity::Note);
    let limit = f.why.limit.as_deref().expect("a limit");
    assert!(
        limit.contains("300.0 %") && limit.contains("1000.0 %"),
        "{limit}"
    );
    assert!(limit.contains("the face coat sets the limit"), "{limit}");
    let facts = c.silicone.as_ref().expect("facts");
    assert!((facts.most_stretch_pct - 25.0).abs() < 0.3);
    assert_eq!(c.rating.score, Some(100));

    let weak = SiliconeAsk {
        elongation_pct: Some(20.0),
        ..layers
    };
    let c = check("grooved-ring", [0.0, 0.0, 1.0], weak);
    assert_eq!(c.report.findings[0].severity, findings::Severity::WillFail);
    assert_eq!(c.rating.score, None);
}

/// The fluted cup of CamCraftLabs#966, cast mouth down: no trapped air in either pour, and the
/// silicone stretches only over the rounded edge at the opening. Dragon Skin 20 NV by hand: the
/// cup is 70 mm high, so 82.7 mm of silicone with the 12.7 mm over it, and the bubble that leaves
/// is sqrt(18 x 4 x 0.0827 / (1090 x 9.80665 x 360)) = 1.244 mm.
#[test]
fn the_fluted_cup_has_no_trapped_air_and_the_bubbles_of_its_silicone() {
    let ask = SiliconeAsk {
        silicone: Some("dragon-skin-20-nv".into()),
        ..SiliconeAsk::default()
    };
    let c = check("fluted-cup", [0.0, 0.0, 1.0], ask);
    let facts = c.silicone.as_ref().expect("facts");
    assert_eq!(facts.pockets, [0, 0]);
    assert!((facts.height_mm - 70.0).abs() < 0.1 && facts.over_mm == OVER_MM);
    let e = facts.silicone.estimate.expect("an estimate");
    assert!((e.leaves_over_mm - 1.244).abs() < 0.005, "{e:?}");
    assert!(facts.most_stretch_pct < 5.0);
    let text = text(&c);
    for want in [
        "4000 cP, pot life 6 min, 1.09 g/cm3",
        "82.7 mm deep",
        "larger than about 1.24 mm",
        "With 12.7 mm of liquid over its top, a gap of 70.0 mm",
        // Smooth-Cast 300 has no viscosity in its bulletin: named, and never guessed.
        "no bubble sizes, because these are not known: the mixed viscosity, the density",
        "not a flow simulation and not a stress analysis",
    ] {
        assert!(text.contains(want), "no {want:?} in {text}");
    }
}

/// The BBDINO 30A of the issue: the chart gives a working time and no viscosity or density. The
/// label gives 2275 g in about 2110 ml, 1.078 g/cm3. Only the viscosity stays missing, until it
/// is typed.
#[test]
fn a_missing_value_is_named_and_the_label_gives_the_density() {
    let label = Typed {
        net_weight_g: Some(2275.0),
        net_volume_ml: Some(2110.0),
        ..Typed::default()
    };
    let ask = SiliconeAsk {
        silicone: Some("bbdino-30a".into()),
        typed: label,
        ..SiliconeAsk::default()
    };
    let c = check("medallion", [0.0, 0.0, 1.0], ask.clone());
    let facts = c.silicone.as_ref().expect("facts");
    assert_eq!(facts.silicone.missing, ["viscosity"]);
    assert!((facts.silicone.density_g_cm3.expect("label") - 1.0782).abs() < 0.001);
    assert!(facts.silicone.estimate.is_none());
    assert!(text(&c).contains("these are not known: the mixed viscosity."));

    let typed = SiliconeAsk {
        typed: Typed {
            viscosity_cp: Some(5000.0),
            ..label
        },
        ..ask
    };
    let c = check("medallion", [0.0, 0.0, 1.0], typed);
    let facts = c.silicone.as_ref().expect("facts");
    assert!(facts.silicone.missing.is_empty());
    assert!(facts.silicone.estimate.is_some());
    let text = text(&c);
    assert!(
        text.contains("your value") && text.contains("the label's weight and volume"),
        "{text}"
    );
}

/// A filled mix gets the checks of the shape and no bubble size, and says so.
#[test]
fn a_filled_mix_gets_the_shape_checks_only() {
    for id in FILLED {
        assert!(CAST.contains(&id));
        let s = Settings {
            material: id.into(),
            ..settings([0.0, 0.0, 1.0], SiliconeAsk::default())
        };
        let c = mold::check("grooved-ring", &example("grooved-ring"), &s).expect("a check");
        assert_eq!(rules(&c), ["RESIN-STRETCH"]);
        let facts = c.silicone.as_ref().expect("facts");
        assert!(facts.filled && facts.cast.is_none());
        assert!(text(&c).contains("is a filled mix"), "{}", text(&c));
    }
}

/// Pressure, a vacuum, vibration, the room and the box each add their own sentence.
#[test]
fn the_way_of_pouring_is_said_in_the_lines() {
    let ask = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        pressure_bar: Some(4.0),
        vacuum_mbar: Some(30.0),
        vacuum_min: Some(5.0),
        vibration: true,
        room_c: Some(10.0),
        ..SiliconeAsk::default()
    };
    let text_of = |ask: SiliconeAsk| text(&check("medallion", [0.0, 0.0, 1.0], ask));
    let text = text_of(ask.clone());
    for want in [
        "A pressure of 4 bar above the atmosphere",
        "In a vacuum of 30 mbar for 5 min before the pour",
        "Vibration shakes bubbles off",
        "The room is at 10.0 C",
        "the liquid is thicker and its pot life longer",
    ] {
        assert!(text.contains(want), "no {want:?} in {text}");
    }
    assert!(!text.contains("The box is"));
    // The vacuum on the poured box: the medallion is 6 mm high, so 18.7 mm of silicone and a box
    // of 37.4 mm.
    let boxed = SiliconeAsk {
        vacuum_in_box: true,
        box_mm: Some(30.0),
        room_c: Some(30.0),
        ..ask.clone()
    };
    let text = text_of(boxed.clone());
    assert!(
        text.contains("The box is 30.0 mm high inside. A vacuum on the poured box needs 37.4 mm"),
        "{text}"
    );
    assert!(
        text.contains("In the warmth the pot life is much shorter"),
        "{text}"
    );
    assert!(!text.contains("before the pour"), "{text}");
    let high = SiliconeAsk {
        box_mm: Some(40.0),
        ..boxed
    };
    assert!(text_of(high).contains("enough for a vacuum"));
}

/// What cannot be a value is refused by the name of its field, and a material that the check
/// does not take by its list.
#[test]
fn wrong_values_and_materials_are_refused_by_name() {
    let refused =
        |s: Settings| mold::check("medallion", &example("medallion"), &s).expect_err("refused");
    let ask = |f: fn(&mut SiliconeAsk)| {
        let mut a = SiliconeAsk::default();
        f(&mut a);
        settings([0.0, 0.0, 1.0], a)
    };
    assert!(refused(ask(|a| a.typed.viscosity_cp = Some(0.0))).contains("the mixed viscosity"));
    assert!(refused(ask(|a| a.elongation_pct = Some(-5.0))).contains("the elongation at break"));
    assert!(refused(ask(|a| a.vacuum_mbar = Some(30.0))).contains("go together"));
    assert!(
        refused(ask(|a| {
            a.vacuum_mbar = Some(2000.0);
            a.vacuum_min = Some(5.0);
        }))
        .contains("1013")
    );
    assert!(refused(ask(|a| a.silicone = Some("nope".into()))).contains("not a silicone"));
    let plastic = Settings {
        material: "pp".into(),
        ..settings([0.0, 0.0, 1.0], SiliconeAsk::default())
    };
    assert!(refused(plastic).contains("smooth-cast-300"));
    // The marks of injection molding are refused, not dropped.
    let hinge = Settings {
        hinges: vec![vec![1]],
        ..settings([0.0, 0.0, 1.0], SiliconeAsk::default())
    };
    assert!(refused(hinge).contains("a part for a silicone mold"));
}

/// The advice of the tab Pour: the first steps come before any silicone is mixed, and each step
/// names where it is from.
#[test]
fn the_advice_for_a_silicone_mold_names_its_sources() {
    let advice = mold::pour::advice(PROCESS)
        .expect("advice")
        .expect("for silicone");
    assert_eq!(advice.steps.len(), 11);
    assert!(advice.steps[0].safety && advice.steps[0].line.contains("hardness"));
    assert!(advice.steps[1].more.contains("20 min at 60 C"));
    let with_source = advice
        .steps
        .iter()
        .filter(|s| !s.sources.is_empty())
        .count();
    // Vibration alone has no source, and says so.
    assert_eq!(with_source, 10);
    let all: String = advice
        .steps
        .iter()
        .map(|s| format!("{} {}\n", s.line, s.more))
        .collect();
    for want in [
        "release between the halves",
        "24 h before anything is cast",
        "at most 5 %",
        "very thin first coat",
        "twice as high as the silicone",
        "90 min of working time at 10 C",
        "No source that we read gives a number",
    ] {
        assert!(all.contains(want), "no {want:?}");
    }
    assert!(mold::pour::advice("injection").expect("advice").is_none());
}
