//! The lane reports the cycle time and the collision check of each program it reads
//! (CamCraftLabs#121): a posted program that meets the machine fails the lane, a seeded
//! collision is caught, and a missing value is "not simulated" in the report.

mod common;

use std::path::PathBuf;

use nc_sim::lane::{self, LaneConfig};
use nc_sim::{Machine, Rules, lane_report, load};

fn collision_machine() -> (Rules, Machine) {
    load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/collision-test-mill.toml"),
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts"),
    )
    .expect("the collision test machine loads")
}

const HEAD: &str = "G20 G17 G90 G94 G40 G49 G80 G54\nT1 M6\nG43 H1\nS3000 M3\n";
const CLEAR: &str = "G0 Z2\nG1 X5 Y5 F30\n";
const INTO_TABLE: &str = "G0 Z2\nG1 Z-0.5 F30\n";

/// A fake checkout with the given programs under `posts/tormach/`.
fn checkout(name: &str, programs: &[(&str, &str)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nc-sim-lane-motion-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let dir = d.join("posts/tormach");
    std::fs::create_dir_all(&dir).expect("dir");
    for (file, body) in programs {
        std::fs::write(dir.join(file), format!("{HEAD}{body}M30\n")).expect("write");
    }
    d
}

fn config() -> LaneConfig {
    LaneConfig::from_toml("roots = [\"posts\"]\ninclude = [\"posts/tormach/*.nc\"]\n")
        .expect("lane file")
}

#[test]
fn a_posted_program_that_meets_the_table_fails_the_lane_and_is_named_in_the_report() {
    let (rules, machine) = collision_machine();
    let co = checkout("hit", &[("a-clear.nc", CLEAR), ("b-hit.nc", INTO_TABLE)]);
    let result = lane::run(&co, &config(), &rules, &machine, None, &[], None).expect("lane");
    assert_eq!(result.programs.len(), 2);
    assert_eq!(result.refused(), 0, "both programs are accepted");
    assert_eq!(result.collided(), 1);
    assert!(result.failed(), "a collision fails the lane");

    let clear = &result.programs[0];
    assert!(clear.collision.checked() && clear.collision.issues.is_empty());
    let hit = &result.programs[1];
    assert_eq!(hit.collision.issues.len(), 1);
    assert_eq!(hit.collision.issues[0].rule_id, "NS-COLLISION");

    let md = lane_report::markdown(&result, "test checkout", &machine.name);
    assert!(
        md.contains("- collision checked: 2 of 2; programs with a collision: 1"),
        "{md}"
    );
    assert!(md.contains("| cycle time | collision |"), "{md}");
    let row = md
        .lines()
        .find(|l| l.contains("b-hit.nc"))
        .expect("hit row");
    assert!(row.contains("the tool meets the table"), "{row}");
    assert!(row.contains("NS-COLLISION line"), "{row}");
    let row = md
        .lines()
        .find(|l| l.contains("a-clear.nc"))
        .expect("clear row");
    assert!(row.contains("| clear |"), "{row}");
}

#[test]
fn each_accepted_program_has_its_cycle_time_in_the_lane_report() {
    let (rules, machine) = collision_machine();
    // G61: the estimate needs a path mode, which the facts do not give at program start.
    let co = checkout(
        "timed",
        &[
            ("a.nc", "G61\nG0 Z2\nG1 X5 Y5 F30\n"),
            ("b.nc", "G61\nG0 Z2\nG1 X2 F30\n"),
        ],
    );
    let result = lane::run(&co, &config(), &rules, &machine, None, &[], None).expect("lane");
    assert!(!result.failed(), "two clear programs pass");
    for p in &result.programs {
        let ct = p
            .cycle
            .as_ref()
            .expect("an accepted program has a cycle time");
        let single = nc_sim::cycle_time(&p.run, &machine);
        assert_eq!(
            ct.seconds, single.seconds,
            "the lane gives the CLI's estimate"
        );
        assert!(ct.seconds.is_some_and(|s| s > 0.0), "{ct:?}");
    }
    let md = lane_report::markdown(&result, "test checkout", &machine.name);
    assert!(
        md.contains("- cycle time estimated: 2 of 2 accepted"),
        "{md}"
    );
    let secs = result.programs[0].cycle.as_ref().and_then(|c| c.seconds);
    let shown = nc_sim::report::show_seconds(secs.expect("estimate"));
    let row = md.lines().find(|l| l.contains("a.nc")).expect("row");
    assert!(row.contains(&format!("| {shown} |")), "{row}");
}

#[test]
fn a_refused_program_has_no_cycle_time_and_no_collision_check() {
    let (rules, machine) = collision_machine();
    let co = checkout("refused", &[("a.nc", "G09\n")]);
    let result = lane::run(&co, &config(), &rules, &machine, None, &[], None).expect("lane");
    assert_eq!(result.refused(), 1);
    let p = &result.programs[0];
    assert!(p.cycle.is_none());
    assert!(!p.collision.checked());
    let md = lane_report::markdown(&result, "test checkout", &machine.name);
    assert!(
        md.contains("- cycle time estimated: 0 of 0 accepted"),
        "{md}"
    );
    let row = md.lines().find(|l| l.contains("a.nc")).expect("row");
    assert!(row.contains("| - | not simulated |"), "{row}");
}

#[test]
fn on_the_770mx_the_lane_says_not_simulated_with_each_reason_once_and_does_not_fail() {
    let (rules, machine) = common::rules_and_machine();
    let co = checkout("770mx", &[("a.nc", CLEAR), ("b.nc", "G0 Z2\nG1 X2 F30\n")]);
    let result = lane::run(&co, &config(), &rules, &machine, None, &[], None).expect("lane");
    assert!(!result.failed(), "missing values are not a failure");
    assert_eq!(result.collided(), 0);
    let md = lane_report::markdown(&result, "test checkout", &machine.name);
    assert!(
        md.contains("- cycle time estimated: 0 of 2 accepted"),
        "{md}"
    );
    assert!(
        md.contains("- collision checked: 0 of 2; programs with a collision: 0"),
        "{md}"
    );
    let reasons: Vec<&str> = md
        .lines()
        .filter(|l| l.contains("not simulated: "))
        .collect();
    assert!(reasons.iter().any(|l| l.contains("cycle time")), "{md}");
    assert!(
        reasons.iter().any(|l| l.contains("no geometry.column")),
        "{md}"
    );
    let unique: std::collections::BTreeSet<&&str> = reasons.iter().collect();
    assert_eq!(unique.len(), reasons.len(), "each reason once: {md}");
    let row = md.lines().find(|l| l.contains("a.nc")).expect("row");
    assert!(row.contains("not simulated (at least "), "{row}");
}

#[test]
fn a_seeded_collision_is_caught_by_the_lane() {
    let (rules, machine) = collision_machine();
    let text = format!("{HEAD}{CLEAR}M30\n");
    let faults = lane::faults_from_toml(
        "[[fault]]\nid = \"into-table\"\nrule = \"NS-COLLISION\"\nexpect = \"finding\"\n\
         file = \"posts/tormach/a.nc\"\nfind = \"G1 X5 Y5 F30\"\nreplace = \"G1 Z-0.5 F30\"\n\
         what = \"feed into the table\"\n",
    )
    .expect("faults file");
    let s = lane::seed(&faults[0], &text, &rules, &machine).expect("seed runs");
    assert!(s.caught, "{}", s.detail);
    assert!(s.detail.contains("NS-COLLISION"), "{}", s.detail);

    let hit = format!("{HEAD}{INTO_TABLE}M30\n");
    let mut f = faults[0].clone();
    f.find = "G0 Z2".to_string();
    f.replace = "G0 Z3".to_string();
    let e = lane::seed(&f, &hit, &rules, &machine).expect_err("already collides");
    assert!(e.contains("already fires"), "{e}");
}
