//! The smaller points that were left of the silicone mold check (CamCraftLabs#1693): the weight of
//! a mold of two layers, the names of the box's fields, a backing with a value missing, filler
//! beside a backing of the table, the temperature of a data sheet, and a master off the board.
//! Provenance: our own tests on our own parts (data/mold/examples).

use machinability::brep::Brep;
use mold::silicone_ask::{SiliconeAsk, Typed};
use mold::silicone_check::PROCESS;
use mold::{Check, Settings};
use std::path::PathBuf;

fn example(name: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/examples")
        .join(format!("{name}.brep.json"));
    Brep::from_json(&std::fs::read_to_string(path).expect("a part")).expect("a brep")
}

fn checked(name: &str, pull: [f64; 3], ask: SiliconeAsk) -> Result<Check, String> {
    let s = Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull,
        silicone: ask,
        ..Settings::default()
    };
    mold::check(name, &example(name), &s)
}

fn text(name: &str, pull: [f64; 3], ask: SiliconeAsk) -> String {
    let c = checked(name, pull, ask).expect("a check");
    c.silicone.expect("facts").lines.join("\n")
}

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];
const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// One silicone gets a weight. With a backing the box holds two silicones in a split that is not
/// known, so the amount is a volume, and the line says why; a backing of the user's own counts too.
#[test]
fn a_mold_of_two_layers_gets_no_weight() {
    let one = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        box_length_mm: Some(80.0),
        box_width_mm: Some(60.0),
        ..SiliconeAsk::default()
    };
    let lines = text("blind-pocket", DOWN, one.clone());
    assert!(
        lines.contains("cm3 of silicone round the part: about"),
        "{lines}"
    );
    for two in [
        SiliconeAsk {
            backing: Some("dragon-skin-10-slow".into()),
            ..one.clone()
        },
        SiliconeAsk {
            backing_elongation_pct: Some(400.0),
            ..one.clone()
        },
    ] {
        let c = checked("blind-pocket", DOWN, two).expect("a check");
        let facts = c.silicone.expect("facts");
        assert!(facts.amounts.silicone_cm3.is_some() && facts.amounts.silicone_g.is_none());
        let lines = facts.lines.join("\n");
        assert!(lines.contains("face coat and backing together"), "{lines}");
        assert!(lines.contains("so no weight is given"), "{lines}");
    }
}

/// The length, the width and the height of the box are three fields, and each error names its own.
#[test]
fn each_side_of_the_box_has_its_own_name_in_the_error() {
    let refused = |ask: SiliconeAsk| checked("blind-pocket", DOWN, ask).expect_err("refused");
    let length = refused(SiliconeAsk {
        box_length_mm: Some(-1.0),
        ..SiliconeAsk::default()
    });
    assert!(length.contains("the inside length of the box"), "{length}");
    let width = refused(SiliconeAsk {
        box_width_mm: Some(0.0),
        ..SiliconeAsk::default()
    });
    assert!(width.contains("the inside width of the box"), "{width}");
    let height = refused(SiliconeAsk {
        box_mm: Some(-2.0),
        ..SiliconeAsk::default()
    });
    assert!(height.contains("the height of the box"), "{height}");
}

/// BBDINO gives no viscosity for its 15A. As the face coat the line sends the user to the fields
/// of Settings; as the backing, which has no such fields, it says that the list alone gives them.
#[test]
fn a_backing_with_a_missing_value_is_not_sent_to_fields_that_it_does_not_have() {
    let face = SiliconeAsk {
        silicone: Some("bbdino-15a".into()),
        ..SiliconeAsk::default()
    };
    let lines = text("blind-pocket", DOWN, face);
    assert!(lines.contains("Type them in Settings"), "{lines}");
    let backing = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        backing: Some("bbdino-15a".into()),
        ..SiliconeAsk::default()
    };
    let lines = text("blind-pocket", DOWN, backing);
    assert!(
        lines.contains("The backing silicone, poured behind"),
        "{lines}"
    );
    let line = lines
        .lines()
        .find(|l| l.starts_with("BBDINO 15A"))
        .expect("the backing's line");
    assert!(line.contains("the mixed viscosity"), "{line}");
    assert!(
        line.contains("The backing has no fields of its own"),
        "{line}"
    );
    assert!(!line.contains("Type them in Settings"), "{line}");
}

/// With filler in the silicone, a typed elongation of the face coat is the user's own. The backing
/// of the table still has the fresh silicone's value, and the finding says so of the backing, not
/// of the value that the user typed.
#[test]
fn filler_is_said_beside_a_backing_of_the_table_too() {
    let ask = SiliconeAsk {
        silicone: Some("smooth-sil-940".into()),
        backing: Some("dragon-skin-10-slow".into()),
        elongation_pct: Some(120.0),
        silicone_filled: true,
        ..SiliconeAsk::default()
    };
    let limit_of = |ask: SiliconeAsk| {
        let c = checked("grooved-ring", UP, ask).expect("a check");
        c.report.findings[0].why.limit.clone().expect("a limit")
    };
    let limit = limit_of(ask.clone());
    assert!(
        limit.contains("The value of the backing is of the fresh silicone"),
        "{limit}"
    );
    assert!(!limit.contains("That value is of the fresh"), "{limit}");
    // Nothing typed: the sentence is of the silicone, as before.
    let none = SiliconeAsk {
        elongation_pct: None,
        ..ask.clone()
    };
    let limit = limit_of(none);
    assert!(
        limit.contains("That value is of the fresh silicone"),
        "{limit}"
    );
    // Both typed: both are the user's own, and nothing is said.
    let both = SiliconeAsk {
        backing_elongation_pct: Some(300.0),
        ..ask
    };
    assert!(!limit_of(both).contains("fresh silicone"));
}

/// Most sheets are for 23 C and Siraya's for 25 C: 27 C is warm beside the one and near the
/// other. A pot life that the user typed gets a line of its own beside the warm room.
#[test]
fn the_room_is_held_against_the_temperature_of_the_silicones_own_sheet() {
    let room = |silicone: &str, c: f64, typed: Option<f64>| {
        let ask = SiliconeAsk {
            silicone: Some(silicone.into()),
            room_c: Some(c),
            typed: Typed {
                pot_life_min: typed,
                ..Typed::default()
            },
            ..SiliconeAsk::default()
        };
        text("blind-pocket", DOWN, ask)
    };
    let warm = room("mold-star-30", 27.0, None);
    assert!(warm.contains("The room is at 27.0 C and the values of a data sheet are for 23 C"));
    assert!(!warm.contains("A pot life that you typed"), "{warm}");
    assert!(!room("siraya-defiant-15", 27.0, None).contains("The room is at"));
    let hot = room("siraya-defiant-15", 29.0, None);
    assert!(
        hot.contains("data sheet are for 25 C. In the warmth"),
        "{hot}"
    );
    let cold = room("siraya-defiant-15", 21.0, None);
    assert!(
        cold.contains("data sheet are for 25 C. In the cold"),
        "{cold}"
    );
    let typed = room("mold-star-30", 30.0, Some(20.0));
    assert!(
        typed.contains("A pot life that you typed is taken as it is"),
        "{typed}"
    );
    assert!(!room("mold-star-30", 23.0, Some(20.0)).contains("A pot life that you typed"));
    // A Defiant backing behind another silicone: 27 C is warm for the face coat's 23 C sheet, and
    // 21 C is cold for the backing's 25 C sheet.
    let two = |c: f64| {
        let ask = SiliconeAsk {
            silicone: Some("mold-star-30".into()),
            backing: Some("siraya-defiant-15".into()),
            room_c: Some(c),
            ..SiliconeAsk::default()
        };
        text("blind-pocket", DOWN, ask)
    };
    assert!(two(27.0).contains("are for 23 C. In the warmth"));
    assert!(two(21.0).contains("are for 25 C. In the cold"));
    assert!(!two(24.0).contains("The room is at"));
}

/// A master that is held off the board has silicone under it: the mold is closed below and must
/// be opened, and the amount for a box leaves that layer out. On the board neither is said.
#[test]
fn a_master_off_the_board_is_said_to_close_the_mold_below() {
    let on = SiliconeAsk {
        silicone: Some("mold-star-30".into()),
        box_length_mm: Some(80.0),
        box_width_mm: Some(60.0),
        ..SiliconeAsk::default()
    };
    let lines = text("blind-pocket", DOWN, on.clone());
    assert!(!lines.contains("held off the board"), "{lines}");
    let off = SiliconeAsk { board: false, ..on };
    let lines = text("blind-pocket", DOWN, off.clone());
    assert!(lines.contains("the mold is closed all round"), "{lines}");
    assert!(lines.contains("is not counted in this amount"), "{lines}");
    assert!(
        lines.contains("nor in the height that a vacuum on the box needs"),
        "{lines}"
    );
    // Without a box there is no amount to correct.
    let no_box = SiliconeAsk {
        box_length_mm: None,
        ..off
    };
    let lines = text("blind-pocket", DOWN, no_box);
    assert!(lines.contains("the mold is closed all round"), "{lines}");
    assert!(!lines.contains("is not counted in this amount"), "{lines}");
}
