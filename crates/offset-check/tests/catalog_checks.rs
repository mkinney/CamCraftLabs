//! Gaps that the review of CamCraftLabs#103 found, one test each: a missing
//! ring, a lead that gouges, a not-an-offset row that reads nothing, a step
//! in mm, and the reach of an open pocket.

use std::fs;

use offset_check::cases::CaseFile;
use offset_check::run::{Status, run};

mod common;

use common::*;

#[test]
fn a_lead_that_cuts_into_the_part_is_not_cut_off() {
    // The first move runs 10 mm along y -1.5: 0.5 mm into the part, for a 4 mm
    // tool that should be 2 mm out. A short step to the contour follows. Both
    // are off the contour and within the lead count, but they gouge.
    let extra = format!("{FLOOR_CASE}side=\"outside\"\nmode=\"on\"\n");
    let gouge = [
        rapid(),
        feed([0.0, -1.5], [10.0, -1.5]),
        feed([10.0, -1.5], [10.0, -2.0]),
        feed([10.0, -2.0], [0.0, -2.0]),
    ];
    assert_eq!(
        status("lead-gouge", Some(FLOOR), POCKET, &gouge, &extra),
        Status::Differ
    );
    // An inside pocket: a lead out to the wall side is a gouge too.
    let pocket = format!("{FLOOR_CASE}mode=\"on\"\n");
    let into_wall = [
        rapid(),
        feed([2.0, 5.0], [0.5, 5.0]),
        feed([0.5, 5.0], [2.0, 2.0]),
        feed([2.0, 2.0], [8.0, 2.0]),
    ];
    assert_eq!(
        status("lead-wall", Some(FLOOR), POCKET, &into_wall, &pocket),
        Status::Differ
    );
}

#[test]
fn inside_mode_measures_the_reach_on_the_closed_walls_of_an_open_pocket() {
    // Open at +x: the boundary in the air is left out, the rest is measured.
    let extra =
        format!("{FLOOR_CASE}open_side=\"+x\"\nopen_extend=20.0\nmode=\"inside\"\nreach=1.0\n");
    let along = [
        rapid(),
        feed([10.0, 2.0], [2.0, 2.0]),
        feed([2.0, 2.0], [2.0, 8.0]),
        feed([2.0, 8.0], [10.0, 8.0]),
    ];
    assert_eq!(
        status("open-reach-ok", Some(FLOOR), POCKET, &along, &extra),
        Status::Agree
    );
    let away = [rapid(), feed([4.0, 4.0], [6.0, 4.0])];
    assert_eq!(
        status("open-reach-bad", Some(FLOOR), POCKET, &away, &extra),
        Status::Differ
    );
}

#[test]
fn rings_mode_refuses_a_path_that_leaves_out_a_ring() {
    let extra = format!("{FLOOR_CASE}mode=\"rings\"\n");
    // Only the inner ring: the wall-finish ring is missing.
    let mut inner = vec![rapid()];
    inner.extend(rect(4.0, 6.0, true));
    assert_eq!(
        status("ring-no-outer", Some(FLOOR), POCKET, &inner, &extra),
        Status::Differ
    );
    // Only the outer ring: the inner one is missing.
    let mut outer = vec![rapid()];
    outer.extend(rect(2.0, 8.0, true));
    assert_eq!(
        status("ring-no-inner", Some(FLOOR), POCKET, &outer, &extra),
        Status::Differ
    );
    // Half of the outer ring is not enough either.
    let mut half = vec![
        rapid(),
        feed([2.0, 2.0], [8.0, 2.0]),
        feed([8.0, 2.0], [8.0, 8.0]),
    ];
    half.push(rapid());
    half.extend(rect(4.0, 6.0, true));
    assert_eq!(
        status("ring-half", Some(FLOOR), POCKET, &half, &extra),
        Status::Differ
    );
}

#[test]
fn rings_mode_refuses_a_ring_that_is_missing_at_one_z_level() {
    let extra = format!("{FLOOR_CASE}mode=\"rings\"\n");
    let both = |z: f64| {
        let mut m = rect_z(2.0, 8.0, true, z);
        m.extend(rect_z(4.0, 6.0, true, z));
        m
    };
    // Both rings at Z 7 and Z 5: each level is complete.
    let mut full = vec![rapid()];
    full.extend(both(7.0));
    full.extend(both(5.0));
    assert_eq!(
        status("ring-two-levels", Some(FLOOR), POCKET, &full, &extra),
        Status::Agree
    );
    // The lower level has only the inner ring: the wall ring is missing at
    // Z 5, so the wall between Z 5 and Z 7 keeps its stock.
    let mut low = vec![rapid()];
    low.extend(both(7.0));
    low.extend(rect_z(4.0, 6.0, true, 5.0));
    assert_eq!(
        status("ring-low-missing", Some(FLOOR), POCKET, &low, &extra),
        Status::Differ
    );
    // The upper level is short instead.
    let mut high = vec![rapid()];
    high.extend(rect_z(4.0, 6.0, true, 7.0));
    high.extend(both(5.0));
    assert_eq!(
        status("ring-high-missing", Some(FLOOR), POCKET, &high, &extra),
        Status::Differ
    );
}

#[test]
fn a_step_param_in_mm_is_refused_not_scaled() {
    // `stepover` is 2.0 (mm): as a fraction of the 4 mm tool it is 8 mm.
    let extra = format!("{FLOOR_CASE}mode=\"rings\"\nstep_param=\"stepover\"\n");
    let mut moves = vec![rapid()];
    moves.extend(rect(2.0, 8.0, true));
    let s = status("step-mm", Some(FLOOR), POCKET, &moves, &extra);
    assert!(s.is_failure(), "{s:?}");
}

#[test]
fn a_not_an_offset_row_still_reads_its_operation() {
    let dir = std::env::temp_dir().join(format!(
        "offset-check-modes-{}-none-gone",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let case = |camproj: &str, op: &str| {
        format!(
            "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
             [[catalog]]\nname=\"c\"\ncamproj=\"{camproj}\"\nop=\"{op}\"\n\
             boundary=\"none\"\ntriage=\"A drill.\"\n"
        )
    };
    // No project file: an error row, not "not an offset".
    let rows = run(
        &CaseFile::parse(&case("gone.camproj", "P")).unwrap(),
        Some(&dir),
    );
    assert!(rows[0].status.is_failure(), "{:?}", rows[0].status);
    // A project without that operation: the same.
    fs::write(
        dir.join("p.camproj"),
        "{\"entities\":[{\"kind\":\"tool\",\"name\":\"T\",\"tool\":{\"diameter\":4.0}}]}",
    )
    .unwrap();
    let rows = run(
        &CaseFile::parse(&case("p.camproj", "Nope")).unwrap(),
        Some(&dir),
    );
    assert!(rows[0].status.is_failure(), "{:?}", rows[0].status);
    fs::remove_dir_all(&dir).unwrap();
}
