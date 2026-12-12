//! Machine geometry and collision (CamCraftLabs#176): seeded hits, a clear path,
//! sourced values, and "not simulated" when the machine file gives no geometry.

mod common;

use std::path::PathBuf;

use findings::Severity;
use nc_sim::{Machine, Outcome, load, report, simulate};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn collision_machine() -> (nc_sim::Rules, Machine) {
    load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/collision-test-mill.toml"),
        &root().join("data/ncfacts"),
    )
    .expect("the collision test machine loads")
}

fn run_with(body: &str) -> (nc_sim::Rules, Machine, nc_sim::Run) {
    let (rules, machine) = collision_machine();
    let text = format!("G20 G17 G90 G94 G40 G49 G80 G54\nT1 M6\nG43 H1\nS3000 M3\n{body}\nM30\n");
    let run = simulate(&text, &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.not_simulated);
    (rules, machine, run)
}

#[test]
fn a_tool_move_into_the_table_is_reported() {
    let (_rules, machine, run) = run_with("G1 Z-0.5 F30\n");
    let col = nc_sim::collision::check(&run, &machine);
    assert!(col.checked(), "{col:?}");
    assert_eq!(col.issues.len(), 1, "{:?}", col.issues);
    let issue = &col.issues[0];
    assert_eq!(issue.rule_id, "NS-COLLISION");
    assert_eq!(issue.severity, Severity::Unsafe);
    assert!(
        issue.what.contains("tool") && issue.what.contains("table"),
        "{}",
        issue.what
    );
    let finding = issue.to_finding("test.nc");
    finding.validate().expect("the shared finding form");
}

#[test]
fn a_holder_move_into_the_column_is_reported() {
    let (_rules, machine, run) = run_with("G1 X7 F30\n");
    let col = nc_sim::collision::check(&run, &machine);
    assert!(col.checked(), "{col:?}");
    assert_eq!(col.issues.len(), 1, "{:?}", col.issues);
    let issue = &col.issues[0];
    assert!(
        issue.what.contains("holder") && issue.what.contains("column"),
        "{}",
        issue.what
    );
}

#[test]
fn a_clear_program_and_a_clear_arc_have_no_collision_finding() {
    let (_rules, machine, run) = run_with("G0 Z2\nG1 X5 Y5 F30\n");
    let col = nc_sim::collision::check(&run, &machine);
    assert!(col.checked(), "{col:?}");
    assert!(col.issues.is_empty(), "{:?}", col.issues);

    let (_rules, machine, run) = run_with("G0 Z2\nG2 X5 Y5 I5 J0 F30\n");
    let col = nc_sim::collision::check(&run, &machine);
    assert!(col.checked(), "{col:?}");
    assert!(col.issues.is_empty(), "{:?}", col.issues);
}

#[test]
fn a_compensated_move_is_not_simulated_and_its_programmed_path_is_still_checked() {
    for (z, hits) in [("2", 0), ("-0.5", 1)] {
        let (_rules, machine, run) = run_with(&format!(
            "G0 Z2\nG41 D1 G1 X1 Y1 F30\nG1 Z{z}\nG40 G1 X1 Y1\n"
        ));
        let col = nc_sim::collision::check(&run, &machine);
        assert!(!col.checked(), "{col:?}");
        let why = col.not_simulated.join("; ");
        assert!(why.contains("G41/G42"), "{why}");
        assert_eq!(col.issues.is_empty(), hits == 0, "{:?}", col.issues);
    }
}

#[test]
fn the_real_770mx_file_alone_is_not_simulated_and_says_what_is_missing() {
    let (rules, machine) = common::rules_and_machine();
    let run = simulate("G20 G17 G90 G94\nG1 Z-1 F30\nM30\n", &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted);
    let col = nc_sim::collision::check(&run, &machine);
    assert!(!col.checked());
    assert!(col.issues.is_empty());
    let why = col.not_simulated.join("; ");
    assert!(!why.contains("geometry.table"), "the table is there: {why}");
    assert!(why.contains("--work-offset"), "{why}");
    assert!(col.checked_against.is_empty(), "nothing ran: {col:?}");
    assert!(why.contains("geometry.column"), "{why}");
    assert!(why.contains("geometry.head"), "{why}");
    assert!(why.contains("geometry.enclosure"), "{why}");
    assert!(why.contains("[collision]"), "{why}");
}

#[test]
fn the_json_report_names_the_solids_tool_and_findings() {
    let (_rules, machine, run) = run_with("G1 Z-0.5 F30\n");
    let value = report::json(&run, "test.nc", &machine).expect("json");
    assert_eq!(value["collision"]["status"], "checked");
    assert_eq!(
        value["collision"]["solids"]
            .as_array()
            .expect("solids")
            .len(),
        4
    );
    assert_eq!(value["collision"]["tool"]["diameter"], 0.25);
    let findings = value["findings"]["findings"].as_array().expect("findings");
    assert!(findings.iter().any(|f| f["rule_id"] == "NS-COLLISION"));
}

fn machine_with(extra: &str) -> Result<Machine, String> {
    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"),
    )
    .expect("motion test machine");
    Machine::from_toml(&format!("{base}{extra}"))
}

const TABLE: &str = "[geometry.table]\nsource = \"test\"\nbasis = \"manual\"\nx_min = -1.0\nx_max = 1.0\ny_min = -1.0\ny_max = 1.0\nz_min = -1.0\nz_max = 0.0\n";
const TOOL: &str = "[collision]\nsource = \"test\"\nbasis = \"calibration\"\ndiameter = 0.25\nlength = 1.0\nholder_diameter = 0.0\nholder_length = 0.0\n";

#[test]
fn geometry_and_tool_values_need_a_source_and_a_manual_page() {
    assert!(machine_with(&format!("{TABLE}{TOOL}")).is_err());
    let no_page = TABLE.replace("basis = \"manual\"", "basis = \"calibration\"");
    assert!(machine_with(&format!("{no_page}{TOOL}")).is_ok());
    // Printed pages start at 1, for a solid and for the tool.
    let paged = |t: &str, page: u32| {
        let basis = format!("basis = \"manual\"\npage = {page}\n");
        t.replace("basis = \"manual\"\n", &basis)
            .replace("basis = \"calibration\"\n", &basis)
    };
    assert!(machine_with(&format!("{}{}", paged(TABLE, 3), paged(TOOL, 4))).is_ok());
    for (table, tool) in [(0, 4), (3, 0)] {
        let e = machine_with(&format!("{}{}", paged(TABLE, table), paged(TOOL, tool)))
            .expect_err("no page 0");
        assert!(e.contains("needs its `page`"), "{e}");
    }
    let no_source = TABLE.replace("source = \"test\"", "source = \" \"");
    assert!(machine_with(&format!("{no_source}{TOOL}")).is_err());
    let flat = TABLE.replace("z_max = 0.0", "z_max = -1.0");
    assert!(machine_with(&format!("{flat}{TOOL}")).is_err());
    let bad_tool = TOOL.replace("diameter = 0.25", "diameter = 0.0");
    assert!(machine_with(&format!("{TABLE}{bad_tool}")).is_err());
    let half_holder = TOOL.replace("holder_diameter = 0.0", "holder_diameter = 0.5");
    assert!(machine_with(&format!("{TABLE}{half_holder}")).is_err());
}
