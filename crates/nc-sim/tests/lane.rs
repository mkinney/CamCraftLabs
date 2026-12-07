//! The comparison with the reader's output, the lane and the seeded faults, on a small
//! fake checkout (no CamCraft files are needed).

mod common;

use std::path::PathBuf;

use nc_lint::canon;
use nc_sim::compare::{Verdict, compare};
use nc_sim::lane::{self, Fault, LaneConfig};
use nc_sim::simulate;

const CANON_OK: &str = "executing
    1 N..... SET_FEED_RATE(20.0000)
    2 N..... STRAIGHT_TRAVERSE(1.0000, 1.0000, 0.5000, 0.0000, 0.0000, 0.0000)
    3 N..... STRAIGHT_FEED(1.0000, 1.0000, -0.1000, 0.0000, 0.0000, 0.0000)
";

fn sim(body: &str) -> nc_sim::Run {
    let (rules, machine) = common::rules_and_machine();
    simulate(&format!("{}{body}\nM30\n", common::HEAD), &rules, &machine)
}

#[test]
fn same_path_agrees() {
    let r = sim("G0 X1 Y1 Z0.5\nG1 Z-0.1");
    assert_eq!(
        compare(&r, &canon::parse(CANON_OK)),
        Verdict::Agree { moves: 2 }
    );
}

#[test]
fn a_different_endpoint_is_a_path_difference_with_its_line() {
    let r = sim("G0 X1 Y1 Z0.5\nG1 Z-0.2");
    match compare(&r, &canon::parse(CANON_OK)) {
        Verdict::Path(d) => assert!(d[0].contains("Z -0.2 against -0.1"), "{d:?}"),
        v => panic!("{v:?}"),
    }
}

#[test]
fn a_different_feed_is_a_path_difference() {
    let r = sim("G0 X1 Y1 Z0.5\nG1 Z-0.1 F30");
    assert!(matches!(
        compare(&r, &canon::parse(CANON_OK)),
        Verdict::Path(_)
    ));
}

#[test]
fn a_reader_error_against_our_acceptance_is_an_outcome_difference() {
    let r = sim("G0 X1 Y1 Z0.5");
    let canon_text = "executing\nUnknown g code used\nG09\n";
    match compare(&r, &canon::parse(canon_text)) {
        Verdict::Outcome { sim, reader } => {
            assert_eq!(sim, "accepted");
            assert!(reader.contains("Unknown g code"));
        }
        v => panic!("{v:?}"),
    }
}

#[test]
fn our_refusal_against_a_reader_that_runs_is_an_outcome_difference() {
    let r = sim("G09");
    assert!(matches!(
        compare(&r, &canon::parse(CANON_OK)),
        Verdict::Outcome { sim: "refused", .. }
    ));
}

#[test]
fn not_simulated_programs_are_skipped_not_compared() {
    let r = sim("#1=2");
    assert!(matches!(
        compare(&r, &canon::parse(CANON_OK)),
        Verdict::Skipped(_)
    ));
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nc-sim-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

const PROGRAM: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nT1 M6\nG43 H1\nS3000 M3\nM8\nG0 X1 Y1 Z0.5\nG1 Z-0.1 F20\nM30\n";

#[test]
fn the_lane_selects_programs_simulates_them_and_checks_the_faults() {
    let (rules, machine) = common::rules_and_machine();
    let checkout = scratch("lane");
    let dir = checkout.join("posts/tormach");
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(dir.join("a.nc"), PROGRAM).expect("write");
    std::fs::create_dir_all(checkout.join("posts/other")).expect("dir");
    std::fs::write(checkout.join("posts/other/b.nc"), PROGRAM).expect("write");
    let cfg = LaneConfig::from_toml("roots = [\"posts\"]\ninclude = [\"posts/tormach/*.nc\"]\n")
        .expect("lane file");
    let faults = lane::faults_from_toml(
        "[[fault]]\nid = \"g09\"\nrule = \"NS-CODE-UNSUPPORTED\"\nexpect = \"refusal\"\n\
         file = \"posts/tormach/a.nc\"\nfind = \"\\nM8\\n\"\nreplace = \"\\nG09\\nM8\\n\"\nwhat = \"G09\"\n",
    )
    .expect("faults file");
    let result = lane::run(&checkout, &cfg, &rules, &machine, None, &faults, None).expect("lane");
    assert_eq!(result.programs.len(), 1, "only the selected family is read");
    assert_eq!(result.programs[0].path, "posts/tormach/a.nc");
    assert_eq!(result.refused(), 0);
    assert_eq!(result.seeds.len(), 1);
    assert!(result.seeds[0].caught);
    assert!(!result.failed());
}

fn fault(find: &str, rule: &str) -> Fault {
    Fault {
        id: "f".to_string(),
        rule: rule.to_string(),
        file: "x.nc".to_string(),
        find: find.to_string(),
        replace: "\nG09\nM8\n".to_string(),
        what: "test".to_string(),
        expect: "refusal".to_string(),
        reader: None,
        reader_note: None,
    }
}

#[test]
fn a_fault_whose_anchor_is_gone_fails_loudly() {
    let (rules, machine) = common::rules_and_machine();
    let e = lane::seed(
        &fault("\nNOT THERE\n", "NS-CODE-UNSUPPORTED"),
        PROGRAM,
        &rules,
        &machine,
    )
    .expect_err("anchor missing");
    assert!(e.contains("not found"));
}

#[test]
fn a_rule_that_already_fires_on_the_original_is_not_a_seeded_fault() {
    let (rules, machine) = common::rules_and_machine();
    let text = PROGRAM.replace("\nM8\n", "\nG09\nM8\n");
    let e = lane::seed(
        &fault("\nM8\n", "NS-CODE-UNSUPPORTED"),
        &text,
        &rules,
        &machine,
    )
    .expect_err("already fires");
    assert!(e.contains("already fires"));
}

#[test]
fn a_fault_that_the_simulator_misses_is_reported_as_missed() {
    let (rules, machine) = common::rules_and_machine();
    let mut f = fault("\nM8\n", "NS-TRAVEL");
    f.replace = "\nM9\n".to_string();
    let s = lane::seed(&f, PROGRAM, &rules, &machine).expect("seed runs");
    assert!(!s.caught);
}

#[test]
fn machine_files_are_checked() {
    let bad =
        "name = \"x\"\ncontrol = \"c\"\nkind = \"mill\"\nunits = \"furlong\"\nsource = \"s\"\n";
    assert!(nc_sim::Machine::from_toml(bad).is_err());
    let real = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../machines/tormach-770mx.toml"),
    )
    .expect("machine file");
    let m = nc_sim::Machine::from_toml(&real).expect("parses");
    assert_eq!(m.control, "tormach-pathpilot");
    assert!((m.to_program(false) - 25.4).abs() < 1e-12);
}
