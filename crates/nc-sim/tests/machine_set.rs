//! The 770MX test program set (`lane/nc-sim-machine/`, CamCraftLabs#99, #172): each
//! program gives the result in `expected.toml`, starts with a safe retract and keeps
//! to its safety rule. No Camcraft checkout is needed.

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use nc_sim::{MoveKind, Outcome, Run, simulate};

const RETRACT: &str = "G53 G0 Z0";
const SAFE_LINE: &str = "G20 G17 G90 G94 G40 G49 G80 G54";

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lane/nc-sim-machine")
}

struct Case {
    file: String,
    text: String,
    refused: Option<String>,
    air: bool,
    notes: BTreeSet<String>,
}

fn cases() -> Vec<Case> {
    let t = std::fs::read_to_string(dir().join("expected.toml")).expect("expected.toml");
    let v: toml::Value = toml::from_str(&t).expect("expected.toml parses");
    let list = v["program"].as_array().expect("[[program]] tables");
    list.iter()
        .map(|p| {
            let file = p["file"].as_str().expect("file").to_string();
            let result = p["result"].as_str().expect("result");
            assert!(matches!(result, "accepted" | "refused"), "{file}: {result}");
            let rule = p.get("rule").and_then(|r| r.as_str()).map(str::to_string);
            assert_eq!(
                rule.is_some(),
                result == "refused",
                "{file}: a refusal names its rule"
            );
            Case {
                text: std::fs::read_to_string(dir().join(&file)).expect("program file"),
                file,
                refused: rule,
                air: p["air"].as_bool().expect("air"),
                notes: p["notes"]
                    .as_array()
                    .expect("notes")
                    .iter()
                    .map(|n| n.as_str().expect("note").to_string())
                    .collect(),
            }
        })
        .collect()
}

fn run_of(c: &Case) -> Run {
    let (rules, machine) = common::rules_and_machine();
    simulate(&c.text, &rules, &machine)
}

fn code_lines(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('('))
        .collect()
}

#[test]
fn the_folder_and_expected_toml_list_the_same_programs() {
    let mut on_disk: Vec<String> = std::fs::read_dir(dir())
        .expect("folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".nc"))
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = cases().into_iter().map(|c| c.file).collect();
    listed.sort();
    assert_eq!(on_disk, listed);
}

#[test]
fn each_program_has_its_expected_result() {
    for c in cases() {
        let r = run_of(&c);
        match &c.refused {
            None => assert_eq!(r.outcome, Outcome::Accepted, "{}: {:?}", c.file, r.issues),
            Some(rule) => {
                assert_eq!(r.outcome, Outcome::Refused, "{}", c.file);
                let first = r.issues.iter().find(|i| i.refusal).expect("a refusal");
                assert_eq!(&first.rule_id, rule, "{}", c.file);
            }
        }
        let notes: BTreeSet<String> = r
            .issues
            .iter()
            .filter(|i| !i.refusal)
            .map(|i| i.rule_id.clone())
            .collect();
        assert_eq!(notes, c.notes, "{}: findings that are not refusals", c.file);
    }
}

#[test]
fn the_expect_line_in_each_program_says_the_same_as_expected_toml() {
    for c in cases() {
        let want = match &c.refused {
            None => "(EXPECT accepted)".to_string(),
            Some(rule) => format!("(EXPECT refused {rule})"),
        };
        assert_eq!(c.text.lines().nth(1), Some(want.as_str()), "{}", c.file);
        assert!(
            c.text.contains("\n(RECORD - "),
            "{}: says what to record",
            c.file
        );
        assert!(c.text.is_ascii(), "{}: ASCII only", c.file);
        assert!(
            c.text.lines().all(|l| l.len() <= 110),
            "{}: short lines",
            c.file
        );
    }
}

#[test]
fn every_program_starts_with_the_safe_state_and_a_safe_z_retract() {
    for c in cases() {
        let code = code_lines(&c.text);
        assert_eq!(code[0].1, SAFE_LINE, "{}", c.file);
        assert_eq!(code[1].1, RETRACT, "{}", c.file);
        assert_eq!(code.last().map(|l| l.1), Some("M30"), "{}", c.file);
        let r = run_of(&c);
        assert_eq!(
            r.moves[0].line, code[1].0,
            "{}: the retract is the first move",
            c.file
        );
        assert_eq!(r.moves[0].kind, MoveKind::Traverse, "{}", c.file);
        let before_motion = code
            .iter()
            .take_while(|(_, l)| *l != RETRACT)
            .all(|(_, l)| !l.contains(['X', 'Y', 'Z']));
        assert!(before_motion, "{}: no axis word before the retract", c.file);
    }
}

#[test]
fn air_cuts_stay_at_least_one_inch_above_the_stock_top_and_parts_stay_in_their_pocket() {
    for c in cases() {
        let lines: Vec<&str> = c.text.lines().collect();
        let r = run_of(&c);
        for m in &r.moves {
            if lines[m.line - 1].trim() == RETRACT {
                continue; // machine coordinates, checked by the retract test
            }
            let z = m.end[2];
            if c.air {
                assert!(
                    z >= 1.0,
                    "{} line {}: Z{z} is not well above the stock",
                    c.file,
                    m.line
                );
            } else {
                assert!(
                    z >= -0.1 - 1e-9,
                    "{} line {}: Z{z} is deeper than the pocket",
                    c.file,
                    m.line
                );
            }
        }
        assert_eq!(c.air, !c.file.contains("-part-"), "{}: air flag", c.file);
    }
}

#[test]
fn the_disputed_cases_and_the_peck_programs_are_covered() {
    let all = cases();
    let refused: BTreeSet<&str> = all.iter().filter_map(|c| c.refused.as_deref()).collect();
    for rule in ["NS-AXIS-MISSING", "NS-COMP-D", "NS-G541-P"] {
        assert!(refused.contains(rule), "{rule} has a program");
    }
    let has = |word: &str| {
        all.iter()
            .any(|c| code_lines(&c.text).iter().any(|(_, l)| l.starts_with(word)))
    };
    assert!(has("G73 ") && has("G83 ") && has("G0") && has("G41 D0") && has("G54.1 P501"));
    // One bare `G0` line, nothing else on it.
    let g0 = all.iter().find(|c| c.file == "05-g0-no-axis.nc");
    let bare = code_lines(&g0.expect("program").text)
        .iter()
        .filter(|(_, l)| *l == "G0")
        .count();
    assert_eq!(bare, 1);
}

fn traverse_zs(file: &str) -> Vec<f64> {
    let c = cases()
        .into_iter()
        .find(|c| c.file == file)
        .expect("program");
    run_of(&c)
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Traverse)
        .map(|m| m.end[2])
        .collect()
}

#[test]
fn the_peck_gap_is_the_machine_file_value_and_differs_between_the_cycles() {
    let (_, machine) = common::rules_and_machine();
    let gap = machine.cycles.peck_clearance;
    let near = |zs: &[f64], want: f64| zs.iter().any(|z| (z - want).abs() < 1e-9);
    // G73: rise by the gap after a peck, no return to R in between.
    let g73 = traverse_zs("08-g73-peck-gap.nc");
    assert!(near(&g73, 1.4 + gap) && near(&g73, 1.3 + gap), "{g73:?}");
    assert_eq!(
        g73.iter().filter(|z| (**z - 1.5).abs() < 1e-9).count(),
        2, // the approach and the final retract, none between the pecks
        "{g73:?}"
    );
    // G83: back to R after each peck, then down to the gap above the last depth.
    let g83 = traverse_zs("09-g83-peck-gap.nc");
    assert!(near(&g83, 1.4 + gap) && near(&g83, 1.3 + gap), "{g83:?}");
    assert!(
        g83.iter().filter(|z| (**z - 1.5).abs() < 1e-9).count() >= 3,
        "{g83:?}"
    );
}

#[test]
fn each_travel_program_moves_one_axis_well_inside_half_the_machine_file_travel() {
    let (_, machine) = common::rules_and_machine();
    let t = [machine.travel.x, machine.travel.y, machine.travel.z];
    for (file, axis) in [
        ("02-x-travel.nc", 0),
        ("03-y-travel.nc", 1),
        ("04-z-travel.nc", 2),
    ] {
        let c = cases()
            .into_iter()
            .find(|c| c.file == file)
            .expect("program");
        let r = run_of(&c);
        let reach = |i: usize| {
            r.moves
                .iter()
                .filter(|m| c.text.lines().nth(m.line - 1).map(str::trim) != Some(RETRACT))
                .map(|m| m.end[i].abs())
                .fold(0.0, f64::max)
        };
        assert!(reach(axis) > 2.0, "{file}: the move is long enough to see");
        // The machine file has the manual travel (CamCraftLabs#99 item 4).
        assert!(
            reach(axis) < t[axis] / 2.0,
            "{file}: well inside half of the travel"
        );
        for other in (0..2).filter(|i| *i != axis) {
            assert!(
                reach(other) < 1e-9,
                "{file}: only one axis moves away from X0 Y0"
            );
        }
    }
}
