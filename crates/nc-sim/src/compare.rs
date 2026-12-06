//! Comparison of the simulator's path with the canonical moves of the external reader
//! (LinuxCNC `rs274`, run as a separate program). Provenance: our own comparison;
//! the reader's output format is read by `nc_lint::canon`.

use nc_lint::canon::{CanonKind, CanonMove, CanonRun};

use crate::issue::{Move, MoveKind, Outcome, Run};

/// Tolerance in program units: the reader prints four decimals.
pub const TOL: f64 = 2e-4;

/// How the simulator and the reader agree on one program.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// Same outcome and same path.
    Agree { moves: usize },
    /// The simulator accepts and the reader refuses, or the other way round.
    Outcome { sim: &'static str, reader: String },
    /// Both accept, the paths differ (first differences, `line: text`).
    Path(Vec<String>),
    /// The simulator does not claim anything for this program.
    Skipped(String),
}

fn kind_of(k: MoveKind) -> CanonKind {
    match k {
        MoveKind::Traverse => CanonKind::Traverse,
        MoveKind::Feed => CanonKind::Feed,
        MoveKind::Arc => CanonKind::Arc,
        MoveKind::Probe => CanonKind::Probe,
    }
}

fn differs(a: &Move, c: &CanonMove) -> Option<String> {
    if kind_of(a.kind) != c.kind {
        return Some(format!("{:?} against {:?}", a.kind, c.kind));
    }
    for (i, axis) in "XYZABC".chars().enumerate() {
        if (a.end[i] - c.end[i]).abs() > TOL {
            return Some(format!("{axis} {} against {}", a.end[i], c.end[i]));
        }
    }
    let feeds = matches!(a.kind, MoveKind::Feed | MoveKind::Arc) && !a.inverse_time;
    if feeds && (a.feed - c.feed).abs() > TOL {
        return Some(format!("feed {} against {}", a.feed, c.feed));
    }
    if let (Some((ac, accw)), Some((cc, cccw))) = (a.arc, c.arc) {
        if accw != cccw {
            return Some(format!("arc direction ccw={accw} against ccw={cccw}"));
        }
        for i in 0..3 {
            if (ac[i] - cc[i]).abs() > TOL {
                return Some(format!("arc centre {} against {}", ac[i], cc[i]));
            }
        }
    }
    None
}

/// Compares a simulator run with a reader run.
pub fn compare(sim: &Run, reader: &CanonRun) -> Verdict {
    match sim.outcome {
        Outcome::NotSimulated => {
            let why = sim
                .not_simulated
                .as_ref()
                .map_or(String::new(), |(l, r)| format!("line {l}: {r}"));
            return Verdict::Skipped(why);
        }
        Outcome::Refused => {
            return if reader.errors.is_empty() {
                Verdict::Outcome {
                    sim: "refused",
                    reader: "accepted".to_string(),
                }
            } else {
                Verdict::Agree { moves: 0 }
            };
        }
        Outcome::Accepted => {}
    }
    if let Some(e) = reader.errors.first() {
        return Verdict::Outcome {
            sim: "accepted",
            reader: format!("refused: {} ({})", e.message, e.block),
        };
    }
    let mut diffs = Vec::new();
    for (i, (a, c)) in sim.moves.iter().zip(&reader.moves).enumerate() {
        if let Some(d) = differs(a, c) {
            diffs.push(format!("move {} (line {}): {d}", i + 1, a.line));
            if diffs.len() >= 5 {
                break;
            }
        }
    }
    if sim.moves.len() != reader.moves.len() {
        diffs.push(format!(
            "{} moves against {}",
            sim.moves.len(),
            reader.moves.len()
        ));
    }
    if diffs.is_empty() {
        Verdict::Agree {
            moves: sim.moves.len(),
        }
    } else {
        Verdict::Path(diffs)
    }
}
