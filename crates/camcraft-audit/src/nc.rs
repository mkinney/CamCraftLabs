//! Reads the moves of a posted NC program: an RS-274 / ISO 6983 subset
//! (G0-G3 in G17, G20/G21, G90/G91, I/J incremental arc centres; the
//! Fanuc-style `(OPERATION: ...)` comments name the operation, as
//! CamCraft's posts write them; `(...)` and `;` to end of line are
//! comments, and words are case-insensitive). Our own reader for the
//! audit's own posted-output checks; the same public standard cl-check's
//! reader implements. An R arc gets its centre from R (R > 0 the arc of
//! 180 degrees or less, R < 0 the longer one); an R that fits no arc (too
//! short for the chord, or a full circle) makes the program not exact.
//! Moves to machine home (G28/G30/G53) end the current position.
//! A program that holds anything this reader does not model - a canned
//! cycle (G73, G74, G76, G81-G89), a plane other than G17 (G18/G19), a G
//! word it does not know, or a G word with a decimal (G91.1, G43.1) - is
//! read with `exact: false`, and the posted checks (`crate::posted`) then
//! stay off for it: their positions would be wrong there.

use std::collections::BTreeMap;

/// One tool-tip move of the program.
pub struct NcMove {
    /// The 1-based line of the block.
    pub line: usize,
    /// The operation the block belongs to (the last `(OPERATION: ...)`
    /// comment before it), when the program names one.
    pub op: Option<String>,
    /// True for a G0 move.
    pub rapid: bool,
    pub from: [f64; 3],
    pub to: [f64; 3],
    /// The F word in force (modal), mm/min or in/min as the program states.
    pub feed: Option<f64>,
    /// An arc in G17: its centre and whether it runs counter-clockwise.
    pub arc: Option<([f64; 2], bool)>,
}

/// A posted program, read.
pub struct Program {
    pub moves: Vec<NcMove>,
    /// The operation names the `(OPERATION: ...)` comments name, in order.
    pub sections: Vec<String>,
    /// True when any block carries a rotary word (A, B or C): the program
    /// is not plain 3-axis work.
    pub rotary: bool,
    /// True when the program states G20 (inches).
    pub inch: bool,
    /// The program number (an O word), when the program has one.
    pub number: Option<String>,
    /// False when the program holds something this reader does not model
    /// (see the module comment): the posted time and retract checks stay
    /// off for it, because their positions would be wrong there.
    pub exact: bool,
}

/// Reads `text`. Lenient on purpose: a line the reader cannot use carries
/// no move; only the program's own words decide what is in it.
pub fn read(text: &str) -> Program {
    let mut out = Program {
        moves: Vec::new(),
        sections: Vec::new(),
        rotary: false,
        inch: false,
        number: None,
        exact: true,
    };
    let mut pos: Option<[f64; 3]> = None;
    let mut motion: u8 = 1;
    let mut feed: Option<f64> = None;
    let mut absolute = true;
    let mut op: Option<String> = None;
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let code = strip_comments(raw, &mut out.sections, &mut op);
        let mut d: BTreeMap<char, f64> = BTreeMap::new();
        let mut gs: Vec<i64> = Vec::new();
        for (letter, value) in words(&code) {
            match letter {
                // The value keeps its decimal: G91.1 is not G91. A G word
                // with a decimal (G91.1, G43.1) is one this reader does
                // not model, so the program is not exact.
                'G' => {
                    let scaled = (value * 10.0).round() as i64;
                    if (value * 10.0 - scaled as f64).abs() > 1e-6 {
                        out.exact = false;
                    }
                    gs.push(scaled);
                }
                'A' | 'B' | 'C' => out.rotary = true,
                c if c.is_ascii_alphabetic() => {
                    d.insert(c, value);
                }
                _ => {}
            }
        }
        if out.number.is_none() {
            out.number = o_number(raw);
        }
        let home = gs.iter().any(|g| matches!(g, 280 | 300 | 530));
        for g in gs {
            // The G words the reader models (G values scaled by 10): the
            // motions, the G17 plane, the units, the home moves, the
            // distance and feed modes, and the words the catalog posts
            // write around them (G40, G43, G49, G54-G59, G80) that do not
            // move the tool or change how its coordinates read. Anything
            // else - a canned cycle, G18/G19, an unknown word - is not
            // exact.
            if !matches!(
                g,
                0 | 10 | 20 | 30 | 170 | 200 | 210 | 280 | 300 | 400 | 430 | 490 | 530 | 540
                    ..=590 | 800 | 900 | 910 | 930 | 940
            ) {
                out.exact = false;
            }
            match g {
                0 | 10 | 20 | 30 => motion = (g / 10) as u8,
                900 => absolute = true,
                910 => absolute = false,
                200 => out.inch = true,
                _ => {}
            }
        }
        if let Some(f) = d.get(&'F') {
            feed = Some(*f);
        }
        if home {
            pos = None;
            continue;
        }
        let moved = |c: char| d.contains_key(&c);
        if !moved('X') && !moved('Y') && !moved('Z') {
            continue;
        }
        // A block without a known start position establishes it (the first
        // move of a program); it is not a move.
        let last = pos.unwrap_or([0.0; 3]);
        let to = [
            d.get(&'X').copied().unwrap_or(last[0]),
            d.get(&'Y').copied().unwrap_or(last[1]),
            d.get(&'Z').copied().unwrap_or(last[2]),
        ];
        let to = if absolute {
            to
        } else {
            [last[0] + to[0], last[1] + to[1], last[2] + to[2]]
        };
        if pos.is_none() {
            pos = Some(to);
            continue;
        }
        let from = pos.unwrap_or([0.0; 3]);
        let ccw = motion == 3;
        let r_form = !moved('I') && !moved('J');
        let center = match d.get(&'R') {
            Some(r) if motion >= 2 && r_form => r_center(from, to, *r, ccw),
            _ => Some([
                from[0] + d.get(&'I').copied().unwrap_or(0.0),
                from[1] + d.get(&'J').copied().unwrap_or(0.0),
            ]),
        };
        if center.is_none() {
            out.exact = false;
        }
        let arc = (motion >= 2).then(|| (center.unwrap_or([from[0], from[1]]), ccw));
        out.moves.push(NcMove {
            line,
            op: op.clone(),
            rapid: motion == 0,
            from,
            to,
            feed,
            arc,
        });
        pos = Some(to);
    }
    out
}

/// The centre of an R-form arc in G17 (RS-274: R > 0 takes the arc of 180
/// degrees or less, R < 0 the longer one). None when no arc fits: an R
/// shorter than half the chord (beyond rounding), or a full circle.
fn r_center(from: [f64; 3], to: [f64; 3], r: f64, ccw: bool) -> Option<[f64; 2]> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let chord = dx.hypot(dy);
    let h2 = r * r - chord * chord / 4.0;
    if chord < 1e-9 || h2 < -1e-3 {
        return None;
    }
    // Left of the chord for a short CCW arc; right for a short CW one.
    let side = if ccw == (r > 0.0) { 1.0 } else { -1.0 };
    let h = side * h2.max(0.0).sqrt() / chord;
    Some([
        (from[0] + to[0]) / 2.0 - dy * h,
        (from[1] + to[1]) / 2.0 + dx * h,
    ])
}

/// The `O` word of a line, when the line starts with one.
fn o_number(raw: &str) -> Option<String> {
    let first = raw.split_whitespace().next()?;
    let rest = first.strip_prefix('O')?;
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    (!digits.is_empty()).then_some(digits)
}

/// Removes the comments of one line - `( ... )` and `;` to end of line -
/// and returns the code; an `OPERATION:` comment names the operation of
/// the blocks that follow.
fn strip_comments(raw: &str, sections: &mut Vec<String>, op: &mut Option<String>) -> String {
    let mut code = String::with_capacity(raw.len());
    let mut comment: Option<String> = None;
    for c in raw.chars() {
        if c == ';' && comment.is_none() {
            break;
        }
        match c {
            '(' if comment.is_none() => comment = Some(String::new()),
            ')' => {
                if let Some(txt) = comment.take() {
                    note_operation(&txt, sections, op);
                }
            }
            _ => {
                if let Some(txt) = comment.as_mut() {
                    txt.push(c);
                } else {
                    code.push(c);
                }
            }
        }
    }
    code
}

/// Records an `OPERATION: <name> - ...` comment as the operation of the
/// blocks that follow.
fn note_operation(txt: &str, sections: &mut Vec<String>, op: &mut Option<String>) {
    let Some(rest) = txt.trim().strip_prefix("OPERATION:") else {
        return;
    };
    let name = rest.split(" - ").next().unwrap_or("").trim().to_string();
    if name.is_empty() {
        return;
    }
    *op = Some(name.clone());
    if !sections.contains(&name) {
        sections.push(name);
    }
}

/// The letter/number words of one code line.
fn words(code: &str) -> Vec<(char, f64)> {
    let mut out = Vec::new();
    let mut letter: Option<char> = None;
    let mut num = String::new();
    fn flush(out: &mut Vec<(char, f64)>, letter: &mut Option<char>, num: &mut String) {
        if let Some(l) = letter.take()
            && let Ok(v) = num.parse()
        {
            out.push((l, v));
        }
        num.clear();
    }
    for c in code.chars() {
        if c.is_ascii_alphabetic() {
            flush(&mut out, &mut letter, &mut num);
            // Words are case-insensitive: `g91` is `G91`.
            letter = Some(c.to_ascii_uppercase());
        } else if c.is_ascii_digit() || c == '.' || (c == '-' && num.is_empty()) {
            num.push(c);
        } else if !c.is_whitespace() {
            flush(&mut out, &mut letter, &mut num);
        }
    }
    flush(&mut out, &mut letter, &mut num);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_feed_and_operations_are_read() {
        let p = read(
            "%\nO0001 (VMC)\nG21\n(OPERATION: Pocket1 - POCKET - G54)\nG90 G17 G94\nG00 Z27.\nG01 X5. Y0. Z9. F800.\nG03 X9. Y0. I2. F800.\nM30\n",
        );
        assert_eq!(p.number.as_deref(), Some("0001"));
        assert_eq!(p.sections, ["Pocket1"]);
        assert!(!p.rotary && !p.inch);
        // The first block (G00 Z27.) establishes the position; the two
        // blocks after it are the moves.
        assert_eq!(p.moves.len(), 2);
        assert_eq!(p.moves[0].feed, Some(800.0));
        assert!(p.moves[1].arc.is_some());
    }

    #[test]
    fn a_home_move_ends_the_position() {
        let p = read(
            "(OPERATION: A)\nG00 X1. Y1. Z1.\nG91 G28 Z0\nG90\nG00 X2. Y2. Z2.\nG01 Z5. F100.\n",
        );
        // The first block of the program and the block after the home move
        // establish a position; only the block after that is a move.
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].from, [2.0, 2.0, 2.0]);
        assert_eq!(p.moves[0].to, [2.0, 2.0, 5.0]);
    }

    #[test]
    fn rotary_words_and_inches_are_seen() {
        let p = read("G20\nG01 X1. A90. F5.\n");
        assert!(p.rotary && p.inch);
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
}
