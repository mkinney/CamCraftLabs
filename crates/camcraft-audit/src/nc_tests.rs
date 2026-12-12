use super::*;

#[test]
fn moves_feed_and_operations_are_read() {
    let p = read(
        "%\nO0001 (VMC)\nG21\n(OPERATION: Pocket1 - POCKET - G54)\nG90 G17 G94\nG00 Z27.\nG01 X5. Y0. Z9. F800.\nG03 X9. Y0. I2. F800.\nM30\n",
    );
    assert_eq!(p.number.as_deref(), Some("0001"));
    // The whole text after `OPERATION:` is the section: the operation's own
    // name may hold a `" - "`, so the reader keeps it whole.
    assert_eq!(p.sections, ["Pocket1 - POCKET - G54"]);
    assert!(!p.rotary && p.units == Some(Unit::Millimeter));
    // The first block (G00 Z27.) establishes the position; the two
    // blocks after it are the moves.
    assert_eq!(p.moves.len(), 2);
    assert_eq!(p.moves[0].feed, Some(800.0));
    assert!(p.moves[1].arc.is_some());
}

#[test]
fn a_home_move_ends_the_position() {
    let p =
        read("(OPERATION: A)\nG00 X1. Y1. Z1.\nG91 G28 Z0\nG90\nG00 X2. Y2. Z2.\nG01 Z5. F100.\n");
    // The first block of the program and the block after the home move
    // establish a position; only the block after that is a move.
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].from, [2.0, 2.0, 2.0]);
    assert_eq!(p.moves[0].to, [2.0, 2.0, 5.0]);
}

#[test]
fn rotary_words_and_inches_are_seen() {
    let p = read("G20\nG01 X1. A90. F5.\n");
    assert!(p.rotary && p.units == Some(Unit::Inch));
}

#[test]
fn partial_blocks_keep_the_other_coordinates() {
    let p = read("G90\nG00 X1. Y2. Z3.\nG00 Z9.\n");
    // The first block establishes the position; the partial block keeps
    // x and y from it.
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].from, [1.0, 2.0, 3.0]);
    assert_eq!(p.moves[0].to, [1.0, 2.0, 9.0]);
}

#[test]
fn a_decimal_g_word_is_not_read_as_a_plain_one() {
    // G91.1 (incremental arc centres) is not G91: the program stays in
    // absolute mode, so the second move ends at X5, not X10. The
    // decimal word also makes the program not exact (the posted checks
    // stay off for it).
    let p = read("G90 G91.1\nG00 X0. Y0. Z0.\nG01 X5. Y0. Z0. F100.\nG01 X5. Y0. Z0. F100.\n");
    assert!(!p.exact);
    assert_eq!(p.moves.len(), 2);
    assert_eq!(p.moves[0].to, [5.0, 0.0, 0.0]);
    assert_eq!(p.moves[1].to, [5.0, 0.0, 0.0]);
}

#[test]
fn an_r_arc_gets_its_centre_from_r() {
    // RS-274: R > 0 is the arc of 180 degrees or less, R < 0 the longer
    // one; G2 runs clockwise, G3 counter-clockwise.
    let p = read("G00 X0. Y0. Z0.\nG03 X100. Y0. R50. F600.\nG02 X110. Y0. R5.\n");
    assert!(p.exact);
    assert_eq!(p.moves[0].arc.map(|a| a.0), Some([50.0, 0.0]));
    let c = p.moves[1].arc.map(|a| a.0).unwrap_or([0.0; 2]);
    assert!((c[0] - 105.0).abs() < 1e-9 && c[1].abs() < 1e-9, "{c:?}");
    let p = read("G00 X0. Y0. Z0.\nG02 X6. Y0. R5.\nG02 X0. Y0. R-5.\n");
    let c = p.moves[0].arc.map(|a| a.0).unwrap_or([0.0; 2]);
    assert!(
        (c[0] - 3.0).abs() < 1e-9 && (c[1] + 4.0).abs() < 1e-9,
        "{c:?}"
    );
    let c = p.moves[1].arc.map(|a| a.0).unwrap_or([0.0; 2]);
    assert!(
        (c[0] - 3.0).abs() < 1e-9 && (c[1] + 4.0).abs() < 1e-9,
        "{c:?}"
    );
    // An R too small for the chord, or an R full circle, is not exact.
    assert!(!read("G00 X0. Y0. Z0.\nG02 X10. Y0. R2.\n").exact);
    assert!(!read("G00 X0. Y0. Z0.\nG02 X0. Y0. R2.\n").exact);
}

#[test]
fn an_arc_block_with_only_its_centre_is_a_full_circle() {
    // RS-274 G2/G3: without an end point the arc ends where it starts. The
    // motion word is modal, and either offset may stand alone.
    for (block, centre, ccw) in [
        ("G03 I-10. J0.", [0.0, 0.0], true),
        ("G02 I-10.", [0.0, 0.0], false),
        ("G03 J4.", [10.0, 4.0], true),
        ("G03 X10. Y0. I-10.\nI-10.", [0.0, 0.0], true),
        ("G91 G03 I-10.", [0.0, 0.0], true),
    ] {
        let p = read(&format!("G90\nG00 X10. Y0. Z5.\n{block} F600.\n"));
        assert!(p.exact, "{block}");
        assert_eq!(p.moves.len(), block.lines().count(), "{block}");
        let m = p.moves.last().unwrap();
        assert_eq!((m.from, m.to), ([10.0, 0.0, 5.0], [10.0, 0.0, 5.0]));
        assert_eq!(m.arc, Some((centre, ccw)), "{block}");
        assert!(m.known && !m.rapid, "{block}");
    }
    // The offsets alone do nothing in a straight motion.
    let p = read("G90\nG00 X10. Y0. Z5.\nG01 I-10. F600.\n");
    assert!(p.exact && p.moves.is_empty());
    // An R alone fits no circle, and before the first position (or after a
    // home move) the circle has no place.
    assert!(!read("G90\nG00 X10. Y0. Z5.\nG03 R10. F600.\n").exact);
    assert!(!read("G90\nG03 I-10. F600.\n").exact);
}

#[test]
fn canned_cycles_and_other_planes_are_not_exact() {
    assert!(!read("G98 G81 X0. Y0. Z-5. R2. F100.\nX10.\n").exact);
    assert!(!read("G73 X0. Y0. Z-5. R2. Q1. F100.\n").exact);
    assert!(!read("G18 G01 X1. Z1. F100.\n").exact);
    assert!(!read("G19 G01 X1. Z1. F100.\n").exact);
    // A G word the reader does not know is not exact either.
    assert!(!read("G61 G01 X1. F100.\n").exact);
}

#[test]
fn the_g_words_the_catalog_posts_write_keep_the_program_exact() {
    // The catalog posts write these around their moves (CamCraft's own
    // posts); none moves the tool or changes how its coordinates read,
    // so the posted checks stay on.
    let p = read("G17 G21 G40 G43 G49 G54 G80 G94\nG90\nG91 G28 Z0.\nG90 G00 X0. Y0. Z0.\n");
    assert!(p.exact);
}

#[test]
fn lower_case_words_and_semicolon_comments_are_read() {
    // Lower-case G-code is valid RS-274, and a `;` comment runs to the
    // end of the line: its letters are not words.
    let p = read("g90\ng00 x0. y0. z5.\n; a comment with G91 and words here\ng01 x1. f100.\n");
    assert!(p.exact);
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].to, [1.0, 0.0, 5.0]);
    assert_eq!(p.moves[0].feed, Some(100.0));
}

#[test]
fn in_g91_an_axis_the_block_does_not_name_does_not_move() {
    // In G91 a missing axis is an increment of 0, not the last position:
    // Z-5 from [10, 10, 25] ends at [10, 10, 20].
    let p = read("G90\nG00 X10. Y10. Z25.\nG91\nG01 Z-5. F100.\n");
    assert!(p.exact);
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].from, [10.0, 10.0, 25.0]);
    assert_eq!(p.moves[0].to, [10.0, 10.0, 20.0]);
}

#[test]
fn an_r_end_a_rounding_past_the_diameter_stays_exact() {
    // The tolerance is a length (R may fall 0.001 mm short of half the
    // chord), not mm squared: X10.001 with R5 is a half circle whose end
    // is rounded to 3 decimals.
    let p = read("G00 X0. Y0. Z0.\nG02 X10.001 Y0. R5.\n");
    assert!(p.exact);
    let c = p.moves[0].arc.map(|a| a.0).unwrap_or([0.0; 2]);
    assert!((c[0] - 5.0005).abs() < 1e-9 && c[1].abs() < 1e-9, "{c:?}");
    // 0.01 mm short is more than rounding: not exact.
    assert!(!read("G00 X0. Y0. Z0.\nG02 X10.02 Y0. R5.\n").exact);
}

#[test]
fn inverse_time_feed_is_not_exact() {
    // G93 reads F as the inverse of the move's minutes, not mm/min: the
    // posted times would be wrong, so the program is not exact.
    assert!(!read("G93\nG00 X0. Y0. Z5.\nG01 X10. F2.\n").exact);
}

#[test]
fn units_are_modal_and_the_last_stated_wins() {
    assert_eq!(
        read("G21 G90\nG01 X1. F100.\n").units,
        Some(Unit::Millimeter)
    );
    let p = read("G21\nG20\nG01 X1. F100.\n");
    assert_eq!(p.units, Some(Unit::Inch));
    // A program that states neither leaves the control's default in place.
    assert_eq!(read("G90\nG01 X1. F100.\n").units, None);
}

#[test]
fn an_operation_name_with_a_dash_is_kept_whole() {
    // The catalog writes `(OPERATION: Name - TYPE - G54)`; a name that
    // itself holds a `" - "` must not be cut at the first one.
    let p = read("(OPERATION: Face - Slot - POCKET - G54)\nG00 X1. Y1. Z1.\nG01 X2. F100.\n");
    assert_eq!(p.sections, ["Face - Slot - POCKET - G54"]);
    assert_eq!(p.moves[0].op.as_deref(), Some("Face - Slot - POCKET - G54"));
    // A trailing " -" is the dash with an empty comment after it: the
    // section is then the name alone, and the comment check reads it as a
    // missing comment.
    let p = read("(OPERATION: Pocket1 - )\nG00 X1. Y1. Z1.\nG01 X2. F100.\n");
    assert_eq!(p.sections, ["Pocket1"]);
}

#[test]
fn a_g91_block_that_establishes_the_first_position_is_not_exact() {
    // In G91 the first position block reads as an increment from nowhere:
    // the reader cannot place it, so the program is not exact and the
    // posted checks stay off for it.
    let p = read("G91\nG00 X5. Y0. Z0.\nG01 X5. F100.\n");
    assert!(!p.exact);
    // The same program in G90 is exact.
    let p = read("G90\nG00 X5. Y0. Z0.\nG01 X5. F100.\n");
    assert!(p.exact);
}
