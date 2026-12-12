//! Cycle time (CamCraftLabs#175): hand-computed times on a test machine with every
//! motion value set, and "not simulated" with the reason when a value or a fact is missing.

mod common;

use std::path::PathBuf;

use nc_sim::{CycleTime, Machine, Outcome, cycle_time, load, simulate};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn test_machine() -> (nc_sim::Rules, Machine) {
    load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/motion-test-mill.toml"),
        &root().join("data/ncfacts"),
    )
    .expect("the test machine loads")
}

/// Runs `body` after a preamble with no moves, on the test machine.
fn time(body: &str) -> CycleTime {
    let (rules, machine) = test_machine();
    let run = simulate(
        &format!("G20 G17 G90 G94 G40 G80\n{body}\nM30\n"),
        &rules,
        &machine,
    );
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.not_simulated);
    cycle_time(&run, &machine)
}

fn seconds(ct: &CycleTime) -> f64 {
    ct.seconds
        .unwrap_or_else(|| panic!("not simulated: {:?}", ct.not_simulated))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn straight_feed_move_by_hand() {
    // F300 in/min = 5 in/s, 10 in/s²: 0.5 s up (1.25 in), 7.5 in at 5 in/s (1.5 s), 0.5 s down.
    let ct = time("G61\nG1 X10 F300");
    assert!(close(seconds(&ct), 2.5), "{ct:?}");
    assert_eq!(
        ct.assumed_position_s,
        Some(2.5),
        "the first move starts at work zero"
    );
}

#[test]
fn tool_change_and_spindle_start_use_the_machine_values() {
    let ct = time("T1 M6\nS3000 M3\nG61\nG1 X10 F300");
    assert_eq!((ct.tool_changes, ct.spindle_starts), (1, 1));
    assert!(close(seconds(&ct), 2.5 + 5.0 + 2.0), "{ct:?}");
}

#[test]
fn exact_stop_stops_at_a_corner_but_not_on_a_straight_line() {
    let straight = time("G61\nG1 X5 F300\nG1 X10");
    assert!(close(seconds(&straight), 2.5), "{straight:?}");
    // Two 5 in moves with a stop: each 0.5 + 0.5 + 2.5/5 = 1.5 s.
    let corner = time("G61\nG1 X5 F300\nG1 Y5");
    assert!(close(seconds(&corner), 3.0), "{corner:?}");
    assert!(
        corner
            .params
            .iter()
            .any(|p| p.ncfact.as_deref() == Some("tormach-pathpilot/G61/is_a")),
        "the exact stop cites its fact: {:?}",
        corner.params
    );
}

#[test]
fn exact_stop_runs_collinear_moves_off_an_axis_as_one_line() {
    // CamCraftLabs#213 review: these took 1.897 s and 0.836 s against 1.202 s and 0.600 s.
    for (split, whole) in [
        ("G1 X1 Y1 F300\nG1 X2 Y2\nG1 X3 Y3", "G1 X3 Y3 F300"),
        (
            "G1 X0.1 Y0.3 F300\nG1 X0.2 Y0.6\nG1 X0.3 Y0.9",
            "G1 X0.3 Y0.9 F300",
        ),
    ] {
        let a = seconds(&time(&format!("G61\n{split}")));
        let b = seconds(&time(&format!("G61\n{whole}")));
        assert!(close(a, b), "{split:?}: {a} s against {b} s as one move");
    }
}

#[test]
fn collinear_moves_off_an_axis_need_no_path_mode() {
    let ct = time("G1 X0.1 Y0.3 F300\nG1 X0.2 Y0.6\nG1 X0.3 Y0.9");
    let whole = seconds(&time("G61\nG1 X0.3 Y0.9 F300"));
    assert!(close(seconds(&ct), whole), "{ct:?}");
}

#[test]
fn g64_blends_a_corner_within_its_tolerance() {
    let ct = time("G64 P0.001\nG1 X5 F300\nG1 Y5");
    // 90° corner, 0.001 in: r = 0.001·sin45°/(1 − sin45°), v = √(10·r).
    let s45 = std::f64::consts::FRAC_PI_4.sin();
    let vc = (10.0 * 0.001 * s45 / (1.0 - s45)).sqrt();
    let leg = 0.5 + (5.0 - vc) / 10.0 + (5.0 - 1.25 - (25.0 - vc * vc) / 20.0) / 5.0;
    assert!(
        close(seconds(&ct), 2.0 * leg),
        "{ct:?} against {}",
        2.0 * leg
    );
    assert!(seconds(&ct) < 3.0, "blending is faster than exact stop");
}

#[test]
fn bare_g64_takes_the_default_tolerance_from_the_facts() {
    let ct = time("G64\nG1 X5 F300\nG1 Y5");
    assert!(ct.seconds.is_some(), "{ct:?}");
    assert!(
        ct.params
            .iter()
            .any(|p| p.ncfact.as_deref() == Some("tormach-pathpilot/G64/note")),
        "{:?}",
        ct.params
    );
}

#[test]
fn dwell_adds_its_seconds_and_cites_the_unit() {
    let ct = time("G61\nG1 X10 F300\nG4 P2");
    assert!(close(seconds(&ct), 4.5), "{ct:?}");
    assert!(ct.params.iter().any(|p| p.name == "dwell P in seconds"));
}

#[test]
fn a_canned_cycle_with_a_negative_dwell_is_not_simulated_and_never_negative() {
    // CamCraftLabs#213 review: G82 P-5 was accepted and timed at -2.33 s.
    let ct = time("G61\nG1 X1 F60\nG82 X2 Z-0.1 R0.1 P-5 F30");
    assert!(ct.seconds.is_none(), "{ct:?}");
    assert!(
        ct.not_simulated
            .iter()
            .any(|r| r.contains("G82") && r.contains("negative")),
        "{:?}",
        ct.not_simulated
    );
    assert!(ct.dwell_s >= 0.0, "{ct:?}");
    // G1 X1 at F60 alone takes at least 1 s.
    let lower = ct.lower_bound_s.unwrap_or(0.0);
    assert!(lower >= 1.0, "{lower} s, {ct:?}");
}

#[test]
fn a_canned_cycle_bottom_dwell_adds_its_seconds() {
    let without = seconds(&time("G61\nG1 X1 F60\nG82 X2 Z-0.1 R0.1 P0 F30"));
    let with = seconds(&time("G61\nG1 X1 F60\nG82 X2 Z-0.1 R0.1 P2 F30"));
    assert!(close(with - without, 2.0), "{with} against {without}");
}

#[test]
fn inverse_time_runs_the_move_in_its_given_time() {
    // G93 F6: the move takes 1/6 min = 10 s at 1 in/s; ramps of 0.1 s over 0.05 in each.
    let ct = time("G61\nG93 G1 X10 F6");
    assert!(close(seconds(&ct), 0.2 + 9.9 / 1.0), "{ct:?}");
}

#[test]
fn full_circle_is_limited_by_the_acceleration_towards_the_centre() {
    // R1 in, F600 (10 in/s): v ≤ √(10·1); L = 2π.
    let ct = time("G61\nG1 X1 F600\nG2 X1 Y0 I-1 J0");
    let v = 10f64.sqrt();
    let arc = 2.0 * v / 10.0 + (2.0 * std::f64::consts::PI - v * v / 10.0) / v;
    let line = 2.0 * v / 10.0; // 1 in: peak √10 never reaches 10
    let got = seconds(&ct);
    assert!(close(got, arc + line), "{got} against {}", arc + line);
}

#[test]
fn metric_program_on_an_inch_machine() {
    // X254 mm = 10 in, F7620 mm/min = 300 in/min: the same 2.5 s.
    let ct = time("G21\nG61\nG1 X254 F7620");
    assert!(close(seconds(&ct), 2.5), "{ct:?}");
}

#[test]
fn rapid_uses_the_slowest_axis() {
    // G0 Z-3: Z rapid 300 in/min = 5 in/s; 3 in: 0.5 + 0.5 s ramps, 0.5 in at 5 in/s.
    let ct = time("G61\nG0 Z-3");
    assert!(close(seconds(&ct), 1.1), "{ct:?}");
    assert!(close(ct.lower_bound_s.unwrap_or(0.0), 0.6));
}

/// The test machine with a Z feed limit of 120 in/min (2 in/s).
fn time_slow_z(body: &str) -> CycleTime {
    let (rules, mut machine) = test_machine();
    machine.feed.z = Some(120.0);
    let text = format!("G20 G17 G90 G94 G40 G80\nG61\n{body}\nM30\n");
    let run = simulate(&text, &rules, &machine);
    assert_eq!(run.outcome, Outcome::Accepted, "{:?}", run.not_simulated);
    cycle_time(&run, &machine)
}

fn uses_z_limit(ct: &CycleTime) -> bool {
    ct.params.iter().any(|p| p.name == "feed.z")
}

#[test]
fn a_feed_move_is_held_by_the_feed_limit_of_its_axis() {
    // 10 in at 2 in/s: ramps 0.2 s each over 0.2 in, 9.6 in at 2 in/s.
    let plunge = time_slow_z("G1 Z-10 F300");
    assert!(close(seconds(&plunge), 0.4 + 4.8), "{plunge:?}");
    assert!(close(plunge.lower_bound_s.unwrap_or(0.0), 5.0));
    assert!(uses_z_limit(&plunge), "{:?}", plunge.params);
    // 3-4-5 ramp: Z has 4/5 of the speed, so the path runs at 2.5 in/s.
    let ramp = time_slow_z("G1 X3 Z-4 F300");
    assert!(close(ramp.lower_bound_s.unwrap_or(0.0), 2.0), "{ramp:?}");
    // Inverse time asks for 10 in/s; the axis still gives 2.
    let g93 = time_slow_z("G93 G1 Z-10 F60");
    assert!(close(g93.lower_bound_s.unwrap_or(0.0), 5.0), "{g93:?}");
    // Below the limit, and on other axes, nothing changes.
    let level = time_slow_z("G1 X10 F300");
    assert!(close(seconds(&level), 2.5) && !uses_z_limit(&level));
    let slow = time_slow_z("G1 Z-10 F60");
    assert!(close(slow.lower_bound_s.unwrap_or(0.0), 10.0) && !uses_z_limit(&slow));
}

#[test]
fn an_arc_with_z_in_its_plane_is_held_in_the_estimate_but_not_in_the_bound() {
    // G18 half circle of radius 4 in at F180 (3 in/s): Z is at full speed only for a
    // moment, so "at least" keeps 3 in/s; the estimate runs at 2 in/s.
    let ct = time_slow_z("G18\nG2 X8 Z0 I4 K0 F180");
    let len = 4.0 * std::f64::consts::PI;
    assert!(close(ct.lower_bound_s.unwrap_or(0.0), len / 3.0), "{ct:?}");
    assert!(close(seconds(&ct), 0.4 + (len - 0.4) / 2.0), "{ct:?}");
    assert!(uses_z_limit(&ct));
}

#[test]
fn a_770mx_plunge_runs_at_its_z_feed_limit_and_names_the_source() {
    let r = common::run("G61\nG1 Z-1 F300");
    let (_, machine) = common::rules_and_machine();
    let ct = cycle_time(&r, &machine);
    assert!(close(ct.lower_bound_s.unwrap_or(0.0), 0.24), "{ct:?}");
    // Both limits are printed in the manual, so the report says so and gives the page.
    for (name, value) in [("feed.z", 250.0), ("feed.max_per_min", 300.0)] {
        let p = ct.params.iter().find(|p| p.name == name).expect(name);
        assert_eq!(p.value, Some(value));
        assert_eq!((p.basis, p.page), ("manual", Some(33)), "{name}");
        assert!(p.source.contains("UM10587"), "{}", p.source);
    }
    // A limit with no entry in `[sources]` is not a manual fact.
    let bare = time_slow_z("G1 Z-10 F300");
    let p = bare.params.iter().find(|p| p.name == "feed.z");
    let p = p.expect("feed.z");
    assert_eq!((p.basis, p.page), ("calibration", None));
}

#[test]
fn a_corner_before_any_path_mode_is_not_simulated() {
    let ct = time("G1 X5 F300\nG1 Y5");
    assert!(ct.seconds.is_none());
    assert!(
        ct.not_simulated[0].contains("mode at program start"),
        "{:?}",
        ct.not_simulated
    );
    // A straight line needs no path mode.
    assert!(time("G1 X5 F300\nG1 X10").seconds.is_some());
}

#[test]
fn tapping_and_rotary_moves_are_not_simulated() {
    let tap = time("S500 M3\nG61\nG0 X1 Y1 Z1\nG84 X1 Y1 Z-0.5 R0.1 F10");
    assert!(
        tap.not_simulated.iter().any(|r| r.contains("G84")),
        "{tap:?}"
    );
    let rot = time("G61\nG0 A90");
    assert!(
        rot.not_simulated.iter().any(|r| r.contains("rotary")),
        "{rot:?}"
    );
}

#[test]
fn operator_stops_are_counted_not_timed() {
    let ct = time("G61\nG1 X10 F300\nM0");
    assert_eq!(ct.operator_stops, 1);
    assert!(close(seconds(&ct), 2.5));
}

#[test]
fn home_moves_count_as_assumed_positions() {
    let ct = time("G61\nG0 X1\nG28");
    let all = seconds(&ct);
    assert!(close(ct.assumed_position_s.unwrap_or(0.0), all), "{ct:?}");
}

#[test]
fn the_770mx_has_no_accelerations_so_its_time_is_not_simulated_but_bounded() {
    let r = common::run("G64 P0.001\nG0 X1 Y1 Z1\nG1 X2 F60\nG4 P2");
    let (_, machine) = common::rules_and_machine();
    let ct = cycle_time(&r, &machine);
    assert!(ct.seconds.is_none());
    for axis in ["X", "Y", "Z"] {
        let needle = format!("no acceleration for axis {axis}");
        assert!(
            ct.not_simulated.iter().any(|w| w.contains(&needle)),
            "{ct:?}"
        );
    }
    assert!(ct.not_simulated.iter().any(|w| w.contains("tool_change_s")));
    // Lower bound: G0 X1 Y1 Z1 is held by Z (1 in at 250 in/min: 0.24 s), G1 1 in at
    // F60 (1 s), dwell 2 s.
    assert!(close(ct.lower_bound_s.unwrap_or(0.0), 3.24), "{ct:?}");
}

#[test]
fn every_770mx_motion_value_is_a_calibration_value_with_its_source() {
    let (_, machine) = common::rules_and_machine();
    let named = machine.motion.named();
    assert!(!named.is_empty());
    for (name, p) in named {
        assert_eq!(p.basis.word(), "calibration", "{name} is not a manual fact");
        assert!(p.source.contains("CamCraft"), "{name}: {}", p.source);
    }
}

#[test]
fn a_refused_program_has_no_cycle_time() {
    let (rules, machine) = test_machine();
    let run = simulate("G20\nG1 X1\nM30\n", &rules, &machine);
    assert_eq!(run.outcome, Outcome::Refused);
    let ct = cycle_time(&run, &machine);
    assert!(ct.seconds.is_none() && ct.lower_bound_s.is_none());
    assert_eq!(ct.not_simulated, ["the control refuses the program"]);
}
