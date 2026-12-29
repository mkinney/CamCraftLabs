//! CAST-THIN-FEED follows the way through the metal (CamCraftLabs#1537): silent when a thin section
//! gets thicker towards its feeder or lies near the thick metal under it, and not silent for a
//! plate of one thickness or for one that gets thinner again on the way.
//! Provenance: our own test parts.

#[allow(dead_code)]
#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, cut_box};
use machinability::brep::Brep;
use mold::Settings;

fn notes(part: &Brep, pull: P) -> Vec<String> {
    let s = Settings {
        process: "gravity-sand".into(),
        material: "aluminium-a356".into(),
        pull,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    c.report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "CAST-THIN-FEED")
        .map(|f| f.what)
        .collect()
}

/// A plate 40 wide along X, in steps of (length, thickness), pulled up.
fn steps(steps: &[(f64, f64)]) -> Vec<String> {
    steps_wide(40.0, steps)
}

/// The same, `wide` mm wide.
fn steps_wide(wide: f64, steps: &[(f64, f64)]) -> Vec<String> {
    let high = steps.iter().map(|s| s.1).fold(0.0, f64::max);
    let mut x = 0.0;
    let mut cuts = Vec::new();
    for (long, thick) in steps {
        if *thick < high {
            cuts.push(([x, 0.0, *thick], [x + long, wide, high]));
        }
        x += long;
    }
    notes(&cut_box([x, wide, high], &cuts), [0.0, 0.0, 1.0])
}

/// More than one step is under half the section of the block, so places right beside a step are
/// asked for too.
#[test]
fn a_place_beside_a_step_starts_in_its_own_metal() {
    for (wide, plate) in [
        (40.0, [(30.0, 5.0), (30.0, 8.0), (30.0, 14.0), (30.0, 40.0)]),
        (60.0, [(40.0, 4.0), (40.0, 6.0), (40.0, 9.2), (30.0, 30.0)]),
    ] {
        let f = steps_wide(wide, &plate);
        assert!(f.is_empty(), "{plate:?}: {f:?}");
    }
}

/// At some of these widths the places nearest to the side of the plate are in no voxel.
#[test]
fn a_place_at_the_side_of_a_plate_finds_its_way() {
    for wide in 50..=66 {
        let f = steps_wide(f64::from(wide), &[(25.0, 4.0), (25.0, 6.4), (30.0, 30.0)]);
        assert!(f.is_empty(), "{wide}: {f:?}");
    }
}

#[test]
fn a_plate_in_steps_towards_the_feeder_gets_no_note() {
    for long in [30.0, 45.0] {
        let f = steps(&[(long, 5.0), (long, 8.0), (long, 14.0)]);
        assert!(f.is_empty(), "{long}: {f:?}");
    }
}

/// The same plate standing on its side, with the pull along X.
#[test]
fn the_pull_may_be_any_axis() {
    let part = |thin: f64| {
        cut_box(
            [14.0, 120.0, 40.0],
            &[
                ([5.0, 0.0, 0.0], [14.0, 40.0, 40.0]),
                ([thin, 40.0, 0.0], [14.0, 80.0, 40.0]),
            ],
        )
    };
    let pull = [1.0, 0.0, 0.0];
    assert!(notes(&part(8.0), pull).is_empty());
    assert_eq!(notes(&part(5.0), pull).len(), 1);
}

#[test]
fn a_long_plate_of_one_thickness_still_gets_the_note() {
    let f = steps(&[(80.0, 5.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("about 5.0 mm"), "{f:?}");
}

/// The thin place in the middle freezes before the thicker end behind it.
#[test]
fn a_plate_that_gets_thinner_again_on_the_way_still_gets_the_note() {
    let f = steps(&[(30.0, 5.0), (30.0, 8.0), (40.0, 5.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
}

/// A step that is shorter than the reach of the thin section is no thicker section.
#[test]
fn a_short_step_at_the_foot_of_the_block_changes_nothing() {
    let f = steps(&[(80.0, 5.0), (4.0, 8.0), (30.0, 14.0)]);
    assert_eq!(f.len(), 1, "{f:?}");
}

/// A bar 20 x 20 with a flange 4 mm thick along it. The far corners of the flange are more than
/// twice the bar's section from the one place of the feeder, but the bar is right beside them.
#[test]
fn a_flange_along_a_thick_bar_is_near_the_thick_metal() {
    let part = |wide: f64| {
        cut_box(
            [120.0, 20.0 + wide, 20.0],
            &[([0.0, 20.0, 4.0], [120.0, 20.0 + wide, 20.0])],
        )
    };
    let up = [0.0, 0.0, 1.0];
    let f = notes(&part(25.0), up);
    assert!(f.is_empty(), "{f:?}");
    assert_eq!(notes(&part(70.0), up).len(), 1, "a wide flange has no feed");
}

/// A plate `long` x 60 x `thin` along X with a block at its end, and a rib `wide` thick and `high`
/// high along its middle.
fn ribbed(long: f64, thin: f64, wide: f64, high: f64) -> Vec<String> {
    let (end, top) = (long + 30.0, (thin + high).max(30.0));
    let (a, b) = (30.0 - wide / 2.0, 30.0 + wide / 2.0);
    let part = cut_box(
        [end, 60.0, top],
        &[
            ([0.0, 0.0, thin], [long, a, top]),
            ([0.0, b, thin], [long, 60.0, top]),
            ([0.0, a, thin + high], [long, b, top]),
            ([long, 0.0, 30.0], [end, 60.0, top]),
        ],
    );
    notes(&part, [0.0, 0.0, 1.0])
}

/// The metal is thicker all along the root of a rib, but that is no thicker section.
#[test]
fn a_rib_along_a_plate_of_one_thickness_changes_nothing() {
    for long in [80.0, 160.0, 240.0] {
        for (thin, wide) in [(4.0, 4.0), (5.0, 5.0), (6.0, 6.0), (6.0, 4.2)] {
            for high in [12.0, 40.0] {
                let f = ribbed(long, thin, wide, high);
                assert_eq!(f.len(), 1, "{long} {thin} {wide} {high}: {f:?}");
            }
        }
    }
    let f = ribbed(160.0, 6.0, 6.0, 12.0);
    assert!(f[0].contains("about 6.0 mm"), "{f:?}");
}

/// The same with a fillet as large as the wall at the root of the rib, in five stairs.
#[test]
fn a_fillet_along_the_root_of_the_rib_changes_nothing() {
    for thin in [4.0, 6.0] {
        let mut cuts = vec![([160.0, 0.0, 30.0], [190.0, 60.0, 40.0])];
        for i in 0..5 {
            let share = |k: f64| k / 5.0 * thin;
            let x = thin - share(f64::from(i) + 0.5);
            let up = thin + thin - (thin * thin - x * x).sqrt();
            let (near, far) = (share(f64::from(i)), share(f64::from(i) + 1.0));
            let (a, b) = (30.0 - thin / 2.0, 30.0 + thin / 2.0);
            cuts.push(([0.0, a - far, up], [160.0, a - near, 40.0]));
            cuts.push(([0.0, b + near, up], [160.0, b + far, 40.0]));
        }
        let half = 1.5 * thin;
        cuts.push(([0.0, 0.0, thin], [160.0, 30.0 - half, 40.0]));
        cuts.push(([0.0, 30.0 + half, thin], [160.0, 60.0, 40.0]));
        let f = notes(&cut_box([190.0, 60.0, 40.0], &cuts), [0.0, 0.0, 1.0]);
        assert_eq!(f.len(), 1, "{thin}: {f:?}");
        assert!(f[0].contains(&format!("about {thin:.1} mm")), "{f:?}");
    }
}

/// The thin run is far longer than the step and the reach of the block together.
#[test]
fn a_step_before_the_block_does_not_feed_a_long_plate() {
    for long in [100.0, 200.0, 300.0] {
        for step in [
            (6.0, 5.2),
            (10.0, 5.2),
            (15.0, 5.2),
            (6.0, 6.0),
            (20.0, 6.0),
        ] {
            let f = steps(&[(long, 4.0), step, (30.0, 30.0)]);
            assert_eq!(f.len(), 1, "{long} {step:?}: {f:?}");
        }
    }
}

/// The first block has no feeder, and only a thin web joins it to the block that has one.
#[test]
fn a_block_behind_a_thin_web_does_not_feed() {
    for tab in [15.0, 25.0, 35.0] {
        for web in [10.0, 30.0] {
            let f = steps(&[(tab, 5.0), (80.0, 28.0), (web, 5.0), (80.0, 30.0)]);
            assert_eq!(f.len(), 1, "{tab} {web}: {f:?}");
        }
    }
}

/// A plate padded evenly up to the block, in stairs of 0.25 mm, is what the fix of the note asks.
#[test]
fn an_even_taper_up_to_the_block_gets_no_note() {
    for (long, thick) in [
        (60.0, 18.0),
        (120.0, 18.0),
        (60.0, 12.0),
        (120.0, 12.0),
        (100.0, 8.0),
    ] {
        let n = ((thick - 4.0) * 4.0) as usize;
        let mut plate: Vec<(f64, f64)> = (0..n)
            .map(|i| (long / n as f64, 4.125 + 0.25 * i as f64))
            .collect();
        plate.push((20.0, 20.0));
        let f = steps(&plate);
        assert!(f.is_empty(), "{long} {thick}: {f:?}");
    }
}
