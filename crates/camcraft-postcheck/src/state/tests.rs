//! Unit tests of the modal state (RS-274/NGC, NIST IR 6556); our own programs.

use super::*;
use camcraft_nclint::token::tokenize;

fn block(s: &str) -> Block {
    tokenize(s).remove(0)
}

#[test]
fn cycles_and_motion_codes() {
    assert!(is_cycle(g(830)) && is_cycle(g(730)) && is_cycle(g(890)));
    assert!(!is_cycle(g(800)) && !is_cycle(g(835)) && !is_cycle(('M', 830)));
    assert!(is_motion(g(0)) && is_motion(g(383)) && is_motion(g(810)));
    assert!(is_motion(g(330)) && is_motion(g(331)) && !is_motion(g(170)));
    assert!(!is_motion(g(740)) && !is_motion(g(760)));
}

#[test]
fn modes_tool_and_units() {
    let mut s = State::default();
    let fx = s.apply_modes(&block("G20 G17 G90 G54 T5 M6 S1000 M3 M8 F10"));
    assert!(fx.tool_change && fx.has_f && s.length_pending);
    assert_eq!(s.tool_selected, Mode::Set(5));
    assert_eq!((s.spindle, s.offset), (Spindle::On, Mode::Set(540)));
    s.pos = [Some(1.0), None, Some(2.0)];
    s.apply_modes(&block("G21"));
    assert_eq!(s.pos[0], Some(25.4));
    s.apply_modes(&block("G43 H5"));
    assert!(!s.length_pending);
    s.apply_modes(&block("G93"));
    assert!(s.feed_mode == Mode::Set(FeedMode::InverseTime) && s.feed_switched);
    s.apply_modes(&block("G95 F0.1"));
    assert!(s.feed_mode == Mode::Set(FeedMode::PerRevolution) && !s.feed_switched);
    s.apply_modes(&block("G95"));
    assert!(!s.feed_switched);
    s.apply_modes(&block("G94"));
    assert!(s.feed_mode == Mode::Set(FeedMode::PerMinute) && s.feed_switched);
}

#[test]
fn incremental_target() {
    let mut s = State {
        absolute: Mode::Set(false),
        pos: [Some(1.0), None, Some(0.0)],
        ..State::default()
    };
    let t = s.target(&block("G1 X1 Y2 Z-1"));
    assert_eq!(t, [Some(2.0), None, Some(-1.0)]);
    s.absolute = Mode::Unknown;
    assert_eq!(s.target(&block("G1 X1")), [None, None, Some(0.0)]);
}

#[test]
fn the_code_that_takes_the_motion_mode_wins_over_a_setting() {
    for text in ["G76 G187 P1", "G187 P1 G76", "G16 G76", "G76 G16"] {
        let fx = State::default().apply_modes(&block(text));
        assert_eq!(fx.unread, Some(g(760)), "{text}");
    }
}
