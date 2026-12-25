//! Reads a posted 2-axis turning program (G00 and G01 moves in X and Z) into
//! operations of moves. An operation starts at the CamCraft post's own
//! `(OPERATION: <name> - <KIND> - <wcs>)` comment. Anything the reader cannot
//! turn into a straight move of the tool tip (arcs, canned cycles, incremental
//! words, nose compensation, a coordinate preset) is refused with its line, so
//! the check never reports on a path it did not read. Threading (G32) moves
//! are not read; the operation is marked so. Source: our own design, from the
//! ISO 6983 (RS-274) word format and the G-code table of the Fanuc-style
//! lathe post in the catalog programs.

use camcraft_clcheck::error::Error;
use camcraft_clcheck::guard::{self, Guard};

use super::tool::P2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rapid,
    Feed,
}

/// A straight move of the posted point, in (r, z). `from` is `None` for the
/// first move after the start or a return to the reference point.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    /// 1-based NC line.
    pub line: usize,
    pub kind: Kind,
    pub from: Option<P2>,
    pub to: P2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Op {
    pub name: String,
    /// The CAM operation kind named in the comment, for the report.
    pub kind: String,
    /// The tool called by the T word of the operation (0101 gives 101).
    pub tool: Option<u32>,
    pub moves: Vec<Move>,
    /// Threading moves (G32) were left out of `moves`.
    pub threaded: bool,
}

/// Splits `Name - KIND - G54` into its parts (the name may hold " - ").
fn operation_comment(c: &str) -> Option<(String, String)> {
    let rest = c.trim().strip_prefix("OPERATION:")?.trim();
    let mut parts: Vec<&str> = rest.split(" - ").collect();
    if parts.len() < 3 {
        return None;
    }
    parts.pop(); // the work offset
    let kind = parts.pop()?.trim().to_string();
    Some((parts.join(" - ").trim().to_string(), kind))
}

/// Text before the first `(`-comment, and the comments.
fn split_comments(line: &str) -> (String, Vec<String>) {
    let (mut code, mut notes, mut depth, mut cur) = (String::new(), Vec::new(), 0, String::new());
    for ch in line.chars() {
        match ch {
            '(' => {
                depth += 1;
                if depth > 1 {
                    cur.push(ch);
                }
            }
            ')' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    notes.push(std::mem::take(&mut cur));
                } else {
                    cur.push(ch);
                }
            }
            _ if depth > 0 => cur.push(ch),
            _ => code.push(ch),
        }
    }
    (code, notes)
}

/// The word letters of a block with their numbers.
fn words(code: &str, line: usize) -> Result<Vec<(char, f64)>, String> {
    let mut out = Vec::new();
    let b: Vec<char> = code.chars().filter(|c| !c.is_whitespace()).collect();
    let mut i = 0;
    while i < b.len() {
        let l = b[i].to_ascii_uppercase();
        if !l.is_ascii_alphabetic() {
            return Err(format!("line {line}: unexpected {:?} in the block", b[i]));
        }
        let mut j = i + 1;
        while j < b.len() && (b[j].is_ascii_digit() || matches!(b[j], '.' | '-' | '+')) {
            j += 1;
        }
        let num: String = b[i + 1..j].iter().collect();
        let v: f64 = num
            .parse()
            .map_err(|_| format!("line {line}: word {l} has no number ({num:?})"))?;
        if !v.is_finite() {
            return Err(format!("line {line}: word {l} is not finite"));
        }
        out.push((l, v));
        i = j;
    }
    Ok(out)
}

/// The other G codes of the lathe programs that change no path here, in
/// tenths: plane G18, G21, cancels, work offsets, feed and spindle modes. The
/// case is in mm, so G20 is refused.
const READ: [i64; 18] = [
    180, 210, 400, 500, 540, 550, 560, 570, 580, 590, 610, 640, 690, 800, 960, 970, 980, 990,
];

/// `O1234`, with nothing after it.
fn program_number(code: &str) -> bool {
    let number = code.strip_prefix(['O', 'o']);
    number.is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
}

/// `diameter`: X words are diameters (the lathe posts of the catalog).
pub fn read(text: &str, diameter: bool) -> Result<Vec<Op>, String> {
    match read_until(text, diameter) {
        (ops, None) => Ok(ops),
        (_, Some(refused)) => Err(refused),
    }
}

/// Like [`read`], up to the line that is refused, if there is one, with why
/// that line is: the moves before it can still be checked.
pub fn read_until(text: &str, diameter: bool) -> (Vec<Op>, Option<String>) {
    let mut ops = Vec::new();
    let refused = follow(text, diameter, &mut ops).err();
    (ops, refused)
}

fn follow(text: &str, diameter: bool, ops: &mut Vec<Op>) -> Result<(), String> {
    let mut guard = Guard::lathe();
    // The tip position (X as radius, Z); None after the start or after G28.
    let (mut r, mut z): (Option<f64>, Option<f64>) = (None, None);
    let mut modal: Option<Kind> = None;
    let scale = if diameter { 0.5 } else { 1.0 };
    for (n, raw) in text.lines().enumerate() {
        let line = n + 1;
        let at = |e: Error| format!("line {line}: {e}");
        guard::line_end(raw).map_err(at)?;
        let (code, notes) = split_comments(raw);
        for c in &notes {
            if let Some((name, kind)) = operation_comment(c) {
                ops.push(Op {
                    name,
                    kind,
                    tool: None,
                    moves: Vec::new(),
                    threaded: false,
                });
                // A new operation does not know where the last one ended.
                (r, z, modal) = (None, None, None);
            }
        }
        let code = code.trim();
        if code.is_empty() || code == "%" || program_number(code) {
            continue;
        }
        let w = words(code, line)?;
        if !guard.block(&w).map_err(at)? {
            continue;
        }
        let mut target: (Option<f64>, Option<f64>) = (None, None);
        let (mut home, mut thread) = (false, false);
        for &(l, v) in &w {
            match (l, v) {
                ('G', g) if g == 0.0 || g == 1.0 => {
                    modal = Some(if g == 0.0 { Kind::Rapid } else { Kind::Feed });
                }
                ('G', g) if g == 28.0 || g == 30.0 || g == 53.0 => home = true,
                ('G', g) if g == 32.0 || g == 33.0 => thread = true,
                ('G', g) if (2.0..=3.0).contains(&g) => {
                    return Err(format!("line {line}: arc moves (G{g}) are not supported"));
                }
                ('G', g)
                    if [
                        41.0, 42.0, 70.0, 71.0, 72.0, 73.0, 74.0, 75.0, 76.0, 90.0, 92.0,
                    ]
                    .contains(&g) =>
                {
                    return Err(format!("line {line}: G{g} is not supported"));
                }
                ('G', 91.0) => {
                    return Err(format!(
                        "line {line}: incremental moves (G91) are not supported"
                    ));
                }
                ('U' | 'W', _)
                    if !w
                        .iter()
                        .any(|&(l2, v2)| l2 == 'G' && (v2 == 28.0 || v2 == 30.0)) =>
                {
                    return Err(format!(
                        "line {line}: incremental words U and W are not supported"
                    ));
                }
                ('X', x) => target.0 = Some(x * scale),
                ('Z', zz) => target.1 = Some(zz),
                ('T', t) => {
                    if t < 0.0 || t.fract() != 0.0 || t > f64::from(u32::MAX) {
                        return Err(format!("line {line}: tool word T{t} is not a tool number"));
                    }
                    let op = ops.last_mut().ok_or_else(|| {
                        format!("line {line}: tool word before the first OPERATION comment")
                    })?;
                    // Tool and offset numbers: T0101 is tool 1, offset 1; the
                    // case names the whole word, so keep it whole.
                    op.tool = Some(t as u32);
                }
                ('G', g) if !guard::tenths(g).is_some_and(|t| READ.contains(&t)) => {
                    return Err(at(guard::unread(g)));
                }
                _ => {}
            }
        }
        if w.iter().any(|&(l, v)| l == 'G' && v == 50.0)
            && (target.0.is_some() || target.1.is_some())
        {
            return Err(format!(
                "line {line}: G50 with X or Z presets the position; not supported"
            ));
        }
        // G28 and G30 have words of their own; G53 names a place. A threading
        // move is marked, not followed.
        let moves = target.0.is_some() || target.1.is_some();
        if !(thread && moves) && (!home || w.contains(&('G', 53.0))) {
            guard
                .words(&w, &['X', 'Z'], false, moves && !home)
                .map_err(at)?;
        }
        if home {
            (r, z, modal) = (None, None, None);
            continue;
        }
        if !moves {
            continue;
        }
        let Some(op) = ops.last_mut() else {
            return Err(format!(
                "line {line}: a move before the first OPERATION comment"
            ));
        };
        if thread {
            op.threaded = true;
            (r, z) = (None, None);
            continue;
        }
        let kind =
            modal.ok_or_else(|| format!("line {line}: a move with no G00 or G01 in force"))?;
        let from = match (r, z) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        let to = match (target.0.or(r), target.1.or(z)) {
            (Some(a), Some(b)) => [a, b],
            _ => {
                return Err(format!(
                    "line {line}: a move to an unknown position (one axis not set yet)"
                ));
            }
        };
        if from.is_none() && kind == Kind::Feed {
            return Err(format!(
                "line {line}: a feed move from an unknown position (after the start or after G28)"
            ));
        }
        op.moves.push(Move {
            line,
            kind,
            from,
            to,
        });
        (r, z) = (Some(to[0]), Some(to[1]));
    }
    Ok(())
}

#[cfg(test)]
#[path = "nc_tests.rs"]
mod tests;
