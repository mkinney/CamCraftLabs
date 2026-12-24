use super::*;
use crate::nc::words;

fn block(g: &mut Guard, text: &str) -> Result<bool, String> {
    g.block(&words(text).expect("words"))
        .map_err(|e| e.to_string())
}

fn one(text: &str) -> Result<bool, String> {
    block(&mut Guard::default(), text)
}

#[test]
fn a_dwell_is_not_a_move() {
    for t in ["G04 X200.", "G4 P500", "N10 G04 U2."] {
        assert_eq!(one(t), Ok(false), "{t}");
    }
    for t in ["G4 P1 G0 X5", "G4 Y5", "G0 G4 X1"] {
        assert!(one(t).is_err_and(|e| e.contains("G4")), "{t}");
    }
}

#[test]
fn a_word_given_twice_and_a_code_that_is_not_listed_are_refused() {
    let e = one("G1 X20. Y2.024 Y-5.").expect_err("twice");
    assert!(e.contains("Y is given twice"), "{e}");
    assert_eq!(one("G90 G17 M3 M8 X1"), Ok(true));
    for t in ["M98 P2", "M97 P2", "M198 P2", "M99", "M3.5", "M100"] {
        assert!(one(t).is_err_and(|e| e.contains("not supported")), "{t}");
    }
    assert!(one("G1.23").is_err());
}

#[test]
fn one_work_offset_is_read_and_a_change_is_refused() {
    let mut g = Guard::default();
    assert_eq!(block(&mut g, "G90 G54"), Ok(true));
    assert_eq!(block(&mut g, "G54 G0 X1"), Ok(true));
    let e = block(&mut g, "G55").expect_err("another");
    assert!(e.contains("work offset (G55)"), "{e}");
    let mut g = Guard::default();
    assert_eq!(block(&mut g, "G54.1 P1"), Ok(true));
    assert!(block(&mut g, "G54.1 P2").is_err());
    // A move in an offset that the program did not name.
    let mut g = Guard::default();
    g.move_words(&[('X', 1.0)], &['X'], false).expect("move");
    assert!(block(&mut g, "G54").is_err());
}

#[test]
fn a_word_that_can_change_the_path_is_refused_in_a_move() {
    let axes = ['X', 'Y', 'Z', 'A'];
    let check = |t: &str, arc| {
        let w = words(t).expect("words");
        Guard::default().move_words(&w, &axes, arc).is_ok()
    };
    assert!(check("N1 G1 X1 A5 F100 S500 M3 T1 H1 D1", false));
    assert!(check("G2 X1 Y1 I1 J0", true) && check("G2 X1 R5", true));
    assert!(check("G54.1 P1 G0 X1", false) && check("G64 P0.01 G1 X1", false));
    for t in ["G1 X1 R2", "G1 X1 C1", "G1 X1 U1", "G1 X1 P2", "G1 X1 B5"] {
        assert!(!check(t, false), "{t}");
    }
    assert!(!check("G2 X1 Y1 I1 P3", true));
}

#[test]
fn a_lone_carriage_return_is_refused() {
    for ok in ["", "G0 X1\nG0 X2", "G0 X1\r\nG0 X2\r\n", "G0 X1\r\r\nM30\r"] {
        assert!(line_ends(ok).is_ok(), "{ok:?}");
    }
    let e = line_ends("%\nG0 X1\rG0 X2").expect_err("lone").to_string();
    assert!(e.starts_with("line 2:"), "{e}");
}
