//! Unit tests of `worksheet/far.rs`.
//! Provenance: our own tests; the depths are worked out by hand.

use super::*;

const TWO: [f64; 2] = [0.25, 0.125];

fn far(outline: f64, wide: f64, inside: f64) -> Far {
    Far {
        outline,
        wide,
        inside,
    }
}

/// A part 20 mm high with a pocket 10 mm deep: 20.5 mm for the outline, 10 mm for the pocket.
#[test]
fn each_end_mill_has_its_own_depth() {
    let own = far(20.5, 0.0, 10.0);
    assert_eq!(own.reach(&Tool::Mill(0.25), &TWO), 20.5);
    assert_eq!(own.reach(&Tool::Mill(0.125), &TWO), 10.0);
    // One end mill does both.
    assert_eq!(own.reach(&Tool::Mill(0.25), &[0.25]), 20.5);
    assert_eq!(far(20.5, 0.0, 23.0).reach(&Tool::Mill(0.25), &[0.25]), 23.0);
    // A wide place in a side can be deeper than the outline.
    let side = far(20.5, 24.0, 3.0);
    assert_eq!(side.reach(&Tool::Mill(0.25), &TWO), 24.0);
    assert_eq!(side.reach(&Tool::Mill(0.125), &TWO), 3.0);
}

/// Four times 3.175 mm is 12.7 mm, and four times 6.35 mm is 25.4 mm.
#[test]
fn the_small_end_mill_has_the_limit_of_its_own_size() {
    assert!(far(20.5, 15.0, 12.7).stops(&TWO, 4.0).is_none());
    let small = far(20.5, 0.0, 15.0).stops(&TWO, 4.0).expect("too far");
    assert!(small.text.contains("1/8 in"), "{small:?}");
    assert!(small.text.contains("15 mm deep"), "{small:?}");
    assert!(far(20.5, 0.0, 15.0).stops(&[0.25], 4.0).is_none());
    let high = far(30.5, 0.0, 15.0).stops(&TWO, 4.0).expect("too far");
    assert!(high.text.contains("1/4 in"), "{high:?}");
    assert!(high.text.contains("too high for this page"), "{high:?}");
}

/// A wide place that is too deep for the first end mill stops the page as well.
#[test]
fn the_strong_end_mill_has_its_limit_in_the_wide_places() {
    let wide = far(20.5, 26.0, 3.0).stops(&TWO, 4.0).expect("too far");
    assert!(wide.text.contains("1/4 in"), "{wide:?}");
    assert!(wide.text.contains("26 mm deep"), "{wide:?}");
}
