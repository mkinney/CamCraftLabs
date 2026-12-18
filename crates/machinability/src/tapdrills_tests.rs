//! Tests of the tap, number and letter drills (CamCraftLabs#611).

use super::*;
use crate::holes::{common_sizes, is_common_size};

/// The rows of the issue's table: (hole mm, thread).
const ROWS: [(f64, &str); 7] = [
    (3.3, "M4 x 0.7"),
    (4.2, "M5 x 0.8"),
    (6.7, "M8 x 1.25"),
    (10.2, "M12 x 1.75"),
    (0.2010 * 25.4, "1/4-20"),
    (0.2570 * 25.4, "5/16-18"),
    (5.0, "M6 x 1"),
];

#[test]
fn each_tap_drill_of_the_table_is_a_common_size_and_names_its_thread() {
    for (d, thread) in ROWS {
        assert!(is_common_size(d), "D{d}");
        assert_eq!(thread_for(d).as_deref(), Some(thread), "D{d}");
    }
}

#[test]
fn odd_holes_stay_findings() {
    // odd_hole (D6.3) and machinability_demo (D5.13) must still get MACH-HOLE-SIZE.
    for d in [6.3, 5.13] {
        assert!(!is_common_size(d), "D{d}");
        assert_eq!(thread_for(d), None, "D{d}");
    }
    // Not every 0.1 mm step above 3 mm is a drill.
    assert!(!is_common_size(7.3));
}

#[test]
fn number_and_letter_drills_are_their_chart_sizes() {
    assert!((NUMBER[6] - 0.2010).abs() < 1e-9, "No. 7");
    assert!((NUMBER[79] - 0.0135).abs() < 1e-9, "No. 80");
    assert!((LETTER[5] - 0.257).abs() < 1e-9, "F");
    // The series fall: No. 1 is the largest number drill, A the smallest letter drill.
    assert!(NUMBER.windows(2).all(|w| w[0] > w[1]));
    assert!(LETTER.windows(2).all(|w| w[0] < w[1]));
    const { assert!(NUMBER[0] < LETTER[0]) };
    for x in NUMBER.iter().chain(LETTER.iter()) {
        assert!(is_common_size(x * 25.4), "{x} in");
    }
}

#[test]
fn the_metric_tap_drill_is_the_major_diameter_minus_the_pitch() {
    for (d, p) in METRIC {
        let x = d - p;
        assert!(is_common_size(x), "M{d} x {p}");
        assert!(thread_for(x).is_some(), "M{d} x {p}");
    }
    // M8 x 1.25 gives 6.75: the charts' 6.7 and 6.8 are both tap drills.
    assert_eq!(metric_drills(8.0, 1.25)[1..], [6.7, 6.8]);
    assert_eq!(thread_for(6.8).as_deref(), Some("M8 x 1.25"));
}

#[test]
fn a_rounded_down_drill_is_not_a_tap_drill() {
    // OSG: M1.6 x 0.35 needs >= 1.221 mm. Guhring: M2.5 x 0.45 needs 2.013 to 2.138 mm.
    for d in [1.2, 2.0] {
        assert!(is_common_size(d), "D{d} stays a common drill");
    }
    // 1.2 mm is within 0.02 mm of 3/64 in, the #0-80 tap drill: that thread is right.
    assert_eq!(thread_for(1.2).as_deref(), Some("#0-80"));
    assert_eq!(thread_for(2.0), None);
    assert_eq!(thread_for(1.25).as_deref(), Some("M1.6 x 0.35"));
    assert_eq!(thread_for(2.05).as_deref(), Some("M2.5 x 0.45"));
}

#[test]
fn the_nearest_drill_can_be_a_tap_drill() {
    // Below D3.35 the nearest drill is now 3.3 (M4 tap drill), above it No. 29 (3.454).
    let (lo, hi) = common_sizes(3.35);
    assert!((lo.unwrap_or(0.0) - 3.3).abs() < 1e-9, "{lo:?}");
    assert!(
        (hi.unwrap_or(0.0) - NUMBER[28] * 25.4).abs() < 1e-9,
        "{hi:?}"
    );
}
