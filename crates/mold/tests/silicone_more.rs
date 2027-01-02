//! More of the silicone mold check (CamCraftLabs#961): one way up or all six, the vents, the
//! thinnest wall beside the gap that fills, the backing's own bubbles and the amounts, on the
//! example parts of CamCraftLabs#970 with answers worked by hand.
//! Provenance: our own tests on our own parts (data/mold/examples).

use machinability::brep::Brep;
use mold::silicone_ask::{Fill, SiliconeAsk, Typed};
use mold::silicone_check::PROCESS;
use mold::{Check, Settings};
use std::path::PathBuf;

fn example(name: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/examples")
        .join(format!("{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a brep")
}

fn check(name: &str, pull: [f64; 3], ask: SiliconeAsk) -> Check {
    let s = Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull,
        silicone: ask,
        ..Settings::default()
    };
    mold::check(name, &example(name), &s).expect("a check")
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

/// One way up, or all six (CamCraftLabs#961). The blind pocket opens toward -Z: with +Z up it
/// stands on the board, which closes its 3.6 cm3; every other way up loses nothing, and the first
/// of them is named. Without the switch only the chosen way is worked out.
#[test]
fn the_trapped_air_is_worked_out_one_way_up_or_all_six() {
    let one = check("blind-pocket", [0.0, 0.0, 1.0], SiliconeAsk::default());
    assert!(one.silicone.as_ref().expect("facts").directions.is_empty());
    assert!(!text(&one).contains("by the way up"));
    let all = SiliconeAsk {
        all_directions: true,
        ..SiliconeAsk::default()
    };
    let c = check("blind-pocket", [0.0, 0.0, 1.0], all);
    let facts = c.silicone.as_ref().expect("facts");
    let labels: Vec<&str> = facts.directions.iter().map(|d| d.label.as_str()).collect();
    assert_eq!(labels, ["+Z", "-Z", "+Y", "-Y", "+X", "-X"]);
    assert!((facts.directions[0].board_cm3 - 3.6).abs() < 0.05);
    assert!(facts.directions[1..].iter().all(|d| d.board_cm3 == 0.0));
    let text = text(&c);
    assert!(
        text.contains("while the silicone is poured, by the way up: +Z 0.00 cm3 and 3.60 cm3 closed by the board, -Z 0.00 cm3"),
        "{text}"
    );
    assert!(
        text.contains("The mold loses the least of the shape with -Z up"),
        "{text}"
    );
    // The findings stay those of the way up that was chosen.
    assert!(rules(&c).is_empty());
    // Held off the board the same pocket is trapped air, and it is in the list as air.
    let off = SiliconeAsk {
        all_directions: true,
        board: false,
        ..SiliconeAsk::default()
    };
    let c = check("blind-pocket", [0.0, 0.0, 1.0], off);
    let facts = c.silicone.as_ref().expect("facts");
    assert!((facts.directions[0].air_cm3[0] - 3.6).abs() < 0.05);
    assert_eq!(facts.directions[0].board_cm3, 0.0);
    // Where a vent would let that air out: the highest point of the pocket, with its faces.
    assert_eq!(facts.vents.len(), 1);
    let vent = &facts.vents[0];
    assert_eq!(vent.pour, "silicone");
    assert!((vent.volume_cm3 - 3.6).abs() < 0.05 && (vent.height_mm - 12.0).abs() < 0.2);
    assert_eq!(vent.faces, c.marks[0].faces);
}

/// The facts say where the stretch was not measured (CamCraftLabs#961): the pocket holds the
/// silicone when the part leaves across it, and the pipe has no flat face to lie on.
#[test]
fn the_facts_say_where_the_stretch_is_not_measured() {
    for (part, pull, measured, held) in [
        ("blind-pocket", [0.0, 0.0, 1.0], true, false),
        ("blind-pocket", [1.0, 0.0, 0.0], true, true),
        ("grooved-ring", [0.0, 0.0, 1.0], true, false),
        ("flanged-pipe", [1.0, 0.0, 0.0], false, true),
    ] {
        let c = check(part, pull, SiliconeAsk::default());
        let facts = c.silicone.as_ref().expect("facts");
        let got = (facts.stretch_measured, facts.stretch_held > 0);
        assert_eq!(got, (measured, held), "{part} {pull:?}");
    }
}

/// The thinnest wall of the housing beside the gap that the resin runs through (CamCraftLabs#961).
/// The housing is 2 mm thick. A resin of 100,000 cP with 5 min of pot life fills a gap of the
/// part's height only when it is about 2.9 mm wide, so the wall may not fill; one of 600 cP with
/// 40 min fills under a tenth of a millimetre.
#[test]
fn the_thinnest_wall_is_set_beside_the_gap_that_fills() {
    let resin = |viscosity_cp: f64, pot_life_min: f64| SiliconeAsk {
        cast: Typed {
            viscosity_cp: Some(viscosity_cp),
            pot_life_min: Some(pot_life_min),
            density_g_cm3: Some(1.0),
            ..Typed::default()
        },
        ..SiliconeAsk::default()
    };
    let thick = check("housing-side-hole", [0.0, 0.0, 1.0], resin(100_000.0, 5.0));
    let wall = thick
        .silicone
        .as_ref()
        .expect("facts")
        .thin_wall
        .clone()
        .expect("a wall");
    assert!(wall.mm > 1.5 && wall.mm < 2.1, "{}", wall.mm);
    assert!(!wall.faces.is_empty());
    let gap = thick
        .silicone
        .as_ref()
        .expect("facts")
        .cast
        .as_ref()
        .expect("cast");
    assert!(gap.estimate.expect("estimate").gap_mm > wall.mm);
    assert!(
        text(&thick).contains("so this wall may not fill"),
        "{}",
        text(&thick)
    );
    let thin = check("housing-side-hole", [0.0, 0.0, 1.0], resin(600.0, 40.0));
    assert!(text(&thin).contains("wider than the"), "{}", text(&thin));
    assert!(!text(&thin).contains("may not fill"));
    // With no viscosity the wall is given alone.
    let none = check("housing-side-hole", [0.0, 0.0, 1.0], SiliconeAsk::default());
    assert!(text(&none).contains("The thinnest wall of the part is"));
    assert!(!text(&none).contains("runs through"));
}

/// The backing is a pour of its own, and the amounts (CamCraftLabs#961). The blind pocket is
/// 50 x 40 x 30 mm less 3.6 cm3: 56.4 cm3, so 62.0 g of a resin of 1.1 g/cm3. A box of 80 x 60 mm
/// filled to 30 + 12.7 = 42.7 mm holds 204.96 cm3, so 148.56 cm3 of silicone: 166.4 g of Mold
/// Star 30 at 1.12 g/cm3.
#[test]
fn the_backing_has_its_own_bubbles_and_the_amounts_are_worked_out() {
    let ask = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        backing: Some("dragon-skin-10-slow".into()),
        cast: Typed {
            density_g_cm3: Some(1.1),
            ..Typed::default()
        },
        box_length_mm: Some(80.0),
        box_width_mm: Some(60.0),
        ..SiliconeAsk::default()
    };
    let c = check("blind-pocket", [0.0, 0.0, -1.0], ask.clone());
    let facts = c.silicone.as_ref().expect("facts");
    let backing = facts.backing.as_ref().expect("a backing");
    assert_eq!(backing.viscosity_cp, Some(23000.0));
    assert!(backing.estimate.is_some());
    let a = &facts.amounts;
    assert!((a.part_cm3 - 56.4).abs() < 0.05, "{}", a.part_cm3);
    assert!((a.cast_g.expect("grams") - 62.04).abs() < 0.1);
    assert!((a.silicone_cm3.expect("silicone") - 148.56).abs() < 0.1);
    // Two layers have two densities in a split that is not known: no weight (silicone_left.rs).
    assert!(a.silicone_g.is_none());
    let lines = text(&c);
    for want in [
        "The backing silicone, poured behind the face coat",
        "Dragon Skin 10 Slow (grade reference): 23000 cP",
        "The part is 56.4 cm3: about 62.0 g of",
        "A box of 80.0 x 60.0 mm inside, filled to 42.7 mm, takes about 148.6 cm3 of silicone round the part, face coat and backing together",
    ] {
        assert!(lines.contains(want), "no {want:?} in {lines}");
    }
    // A box that the part does not fit in, and no box at all.
    let small = SiliconeAsk {
        box_length_mm: Some(20.0),
        box_width_mm: Some(20.0),
        ..ask.clone()
    };
    let small = check("blind-pocket", [0.0, 0.0, -1.0], small);
    assert!(text(&small).contains("is too small for this part"));
    let none = SiliconeAsk {
        box_length_mm: None,
        ..ask
    };
    let none = check("blind-pocket", [0.0, 0.0, -1.0], none);
    assert!(
        none.silicone
            .as_ref()
            .expect("facts")
            .amounts
            .silicone_cm3
            .is_none()
    );
    assert!(!text(&none).contains("A box of"));
}

/// A silicone that carries filler, such as recycled silicone (CamCraftLabs#961): no bubble size is
/// given for it or for its backing, the stretch finding says that the elongation at break is the
/// fresh silicone's, and the amount is a volume with no weight. The stretch itself, 25 % on the
/// grooved ring, is the shape's and stays.
#[test]
fn a_silicone_with_filler_gets_no_bubble_sizes_and_no_borrowed_limit() {
    let ask = SiliconeAsk {
        silicone: Some("smooth-sil-940".into()),
        backing: Some("dragon-skin-10-slow".into()),
        silicone_filled: true,
        box_length_mm: Some(80.0),
        box_width_mm: Some(80.0),
        ..SiliconeAsk::default()
    };
    let c = check("grooved-ring", [0.0, 0.0, 1.0], ask.clone());
    let facts = c.silicone.as_ref().expect("facts");
    assert!(facts.silicone.estimate.is_none());
    assert!(facts.backing.as_ref().is_some_and(|b| b.estimate.is_none()));
    assert!((facts.most_stretch_pct - 25.0).abs() < 0.3);
    assert!(facts.amounts.silicone_cm3.is_some() && facts.amounts.silicone_g.is_none());
    let lines = text(&c);
    assert!(
        lines.contains("The silicone carries filler, so no bubble sizes are given for it"),
        "{lines}"
    );
    assert!(
        !lines.contains("35000 cP") && !lines.contains("The backing silicone"),
        "{lines}"
    );
    assert!(
        lines.contains("cm3 of silicone and filler together"),
        "{lines}"
    );
    assert_eq!(rules(&c), ["RESIN-STRETCH"]);
    let f = &c.report.findings[0];
    assert_eq!(f.severity, findings::Severity::Note);
    let limit = f.why.limit.as_deref().expect("a limit");
    assert!(limit.contains("300.0 %"), "{limit}");
    assert!(
        limit.contains("That value is of the fresh silicone"),
        "{limit}"
    );
    // An elongation that the user measured on their own mix is taken as it is, when the backing
    // has one too (a backing of the table keeps the fresh value: silicone_left.rs).
    let measured = SiliconeAsk {
        elongation_pct: Some(120.0),
        backing_elongation_pct: Some(300.0),
        ..ask.clone()
    };
    let c = check("grooved-ring", [0.0, 0.0, 1.0], measured);
    let limit = c.report.findings[0].why.limit.clone().expect("a limit");
    assert!(
        limit.contains("120.0 %") && !limit.contains("fresh silicone"),
        "{limit}"
    );
    // Without the switch nothing of this is said.
    let fresh = SiliconeAsk {
        silicone_filled: false,
        ..ask
    };
    let c = check("grooved-ring", [0.0, 0.0, 1.0], fresh);
    assert!(!text(&c).contains("carries filler"));
    assert!(
        c.silicone
            .as_ref()
            .expect("facts")
            .silicone
            .estimate
            .is_some()
    );
}

/// The way up of the silicone pour and the way up of the filling are two choices
/// (CamCraftLabs#961). Left alone the mold is turned over; it can be filled the same way up, or
/// along an axis of its own. The six ways of each pour do not depend on what was chosen.
#[test]
fn the_mold_is_filled_a_way_of_its_own() {
    let up = [0.0, 0.0, 1.0];
    let with = |fill| SiliconeAsk {
        fill,
        all_directions: true,
        ..SiliconeAsk::default()
    };
    let turned = check("blind-pocket", up, with(Fill::Turned));
    let facts = turned.silicone.as_ref().expect("facts");
    assert_eq!((facts.silicone_up, facts.fill_up), (up, [0.0, 0.0, -1.0]));
    assert!(
        text(&turned)
            .starts_with("The silicone is poured with +Z up, and the mold is filled with -Z up.")
    );
    let same = check("blind-pocket", up, with(Fill::Same));
    assert_eq!(same.silicone.as_ref().expect("facts").fill_up, up);
    let side = check("blind-pocket", up, with(Fill::read("+x").expect("a way")));
    let side_facts = side.silicone.as_ref().expect("facts");
    assert_eq!(side_facts.fill_up, [1.0, 0.0, 0.0]);
    assert!(text(&side).contains("the mold is filled with +X up"));
    // Two sentences, one for each pour, each with its own best.
    let lines = &side_facts.lines;
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Trapped air while the silicone is poured, by the way up"))
    );
    assert!(lines.iter().any(|l| {
        l.starts_with("Trapped air in the casting, by the way up while the mold is filled")
    }));
    let air = |c: &Check| -> Vec<[f64; 2]> {
        let f = c.silicone.as_ref().expect("facts");
        f.directions.iter().map(|d| d.air_cm3).collect()
    };
    assert_eq!(air(&turned), air(&side));
    assert_eq!(Fill::read("turned"), Ok(Fill::Turned));
    assert!(Fill::read("sideways").is_err());
}

/// What a look at the built mold found is a finding of the check: the rating, the list and the
/// shop report count it, in the order of the list (most serious first), and the part's own findings
/// keep their faces.
#[test]
fn a_finding_of_the_built_mold_counts_in_the_check_of_its_part() {
    let alone = check("grooved-ring", [0.0, 0.0, 1.0], SiliconeAsk::default());
    let mut of_mold = alone.report.findings[0].clone();
    of_mold.rule_id = "RESIN-INSERT".into();
    of_mold.severity = findings::Severity::WillFail;
    of_mold.what = "Insert 1: inside the part".into();
    let ask = SiliconeAsk {
        built: vec![of_mold.clone()],
        ..SiliconeAsk::default()
    };
    let both = check("grooved-ring", [0.0, 0.0, 1.0], ask);
    // The part's finding is a note, so what will fail in the mold stands before it.
    assert_eq!(both.report.findings[0], of_mold);
    assert_eq!(both.report.findings[1..], alone.report.findings[..]);
    assert_eq!(both.marks.len(), both.report.findings.len());
    assert!(both.marks[0].faces.is_empty() && both.marks[0].rule_id == "RESIN-INSERT");
    for (with, before) in both.marks[1..].iter().zip(&alone.marks) {
        assert_eq!(
            (&with.rule_id, &with.faces),
            (&before.rule_id, &before.faces)
        );
    }
    assert!(both.rating.score < alone.rating.score);
    assert_ne!(both.rating.verdict, alone.rating.verdict);
    let shop = mold::shop::report(&both, &[]);
    let text = format!("{shop:?}");
    assert!(text.contains("Insert 1: inside the part"), "{text}");
}

/// The layer of silicone over the part is 12.7 mm when none is given, and a line says so.
#[test]
fn the_default_layer_over_the_part_is_said() {
    let lines = |ask| {
        let c = check("grooved-ring", [0.0, 0.0, 1.0], ask);
        c.silicone.expect("facts").lines.join("\n")
    };
    let plain = lines(SiliconeAsk::default());
    assert!(plain.contains("12.7 mm is taken"), "{plain}");
    let given = lines(SiliconeAsk {
        over_mm: Some(20.0),
        ..SiliconeAsk::default()
    });
    assert!(!given.contains("is taken"), "{given}");
}

/// The options of a silicone mold are refused for another process: they would be ignored there.
#[test]
fn the_silicone_options_are_refused_for_another_process() {
    let ask = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        ..SiliconeAsk::default()
    };
    assert!(ask.only_for(PROCESS).is_ok());
    let said = ask.only_for("injection").expect_err("refused");
    assert!(
        said.contains("--process resin-silicone") && said.contains("injection"),
        "{said}"
    );
    assert!(SiliconeAsk::default().only_for("injection").is_ok());
}
