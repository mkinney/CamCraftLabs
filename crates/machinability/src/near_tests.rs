//! Tests of the part in the machine and the points of MACH-NEAR-TRAVEL.

use super::*;

fn with(travel: V, workholding: f64, tool: f64) -> Settings {
    Settings {
        travel: Some(travel),
        workholding_height: Some(workholding),
        tool_length: Some(tool),
        ..Settings::default()
    }
}

#[test]
fn the_z_defaults_take_at_most_a_quarter_of_a_short_z_each() {
    // a router with 152 mm of Z: 38 mm vise and 38 mm tool, not 100 + 100 (more than Z)
    let short = Settings {
        travel: Some([800.0, 800.0, 152.0]),
        ..Settings::default()
    };
    let Some(e) = envelope([300.0, 300.0, 2.0], &short) else {
        panic!("envelope")
    };
    assert_eq!((e.workholding, e.tool), (38.0, 38.0));
    assert_eq!(e.tight, [false, false, false], "a 2 mm plate: {e:?}");
    // a mill with 500 mm of Z keeps the 100 mm defaults
    let tall = Settings {
        travel: Some([800.0, 800.0, 500.0]),
        ..Settings::default()
    };
    let Some(e) = envelope([10.0, 10.0, 10.0], &tall) else {
        panic!("envelope")
    };
    assert_eq!((e.workholding, e.tool), (100.0, 100.0));
    // given values are used as given, also on a short Z
    let Some(e) = envelope(
        [10.0, 10.0, 10.0],
        &with([800.0, 800.0, 152.0], 100.0, 100.0),
    ) else {
        panic!("envelope")
    };
    assert_eq!((e.workholding, e.tool), (100.0, 100.0));
}

#[test]
fn points_start_at_the_threshold_and_reach_the_weight_at_the_full_travel() {
    assert_eq!(points(0.5, 8.0), 0.0);
    assert_eq!(points(THRESHOLD, 8.0), 0.0);
    assert!((points(0.9, 8.0) - 8.0 * 2.0 / 3.0).abs() < 1e-9);
    assert_eq!(points(1.0, 8.0), 8.0);
    assert_eq!(points(1.3, 8.0), 8.0, "capped at the weight");
}

#[test]
fn no_travel_no_envelope() {
    assert_eq!(envelope([10.0, 10.0, 10.0], &Settings::default()), None);
}

#[test]
fn a_travel_of_zero_gives_no_envelope_and_no_endless_share() {
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let s = with([500.0, 500.0, bad], 10.0, 10.0);
        assert_eq!(envelope([10.0, 10.0, 10.0], &s), None, "Z travel {bad}");
        assert_eq!(drawn([10.0, 10.0, 10.0], &s, true), None, "Z travel {bad}");
    }
}

#[test]
fn the_part_is_turned_when_that_uses_less_of_x_and_y() {
    // 90 x 30 on a 100 x 60 table: straight uses 90 % of X; turned, 30 % of X and 150 % of Y
    let e = envelope([90.0, 30.0, 10.0], &with([100.0, 60.0, 500.0], 0.0, 0.0));
    assert!(e.as_ref().is_some_and(|e| !e.turned), "{e:?}");
    // 50 x 90 on a 100 x 60 table: turned it uses 90 % of X and 83 % of Y, not 150 % of Y
    let e = envelope([50.0, 90.0, 10.0], &with([100.0, 60.0, 500.0], 0.0, 0.0));
    let Some(e) = e else { panic!("envelope") };
    assert!(e.turned);
    assert_eq!(e.part, [90.0, 50.0, 10.0]);
    assert_eq!(e.tight, [true, true, false]);
}

#[test]
fn z_counts_the_part_the_workholding_and_the_tool() {
    let e = envelope(
        [10.0, 10.0, 120.0],
        &with([500.0, 500.0, 300.0], 60.0, 100.0),
    );
    let Some(e) = e else { panic!("envelope") };
    assert_eq!(e.z_used, 280.0);
    assert_eq!(e.z_room, 120.0, "300 - 120 - 60 left above the part");
    assert!((e.share[2] - 280.0 / 300.0).abs() < 1e-12);
    assert_eq!(e.tight, [false, false, true]);
}

#[test]
fn the_axis_of_a_finding_is_read_from_its_own_place() {
    for k in 0..3 {
        for turned in [false, true] {
            assert_eq!(axis_of(Some(&place(k, turned))), Some(k));
        }
    }
    assert_eq!(place(2, false), "whole part, Z axis");
    assert_eq!(axis_of(Some("whole part")), None);
    assert_eq!(axis_of(None), None);
}
