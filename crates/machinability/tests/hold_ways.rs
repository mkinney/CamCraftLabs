//! The ways to hold each setup of the plan (CamCraftLabs#1084): the machinist's answer for each
//! stored part is written down here before the code that computes it, and the table of holding
//! methods checks its own sources like the rules do.
//!
//! The machinist's answers (default settings: top only, 3 mm of grip, a 101.6 mm / 4 in vise):
//!
//! - `plain_block` (60 x 40 x 20): in a vise with plain jaws on faces 0 and 1 - two parallel
//!   faces, nothing past the jaws, and the part spans 40 mm along the jaws, inside a 4 in vise.
//!   Step jaws also work: the part is only 20 mm tall.
//! - `low_plate` (80 x 50 x 12): the same, and the 12 mm height is the classic case for step
//!   jaws. With a 40 mm vise the part (50 mm along the jaws) is wider than the vise: soft jaws.
//! - `round_bar` (R15 x 60 standing): the plan seats the bar on its end disc (face 1), but round
//!   stock is held round: a chuck or collet standing (no marks) first, V jaws (lying or standing)
//!   next, soft jaws cut to the round outline last. Turned to a side setup (the bar across the
//!   jaws), V jaws come first and the vise on the end discs (faces 1 and 2) is the third way.
//! - `thin_plate` (80 x 50 x 2): 2 mm is too thin for the jaws: tape, glue or a vacuum table
//!   first (no clamping pressure), toe clamps over the edges second, soft jaws to the outline
//!   third. A frame of stock left round the part (tabs) is the stock design behind it.
//! - `no_clamp` (no two parallel faces): soft jaws cut to the outline - there is no pair for
//!   plain jaws (MACH-CLAMP fires); the flat bottom also seats it on a plate.
//! - `through_holes` (60 x 40 x 10, four D6): the vise on faces 1 and 2 works - the holes do not
//!   stop the jaws - and step jaws too (the plate is 10 mm tall). The through holes also let the
//!   plate be screwed to a fixture plate when it is thin: that way appears when the plan seats
//!   the part instead of gripping it.

mod common;

use common::data;
use machinability::plan::{Hold, Setup};
use machinability::{Settings, analyze, holdways, reader};

fn analyse(name: &str, s: &Settings) -> machinability::Analysis {
    let b = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load");
    analyze(name, &b, s).expect("analyze")
}

/// The ids of the ways offered for setup `i`, best first.
fn ids(a: &machinability::Analysis, i: usize) -> Vec<String> {
    a.hold_ways[i].iter().map(|w| w.id.clone()).collect()
}

fn reason(a: &machinability::Analysis, i: usize, j: usize) -> &str {
    &a.hold_ways[i][j].reason
}

#[test]
fn a_plain_block_is_held_in_a_vise_and_step_jaws_are_the_alternative() {
    let a = analyse("plain_block", &Settings::default());
    assert_eq!(a.setup_plan.len(), 1);
    assert_eq!(a.setup_plan[0].hold, Hold::Vise { faces: [0, 1] });
    assert_eq!(ids(&a, 0), ["vise", "step_jaws"]);
    // The reason is from this part: the two faces, the span along the jaws and the vise setting.
    let why = reason(&a, 0, 0);
    assert!(why.contains("two parallel faces (0 and 1)"), "{why}");
    assert!(why.contains("40.0 mm along the jaws"), "{why}");
    assert!(why.contains("101.6 mm vise"), "{why}");
    // ... and the height that makes step jaws worth naming.
    assert!(
        reason(&a, 0, 1).contains("20.0 mm tall"),
        "{}",
        reason(&a, 0, 1)
    );
}

#[test]
fn a_low_plate_gets_step_jaws_beside_the_vise_and_soft_jaws_when_the_vise_is_small() {
    let a = analyse("low_plate", &Settings::default());
    assert_eq!(a.setup_plan[0].hold, Hold::Vise { faces: [0, 1] });
    assert_eq!(ids(&a, 0), ["vise", "step_jaws"]);
    assert!(
        reason(&a, 0, 1).contains("12.0 mm tall"),
        "{}",
        reason(&a, 0, 1)
    );
    // A 40 mm vise cannot span the 50 mm of the plate along the jaws: soft jaws, and the reason
    // says so.
    let s = Settings {
        vise_width: 40.0,
        ..Settings::default()
    };
    let a = analyse("low_plate", &s);
    assert_eq!(ids(&a, 0), ["soft_jaws"]);
    let why = reason(&a, 0, 0);
    assert!(why.contains("50.0 mm along the jaws"), "{why}");
    assert!(why.contains("wider than a 40.0 mm vise"), "{why}");
}

#[test]
fn a_round_bar_is_offered_a_chuck_or_v_jaws_before_the_seat_of_the_plan() {
    let b = reader::load(&data("parts/round_bar.brep.json")).expect("load");
    let a = analyze("round_bar", &b, &Settings::default()).expect("analyze");
    // The plan seats the standing bar on its bottom disc; the advice puts the round ways first.
    assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 1 });
    assert_eq!(ids(&a, 0), ["chuck_collet", "v_jaw", "soft_jaws"]);
    assert!(
        reason(&a, 0, 0).contains("the part is round"),
        "{}",
        reason(&a, 0, 0)
    );
    // Turned to a side setup, the bar lies across the jaws: V jaws first, then the chuck, then
    // the vise on the two end discs.
    let side = Setup {
        side: "right".into(),
        direction: [1.0, 0.0, 0.0],
        faces: vec![],
        hold: Hold::Vise { faces: [1, 2] },
    };
    let ways = holdways::advices(&b, &[side], &Settings::default()).expect("advices");
    let got: Vec<&str> = ways[0].iter().map(|w| w.id.as_str()).collect();
    assert_eq!(got, ["v_jaw", "chuck_collet", "vise"], "{got:?}");
}

#[test]
fn a_thin_sheet_is_held_with_no_pressure_first() {
    let a = analyse("thin_plate", &Settings::default());
    assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 4 });
    assert_eq!(ids(&a, 0), ["tape_glue_vacuum", "toe_clamps", "soft_jaws"]);
    let why = reason(&a, 0, 0);
    assert!(why.contains("2.0 mm thin"), "{why}");
}

#[test]
fn a_part_with_no_parallel_faces_gets_soft_jaws() {
    let a = analyse("no_clamp", &Settings::default());
    assert!(matches!(a.setup_plan[0].hold, Hold::Seat { .. }));
    assert_eq!(ids(&a, 0), ["soft_jaws"]);
    assert_eq!(reason(&a, 0, 0), "no two faces the jaws can grip");
}

#[test]
fn through_holes_do_not_stop_the_vise_and_their_own_holes_hold_a_seated_plate() {
    let a = analyse("through_holes", &Settings::default());
    assert_eq!(a.setup_plan[0].hold, Hold::Vise { faces: [1, 2] });
    assert_eq!(ids(&a, 0), ["vise", "step_jaws"]);
    // The plan seats the plate instead of gripping it: its own through holes (faces 6 to 9, not
    // cut in this setup) then hold it to a plate.
    let b = reader::load(&data("parts/through_holes.brep.json")).expect("load");
    let seated = Setup {
        side: "top".into(),
        direction: [0.0, 0.0, 1.0],
        faces: vec![5],
        hold: Hold::Seat { face: 0 },
    };
    let ways = holdways::advices(&b, &[seated], &Settings::default()).expect("advices");
    let got: Vec<&str> = ways[0].iter().map(|w| w.id.as_str()).collect();
    assert_eq!(got, ["own_holes", "soft_jaws"], "{got:?}");
}

#[test]
fn the_ways_render_in_words() {
    let a = analyse("plain_block", &Settings::default());
    let w = &a.hold_ways[0][0];
    let line = holdways::way_line(w);
    assert!(line.starts_with(&w.name), "{line}");
    assert!(
        line.contains(&w.reason) && line.contains(&w.watch),
        "{line}"
    );
    let all = holdways::lines(&a.hold_ways[0]);
    assert!(all.contains("; or "), "{all}");
    let panel = holdways::panel_line("top", &a.hold_ways[0]);
    assert!(panel.starts_with("hold top: "), "{panel}");
}

#[test]
fn the_table_checks_its_own_sources_like_the_rules() {
    let rows = holdways::rows().expect("rows");
    assert!(
        holdways::check(&rows).is_empty(),
        "{:?}",
        holdways::check(&rows)
    );
    // One row per condition, and every condition of the code is offered by a row.
    let mut when: Vec<&str> = rows.iter().map(|r| r.when.as_str()).collect();
    when.sort_unstable();
    let mut conditions: Vec<&str> = holdways::CONDITIONS.to_vec();
    conditions.sort_unstable();
    assert_eq!(when, conditions);
    for r in &rows {
        assert!(!r.id.is_empty() && !r.name.is_empty(), "{:?}", r.id);
        assert!(!r.suits.is_empty() && !r.watch.is_empty(), "{}", r.id);
        assert!(!r.source.is_empty(), "{}", r.id);
    }
}

#[test]
fn the_vise_width_is_a_setting_the_cli_takes() {
    let file = data("parts/low_plate.brep.json");
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &file, "--vise-width", "40", "--format", "text"])
        .output()
        .expect("run machinability");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).expect("utf-8");
    assert!(text.contains("wider than a 40.0 mm vise"), "{text}");
    // The six sides change nothing here: the plate is still one setup from the top.
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &file, "--directions", "6", "--format", "text"])
        .output()
        .expect("run machinability");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).expect("utf-8");
    assert!(text.contains("held in a vise on faces 0 and 1"), "{text}");
}
