//! Independent read-back: compares the moves a program commands (read by our
//! own small RS-274 state machine) with the canonical moves that an external
//! interpreter printed for the same file, and sorts the interpreter's errors
//! into known dialect noise (a TOML list) and the rest.

use serde::Deserialize;

use crate::canon::{CanonKind, CanonMove, CanonRun};
use crate::state::{Modal, MoveKind, Step};
use crate::token::{parse_code, tokenize};

/// Known differences between the external interpreter's dialect and the control's.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseList {
    #[serde(default, rename = "noise")]
    pub items: Vec<Noise>,
}

/// One known difference. An interpreter error is noise when its message starts
/// with `message` and its block either holds the code `code` (an exact G or M
/// code: `G31` does not match `G31.1` or `G310`) or starts with `block_start`.
/// rs274 prints messages, not error numbers, so a message prefix is the most
/// exact key it offers.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Noise {
    pub id: String,
    pub message: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub block_start: Option<String>,
    /// `dialect` (the interpreter reads another dialect) or `harness` (our setup).
    pub class: String,
    pub reason: String,
}

impl NoiseList {
    /// Reads a noise file. Each entry needs a non-empty message and exactly one
    /// of `code` and `block_start`, so that no entry matches every block.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let list: NoiseList = toml::from_str(text).map_err(|e| format!("noise file: {e}"))?;
        for n in &list.items {
            if n.message.trim().is_empty() {
                return Err(format!("noise {}: empty message", n.id));
            }
            match (&n.code, &n.block_start) {
                (Some(c), None) => parse_code(c)
                    .map(|_| ())
                    .map_err(|e| format!("noise {}: {e}", n.id))?,
                (None, Some(b)) if !b.trim().is_empty() => {}
                _ => {
                    return Err(format!(
                        "noise {}: give exactly one of `code` and a non-empty `block_start`",
                        n.id
                    ));
                }
            }
        }
        Ok(list)
    }

    fn classify(&self, message: &str, block: &str) -> Option<&Noise> {
        let message = message.trim_start();
        let block = block.trim_start();
        let parsed = tokenize(block);
        self.items.iter().find(|n| {
            message.starts_with(&n.message)
                && match (&n.code, &n.block_start) {
                    (Some(c), _) => {
                        parse_code(c).is_ok_and(|c| parsed.first().is_some_and(|b| b.has_code(c)))
                    }
                    (None, Some(b)) => block.starts_with(b.as_str()),
                    (None, None) => false,
                }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    /// The interpreter reported an error.
    InterpreterError,
    /// No interpreter move matches a commanded move.
    Missing,
    /// A move matched by end point differs in feed, arc centre or direction.
    Mismatch,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub line: Option<usize>,
    pub kind: IssueKind,
    pub message: String,
    /// The noise entry that explains it, if any.
    pub noise: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub expected: usize,
    pub matched: usize,
    pub canon_moves: usize,
    pub issues: Vec<Issue>,
}

/// How far ahead (in interpreter moves) a commanded move is searched for.
const WINDOW: usize = 64;

/// How far ahead for an interpreter that cuts arcs into many small blocks
/// (Grbl turns an arc into line segments within its chord tolerance).
pub const WINDOW_SEGMENTED: usize = 4096;

/// Compares a program with an interpreter run.
pub fn compare(nc: &str, run: &CanonRun, noise: &NoiseList, tol: f64) -> Report {
    compare_with(nc, run, noise, tol, WINDOW)
}

/// [`compare`] with the search window in interpreter moves. A move whose end
/// equals its start is not expected when the interpreter prints no move kind
/// (Grbl plans no block for a move of zero length).
pub fn compare_with(
    nc: &str,
    run: &CanonRun,
    noise: &NoiseList,
    tol: f64,
    window: usize,
) -> Report {
    let positions_only = run.moves.iter().all(|m| m.kind == CanonKind::Unknown);
    let blocks = tokenize(nc);
    let mut modal = Modal::default();
    let steps: Vec<Step> = blocks.iter().filter_map(|b| modal.apply(b)).collect();
    let mut rep = Report {
        canon_moves: run.moves.len(),
        ..Report::default()
    };
    let mut j = 0;
    for s in &steps {
        if s.kind == MoveKind::Probe || s.end[..3].iter().all(Option::is_none) {
            continue;
        }
        if positions_only && no_travel(s) {
            continue;
        }
        rep.expected += 1;
        // A position-only run holds a row only where the position changed. A
        // move to the place the last matched row already reached has no row
        // of its own (the program's start position is not known to us): it
        // matches without using up a row.
        if positions_only && j > 0 && same_end(s, &run.moves[j - 1], tol) {
            rep.matched += 1;
            continue;
        }
        let end = (j + window).min(run.moves.len());
        let hit = (j..end)
            .find(|&k| kind_ok(s.kind, run.moves[k].kind) && same_end(s, &run.moves[k], tol));
        match hit {
            Some(k) => {
                rep.matched += 1;
                for m in mismatches(s, &run.moves[k], tol) {
                    rep.issues.push(Issue {
                        line: Some(s.line),
                        kind: IssueKind::Mismatch,
                        message: m,
                        noise: None,
                    });
                }
                j = k + 1;
            }
            None => rep.issues.push(Issue {
                line: Some(s.line),
                kind: IssueKind::Missing,
                message: format!("no interpreter move ends at {}", show_pos(&s.end)),
                noise: None,
            }),
        }
    }
    let lines: Vec<&str> = nc.lines().collect();
    let mut from = 0;
    for e in &run.errors {
        let line = (from..lines.len()).find(|&i| lines[i].trim() == e.block);
        if let Some(i) = line {
            from = i + 1;
        }
        rep.issues.push(Issue {
            line: line.map(|i| i + 1),
            kind: IssueKind::InterpreterError,
            message: format!("{} [{}]", e.message, e.block),
            noise: noise.classify(&e.message, &e.block).map(|n| n.id.clone()),
        });
    }
    mark_follow_on(&mut rep.issues);
    rep
}

/// A move missing on a line where the interpreter reported an error is a
/// follow-on of that error: it takes the error's noise class.
fn mark_follow_on(issues: &mut [Issue]) {
    let errors: Vec<(Option<usize>, Option<String>)> = issues
        .iter()
        .filter(|i| i.kind == IssueKind::InterpreterError && i.line.is_some())
        .map(|i| (i.line, i.noise.clone()))
        .collect();
    for i in issues.iter_mut().filter(|i| i.kind == IssueKind::Missing) {
        if let Some((_, n)) = errors.iter().find(|(l, _)| *l == i.line) {
            i.noise.clone_from(n);
            i.message
                .push_str(" (follows the interpreter error on this line)");
        }
    }
}

/// Every axis the move names is already at the commanded value.
fn no_travel(s: &Step) -> bool {
    !matches!(s.kind, MoveKind::Arc { .. })
        && s.end[..3]
            .iter()
            .zip(&s.start[..3])
            .all(|(e, b)| e.is_none_or(|e| b.is_some_and(|b| (e - b).abs() < 1e-9)))
}

fn kind_ok(k: MoveKind, c: CanonKind) -> bool {
    c == CanonKind::Unknown
        || matches!(
            (k, c),
            (MoveKind::Rapid, CanonKind::Traverse)
                | (MoveKind::Feed, CanonKind::Feed)
                | (MoveKind::Arc { .. }, CanonKind::Arc)
                | (MoveKind::Cycle, CanonKind::Feed)
        )
}

fn same_end(s: &Step, c: &CanonMove, tol: f64) -> bool {
    s.end
        .iter()
        .zip(c.end.iter())
        .all(|(e, c)| e.is_none_or(|e| (e - c).abs() <= tol))
}

fn mismatches(s: &Step, c: &CanonMove, tol: f64) -> Vec<String> {
    let mut out = Vec::new();
    if c.kind == CanonKind::Unknown {
        return out;
    }
    if matches!(
        s.kind,
        MoveKind::Feed | MoveKind::Arc { .. } | MoveKind::Cycle
    ) && !s.inverse_time
        && let Some(f) = s.feed
        && (f - c.feed).abs() > 1e-6 * f.abs().max(1.0)
    {
        out.push(format!("feed: program F{f}, interpreter {}", c.feed));
    }
    if let (MoveKind::Arc { cw }, Some((center, ccw))) = (s.kind, c.arc) {
        if cw == ccw {
            let d = if cw { "G02 (CW)" } else { "G03 (CCW)" };
            out.push(format!(
                "arc direction: program {d}, interpreter the other way"
            ));
        }
        if let Some(pc) = s.center {
            let (a, b) = s.plane_axes();
            let off = [a, b]
                .iter()
                .any(|&i| pc[i].is_some_and(|p| (p - center[i]).abs() > tol));
            if off {
                out.push(format!(
                    "arc centre: program {}, interpreter ({:.4}, {:.4}, {:.4})",
                    show_pos3(&pc),
                    center[0],
                    center[1],
                    center[2]
                ));
            }
        }
    }
    out
}

fn show_pos(p: &[Option<f64>; 6]) -> String {
    show_pos3(&[p[0], p[1], p[2]])
}

fn show_pos3(p: &[Option<f64>; 3]) -> String {
    let v: Vec<String> = p
        .iter()
        .map(|v| v.map_or("?".to_string(), |v| format!("{v:.4}")))
        .collect();
    format!("({})", v.join(", "))
}

#[cfg(test)]
#[path = "readback_tests.rs"]
mod tests;
