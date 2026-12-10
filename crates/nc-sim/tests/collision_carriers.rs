//! Collision carriers (CamCraftLabs#121): solids that move with the spindle on a bed
//! mill whose table carries X and Y. Every expected hit is worked out by hand from
//! `tests/data/carrier-test-mill.toml` (tool tip at the program point, spindle nose
//! 2 in above it).

use std::path::PathBuf;

use nc_sim::{Machine, Outcome, load, report, simulate};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn carrier_machine() -> (nc_sim::Rules, Machine) {
    load(
        &data("carrier-test-mill.toml"),
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts"),
    )
    .expect("the carrier test machine loads")
}

fn check(body: &str) -> nc_sim::collision::Collision {
    let (rules, machine) = carrier_machine();
    let text = format!("G20 G17 G90 G94 G40 G49 G80 G54\nT1 M6\nG43 H1\nS3000 M3\n{body}\nM30\n");
    let run = simulate(&text, &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.not_simulated);
    let col = nc_sim::collision::check(&run, &machine);
    assert!(col.checked(), "{col:?}");
    col
}

fn one_hit(body: &str, piece: &str, solid: &str) {
    let col = check(body);
    assert_eq!(col.issues.len(), 1, "{:?}", col.issues);
    let issue = &col.issues[0];
    assert_eq!(issue.rule_id, "NS-COLLISION");
    let expected = format!("the {piece} meets the {solid}");
    assert!(issue.what.ends_with(&expected), "{}", issue.what);
    issue
        .to_finding("test.nc")
        .validate()
        .expect("the shared finding form");
}

#[test]
fn the_tool_into_the_table_is_still_reported() {
    one_hit("G1 Z-0.5 F30\n", "tool", "table");
}

#[test]
fn the_head_that_moves_with_the_spindle_is_reported_when_it_lands_on_the_table() {
    // At X11 the tool (x 10.875..11.125) and holder (x 10.625..11.375) pass beside the
    // table (x up to 10). At tip Z-2.5 the nose is at Z-0.5, so the head (x 9..13,
    // z -0.5..2.5) overlaps the table top by 0.5 in.
    one_hit("G0 Z2\nG0 X11\nG1 Z-2.5 F30\n", "head", "table");
}

#[test]
fn the_column_that_moves_with_the_spindle_in_x_and_y_is_reported_against_the_table() {
    // At Y-3 the column face is at y 9 in the program frame: 1 in inside the table.
    one_hit("G0 Z2\nG1 Y-3 F30\n", "column", "table");
}

#[test]
fn the_enclosure_that_moves_with_the_spindle_in_x_and_y_is_reported_against_the_table() {
    // At X-16 the enclosure wall is at x 9..10: 1 in inside the table.
    one_hit("G0 Z2\nG1 X-16 F30\n", "enclosure", "table");
}

#[test]
fn a_clear_program_and_a_clear_arc_meet_nothing_on_the_bed_mill() {
    let col = check("G0 Z2\nG1 X5 Y5 F30\nG2 X5 Y5 I5 J0\n");
    assert!(col.issues.is_empty(), "{:?}", col.issues);
}

#[test]
fn the_json_report_says_what_each_solid_moves_with() {
    let (rules, machine) = carrier_machine();
    let run = simulate("G20 G17 G90 G94\nG0 Z2\nM30\n", &rules, &machine);
    let value = report::json(&run, "test.nc", &machine).expect("json");
    let solids = value["collision"]["solids"].as_array().expect("solids");
    let moves = |name: &str| {
        solids
            .iter()
            .find(|s| s["name"] == name)
            .map(|s| s["moves_with"].clone())
    };
    assert_eq!(moves("table"), Some("table".into()));
    assert_eq!(moves("head"), Some("spindle".into()));
    assert_eq!(moves("column"), Some("spindle_xy".into()));
    assert_eq!(moves("enclosure"), Some("spindle_xy".into()));
}

fn carrier_file() -> String {
    std::fs::read_to_string(data("carrier-test-mill.toml")).expect("carrier test machine")
}

#[test]
fn a_solid_that_moves_with_the_spindle_cannot_overlap_the_tool_envelope() {
    assert!(Machine::from_toml(&carrier_file()).is_ok());

    // The head reaching 0.5 in below the nose would hold the holder (top 1 in below
    // the nose up to the nose) inside it at every position.
    let low_head =
        carrier_file().replacen("z_min = 0.0\nz_max = 3.0", "z_min = -0.5\nz_max = 3.0", 1);
    let err = Machine::from_toml(&low_head).expect_err("head around the holder");
    assert!(err.contains("geometry.head"), "{err}");

    // A column face 0.25 in from the spindle axis is inside the holder radius (0.375).
    let near_column = carrier_file().replacen("y_min = 12.0", "y_min = 0.25", 1);
    let err = Machine::from_toml(&near_column).expect_err("column inside the holder");
    assert!(err.contains("geometry.column"), "{err}");

    let unknown = carrier_file().replacen("moves_with = \"spindle\"", "moves_with = \"saddle\"", 1);
    assert!(Machine::from_toml(&unknown).is_err());
}
