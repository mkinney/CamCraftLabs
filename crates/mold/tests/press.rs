//! `mold check --machine` (CamCraftLabs#972): the part alone on a chosen injection press, with
//! the shipped machine rows. The clean sample part (data/mold/parts/clean.brep.json) holds
//! 7.17 cm3; the Buster Beagle MK1 shoots 1.3 in3 (21.30 cm3), the MK2 2 in3 (32.77 cm3), and
//! the Morgan-Press G-100T 6 in3 (98.32 cm3); the injection shot range is 20-80 %.
//! Provenance: our own tests.

use findings::Severity;
use mold::Settings;
use mold::press::{check_file, machine_ids};
use mold::score::Verdict;
use std::path::Path;

fn part(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/parts")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn rule(c: &mold::check::Check, id: &str) -> Vec<Severity> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == id)
        .map(|f| f.severity)
        .collect()
}

#[test]
fn the_new_small_presses_can_be_picked() {
    let ids = machine_ids().expect("machines");
    for id in [
        "buster-beagle-mk1",
        "buster-beagle-mk2",
        "buster-beagle-mk3",
        "emco-999",
    ] {
        assert!(ids.iter().any(|x| x == id), "{id} in {ids:?}");
    }
}

#[test]
fn a_part_that_fits_the_shot_keeps_its_score() {
    let s = Settings::default();
    let plain = mold::check_file(&part("clean.brep.json"), &s).expect("check");
    let (c, p) = check_file(&part("clean.brep.json"), &s, "buster-beagle-mk2").expect("press");
    assert_eq!(p.machine, "buster-beagle-mk2");
    let share = p.shot_fraction.expect("a volume capacity") * 100.0;
    assert!((share - 21.9).abs() < 0.1, "share {share}");
    assert!(rule(&c, "MOLD-SHOT").is_empty());
    // The MK2 has no sourced clamp or mold size: each is a note that says so, not a guess.
    assert_eq!(rule(&c, "MOLD-CLAMP"), [Severity::Note]);
    assert_eq!(rule(&c, "MOLD-SIZE"), [Severity::Note]);
    assert_eq!(c.rating.score, plain.rating.score);
    assert_eq!(c.report.findings.len(), c.marks.len());
    assert!(p.line().contains("21.9 %"), "{}", p.line());
    assert!(p.notes.iter().any(|n| n.contains("sprue")));
}

#[test]
fn a_shot_below_the_range_is_a_note_until_the_feed_is_known() {
    let s = Settings::default();
    let (c, p) = check_file(&part("clean.brep.json"), &s, "morgan-g100t").expect("press");
    assert_eq!(rule(&c, "MOLD-SHOT"), [Severity::Note]);
    assert_ne!(c.rating.verdict, Verdict::CannotBeMade);
    assert!(p.notes.iter().any(|n| n.starts_with("MOLD-SHOT")));
}

#[test]
fn a_shot_above_the_range_cannot_be_made() {
    // Under the 2x scale every length doubles, so the clean part holds 8 x 7.17 = 57.4 cm3:
    // 269 % of the MK1's 21.30 cm3.
    let big = scaled(&part("clean.brep.json"), 2.0);
    let s = Settings::default();
    let (c, p) = mold::press::check(&big.0, &big.1, &s, "buster-beagle-mk1").expect("press");
    assert_eq!(rule(&c, "MOLD-SHOT"), [Severity::WillFail]);
    assert_eq!(c.rating.verdict, Verdict::CannotBeMade);
    assert_eq!(c.rating.score, None);
    assert!(p.shot_fraction.expect("share") > 2.6);
    // The findings stay sorted by severity, the press finding first.
    assert_eq!(c.report.findings[0].rule_id, "MOLD-SHOT");
    assert_eq!(c.marks[0].rule_id, "MOLD-SHOT");
}

#[test]
fn a_press_without_a_volume_shot_says_so() {
    let s = Settings::default();
    let (c, p) = check_file(&part("clean.brep.json"), &s, "emco-999").expect("press");
    assert!(p.shot_fraction.is_none());
    assert!(rule(&c, "MOLD-SHOT").iter().all(|s| *s == Severity::Note));
    assert!(!p.line().contains('%'), "{}", p.line());
}

#[test]
fn an_unknown_machine_lists_the_machines() {
    let s = Settings::default();
    let e = check_file(&part("clean.brep.json"), &s, "no-such-press").expect_err("refused");
    assert!(e.contains("buster-beagle-mk2"), "{e}");
}

#[test]
fn a_process_without_presses_is_refused() {
    let s = Settings {
        process: "rotational".into(),
        material: "hdpe".into(),
        ..Settings::default()
    };
    let e = check_file(&part("clean.brep.json"), &s, "buster-beagle-mk1").expect_err("refused");
    assert!(e.contains("--machine"), "{e}");
}

/// The part of `path` with every vertex scaled by `k`, as (file name, solid).
fn scaled(path: &str, k: f64) -> (String, machinability::brep::Brep) {
    let mut b = machinability::reader::load(path).expect("part");
    for f in &mut b.faces {
        for v in &mut f.vertices {
            *v = v.map(|x| x * k);
        }
    }
    (format!("{path} x{k}"), b)
}
