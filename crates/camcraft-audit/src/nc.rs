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
//! word it does not know, a G word with a decimal (G91.1, G43.1), or a G91
//! block that establishes the first position - is read with `exact: false`,
//! and the posted checks (`crate::posted`) then stay off for it: their
//! positions would be wrong there.

use std::collections::BTreeMap;

/// The length unit a program states with G20 or G21.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// G20: inches.
    Inch,
    /// G21: millimeters.
    Millimeter,
}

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
    /// False when the program has not yet stated all three coordinates of
    /// the start or the end (the first blocks after a home move may name X
    /// and Y before Z): the missing one is then not known, not zero.
    pub known: bool,
}

/// A posted program, read.
pub struct Program {
    pub moves: Vec<NcMove>,
    /// The operation names the `(OPERATION: ...)` comments name, in order.
    pub sections: Vec<String>,
    /// True when any block carries a rotary word (A, B or C): the program
    /// is not plain 3-axis work.
    pub rotary: bool,
    /// The unit the program states last with G20 or G21; `None` when it
    /// states neither and the control's default applies.
    pub units: Option<Unit>,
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
        units: None,
        number: None,
        exact: true,
    };
    let mut pos: Option<[f64; 3]> = None;
    let mut known = [false; 3];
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
                // The value keeps its decimal: G91.1 scales to 911, outside
                // the known set, so the program is not exact.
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
            // distance modes, the G94 feed mode, and the words the catalog
            // posts write around them (G40, G43, G49, G54-G59, G80) that do
            // not move the tool or change how its coordinates read. Anything
            // else - a canned cycle, G18/G19, G93 (inverse-time feed: F is
            // not mm/min there, so the times would be wrong), an unknown
            // word - is not exact.
            if !matches!(
                g,
                0 | 10 | 20 | 30 | 170 | 200 | 210 | 280 | 300 | 400 | 430 | 490 | 530 | 540
                    ..=590 | 800 | 900 | 910 | 940
            ) {
                out.exact = false;
            }
            match g {
                0 | 10 | 20 | 30 => motion = (g / 10) as u8,
                900 => absolute = true,
                910 => absolute = false,
                200 => out.units = Some(Unit::Inch),
                210 => out.units = Some(Unit::Millimeter),
                _ => {}
            }
        }
        if let Some(f) = d.get(&'F') {
            feed = Some(*f);
        }
        if home {
            pos = None;
            known = [false; 3];
            continue;
        }
        let moved = |c: char| d.contains_key(&c);
        if !moved('X') && !moved('Y') && !moved('Z') {
            // An arc block that names only its centre is a full circle that
            // ends where it starts (RS-274 G2/G3). With an R in its place, or
            // before the first position, its path is not known.
            if motion < 2 || !(moved('I') || moved('J') || moved('R')) {
                continue;
            }
            if pos.is_none() {
                out.exact = false;
                continue;
            }
        }
        // A block without a known start position establishes it (the first
        // move of a program); it is not a move.
        // An axis the block does not name stays where it is: in G90 that is
        // the last position, in G91 an increment of 0.
        let last = pos.unwrap_or([0.0; 3]);
        let start_known = known == [true; 3];
        for (k, axis) in known.iter_mut().zip(['X', 'Y', 'Z']) {
            *k |= absolute && moved(axis);
        }
        let to: [f64; 3] =
            std::array::from_fn(|i| match (d.get(&['X', 'Y', 'Z'][i]).copied(), absolute) {
                (Some(v), true) => v,
                (Some(v), false) => last[i] + v,
                (None, _) => last[i],
            });
        if pos.is_none() {
            if !absolute {
                out.exact = false;
            }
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
            known: start_known,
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
    // The tolerance is a length: |R| may fall 0.001 mm short of half the
    // chord (a 3-decimal end point); the arc is then a half circle.
    if chord < 1e-9 || r.abs() < chord / 2.0 - 1e-3 {
        return None;
    }
    let h2 = r * r - chord * chord / 4.0;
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

/// Records an `OPERATION: ...` comment as the operation of the blocks that
/// follow. The whole text after `OPERATION:` is kept: an operation's own
/// name may contain `" - "`, so splitting at the first one would read the
/// wrong name. `crate::posted` matches the project's operation names against
/// it.
fn note_operation(txt: &str, sections: &mut Vec<String>, op: &mut Option<String>) {
    let Some(rest) = txt.trim().strip_prefix("OPERATION:") else {
        return;
    };
    // A trailing " -" is the dash with an empty comment after it: the
    // section is then the name alone, and the comment check reads it as a
    // missing comment rather than a name that matches no operation.
    let mut name = rest.trim().to_string();
    if let Some(stripped) = name.strip_suffix(" -") {
        name = stripped.trim_end().to_string();
    }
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
#[path = "nc_tests.rs"]
mod tests;
