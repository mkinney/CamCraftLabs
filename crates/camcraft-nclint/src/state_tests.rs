//! Tests of the modal state. Our own test programs.

use super::*;
use crate::token::tokenize;

fn steps(text: &str) -> Vec<Step> {
    let mut m = Modal::default();
    tokenize(text).iter().filter_map(|b| m.apply(b)).collect()
}

#[test]
fn modal_motion_and_feed() {
    let s = steps("G90 G00 X0 Y0 Z5.\nG01 Z-1. F100.\nX10.\nG02 X20. I5. J0\n");
    assert_eq!(s.len(), 4);
    assert_eq!(s[0].kind, MoveKind::Rapid);
    assert_eq!(s[2].kind, MoveKind::Feed);
    assert_eq!(s[2].end[0], Some(10.0));
    assert_eq!(s[2].end[2], Some(-1.0));
    assert_eq!(s[3].kind, MoveKind::Arc { cw: true });
    assert_eq!(s[3].center, Some([Some(15.0), Some(0.0), Some(-1.0)]));
    assert_eq!(s[3].feed, Some(100.0));
}

#[test]
fn incremental_and_reference_return() {
    let s = steps("G00 X1. Y1. Z1.\nG91 X1.\nG28 Z0\nG90 X5.\n");
    assert_eq!(s[1].end[0], Some(2.0));
    assert_eq!(s[2].end[2], None);
}

#[test]
fn cycles_end_at_hole_bottom() {
    let s = steps("G00 X0 Y0 Z5.\nG81 X1. Y2. Z-3. R1. F50.\nX4.\nG80\n");
    assert_eq!(s[1].kind, MoveKind::Cycle);
    assert_eq!(s[1].end[..3], [Some(1.0), Some(2.0), Some(-3.0)]);
    assert_eq!(s[2].end[..3], [Some(4.0), Some(2.0), Some(-3.0)]);
}

#[test]
fn work_offset_change_forgets_the_position() {
    for wcs in ["G55", "G54.1 P2", "G59.1", "G59.3"] {
        let s = steps(&format!("G00 X1. Y1. Z1.\n{wcs}\nG91 X1.\n"));
        assert_eq!(s[1].end[0], None, "{wcs}");
    }
    let s = steps("G00 X1. Y1. Z1.\nG91 X1.\n");
    assert_eq!(s[1].end[0], Some(2.0));
}

#[test]
fn dwell_is_not_a_move() {
    let s = steps("G00 X0 Y0\nG04 X1.5\n");
    assert_eq!(s.len(), 1);
}

/// A motion code of one control replaces the mode before it, and its moves keep the position.
#[test]
fn a_motion_code_of_the_control_is_the_active_mode() {
    let mut m = Modal::for_control(Vec::new(), vec![(G, 320)], false);
    let blocks = tokenize("G00 X10. Z5.\nG32 Z-5. F1.\nX12.\nG01 X14.\n");
    let seen: Vec<_> = blocks
        .iter()
        .map(|b| (m.apply(b).map(|s| (s.kind, s.start[2])), m.motion))
        .collect();
    assert_eq!(
        seen,
        [
            (Some((MoveKind::Rapid, None)), Some((G, 0))),
            (None, Some((G, 320))),
            (None, Some((G, 320))),
            (Some((MoveKind::Feed, Some(-5.0))), Some((G, 10))),
        ]
    );
    assert!(!Modal::default().follows((G, 320)));
}

/// A motion code in the block of a fixed cycle does not end the cycle when the control's facts
/// say so (`cycle_wins_in_block`); G80 keeps the order it is written in (CamCraftLabs#1646).
#[test]
fn a_motion_code_with_a_fixed_cycle() {
    let in_cycle = |text: &str, wins: bool| {
        let mut m = Modal::for_control(Vec::new(), Vec::new(), wins);
        tokenize(text).iter().for_each(|b| {
            m.apply(b);
        });
        m.in_cycle()
    };
    // The order of the two codes makes no difference on a control with the key.
    assert!(in_cycle("G81 G01 X1. Z-1.\n", true));
    assert!(in_cycle("G01 G81 X1. Z-1.\n", true));
    // Without the key the code written last is the mode, as before.
    assert!(!in_cycle("G81 G01 X1. Z-1.\n", false));
    assert!(in_cycle("G01 G81 X1. Z-1.\n", false));
    // A block with no cycle keeps its motion code, with the key or without.
    let mut m = Modal::for_control(Vec::new(), Vec::new(), true);
    tokenize("G01 X1. Z-1.\n").iter().for_each(|b| {
        m.apply(b);
    });
    assert_eq!(m.motion, Some((G, 10)));
    // G80 ends the cycle by the order it is written in, with the key or without.
    assert!(!in_cycle("G81 G80\n", true));
    assert!(in_cycle("G80 G81 X1. Z-1.\n", true));
    assert!(!in_cycle("G81 G80\n", false));
    assert!(in_cycle("G80 G81 X1. Z-1.\n", false));
}
