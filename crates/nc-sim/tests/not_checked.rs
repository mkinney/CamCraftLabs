//! What the simulator could not compare with the machine is a result of its own, with an exit
//! status of its own; and the travel of an arc counts where it bulges. Our own programs.

use std::path::Path;
use std::process::Command;

use nc_sim::{Outcome, Run, load, simulate};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sim(text: &str) -> Run {
    let machine = root().join("machines/tormach-770mx.toml");
    let (rules, machine) = load(&machine, &root().join("data/ncfacts")).expect("machine");
    simulate(text, &rules, &machine)
}

fn has(r: &Run, rule: &str) -> bool {
    r.issues.iter().any(|i| i.rule_id == rule)
}

const BODY: &str = "G90 G54 G17\nT1 M6\nM3 S1000\nG0 X0. Y0.\nG1 X20. F10.\nM30\n";

#[test]
fn a_program_with_no_units_is_not_compared_with_the_machine() {
    let r = sim(BODY);
    assert_eq!(r.outcome, Outcome::Accepted, "{:?}", r.not_simulated);
    assert_eq!(r.not_checked.len(), 1, "{:?}", r.not_checked);
    assert_eq!(r.not_checked[0].0, 4);
    assert!(r.not_checked[0].1.contains("G20 or G21"));
    assert!(r.incomplete() && !r.fails());
    assert!(r.final_modal.contains(&"units=not set".to_string()));
    let r = sim(&format!("G20 {BODY}"));
    assert!(has(&r, "NS-TRAVEL") && r.fails() && !r.incomplete());
    let r = sim(&format!("G21 {BODY}"));
    assert!(!r.fails() && !r.incomplete(), "{:?}", r.issues);
}

#[test]
fn a_number_over_the_limit_in_both_units_is_a_finding_with_no_units() {
    let start = "G90 G54 G17\nT1 M6\nM3 S1000\nG0 X0. Y0.\n";
    let run = |text: &str| sim(&format!("{start}{text}\nM30\n"));
    // X travels 14 inch (355.6 mm); the highest feed is 300 inch (7620 mm) per minute.
    let r = run("G1 X1000. F10.");
    assert!(has(&r, "NS-TRAVEL") && r.fails(), "{:?}", r.issues);
    assert_eq!(r.not_checked.len(), 1);
    let limit = r.issues.iter().find(|i| i.rule_id == "NS-TRAVEL");
    let limit = limit.and_then(|i| i.measured.clone()).expect("measured").1;
    assert!(limit.starts_with("355.600"), "{limit}");
    assert!(has(&run("G1 X1. F9999."), "NS-FEED-MAX"));
    assert!(has(&run("G2 X0. Y0. I500. J0. F10."), "NS-TRAVEL"));
    // Over the limit in inch only: listed, and no finding.
    for text in ["G1 X300. F10.", "G1 X1. F1000."] {
        let r = run(text);
        assert!(r.issues.is_empty() && r.incomplete(), "{:?}", r.issues);
    }
    // The travel before the units says nothing about the numbers after them.
    let r = run("G0 X300.\nG20\nG0 X0. Y0.\nG0 X10.");
    assert!(!has(&r, "NS-TRAVEL") && r.incomplete(), "{:?}", r.issues);
}

#[test]
fn units_that_come_later_are_used_from_there() {
    let r = sim("G0 X0. Y0.\nG20\nG0 X0. Y0.\nG0 X20.\nM30\n");
    assert!(has(&r, "NS-TRAVEL") && r.incomplete());
    assert_eq!(r.moves_without_units, 1);
    // The way to the machine zero is the same in both units.
    let r = sim("G91 G28 Z0.\nG90 G21\nG0 X0. Y0.\nM30\n");
    assert!(!r.incomplete(), "{:?}", r.not_checked);
}

#[test]
fn the_bulge_of_an_arc_counts_for_the_travel() {
    let start = "G20 G17 G90\nT1 M6\nM3 S1000\nG0 X0. Y0.\n";
    let r = sim(&format!("{start}G2 X0. Y0. I50. J0. F10.\nM30\n"));
    assert!(has(&r, "NS-TRAVEL"), "{:?}", r.issues);
    let r = sim(&format!("{start}G2 X0. Y0. I2. J0. F10.\nM30\n"));
    assert!(!has(&r, "NS-TRAVEL"), "{:?}", r.issues);
}

#[test]
fn a_program_with_no_move_or_with_lone_carriage_returns_is_incomplete() {
    for t in ["", "%\n(empty)\n%\n", "G21\nM30\n"] {
        assert!(sim(t).incomplete(), "{t:?}");
    }
    let r = sim(&format!("G21 {BODY}").replace('\n', "\r"));
    assert!(r.incomplete() && r.moves.len() == 2, "{:?}", r.not_checked);
}

#[test]
fn the_exit_status_tells_a_failure_from_a_part_not_checked() {
    let run = |name: &str, text: &str, json: bool| {
        let file = std::env::temp_dir().join(format!("nc-sim-{}-{name}.nc", std::process::id()));
        std::fs::write(&file, text).expect("write");
        let mut c = Command::new(env!("CARGO_BIN_EXE_nc-sim"));
        c.current_dir(root()).arg(&file);
        c.args(["--machine", "tormach-770mx"]);
        if json {
            c.args(["--format", "json"]);
        }
        let out = c.output().expect("run");
        std::fs::remove_file(&file).expect("clean up");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        (out.status.code(), text)
    };
    for (name, text, want) in [
        ("clean", format!("G21 {BODY}"), 0),
        ("travel", format!("G20 {BODY}"), 1),
        ("refused", "G21\nG1 X1.\nM30\n".to_string(), 1),
        ("units", BODY.to_string(), 3),
        ("macro", "G21\nG0 X#1\nM30\n".to_string(), 3),
        ("empty", String::new(), 3),
    ] {
        for json in [false, true] {
            let (code, said) = run(name, &text, json);
            assert_eq!(code, Some(want), "{name} json {json}: {said}");
        }
    }
    let (_, said) = run("said", BODY, false);
    assert!(said.contains("NOT CHECKED"), "{said}");
}
