//! One answer and one step at a time (CamCraftLabs#1386), for both plugins: the answer to "can it
//! be made?" from the kinds of problems, the order of the steps, and the rows of the answer and of
//! the step. A plugin gives its own texts and its own pairs of rules that make each other worse.
//! Provenance: our own rules of order and layout.

use crate::Cell;
use crate::rows::{WIDTH, cell_row, row, wrap};

/// The most characters of an indented row: SolidCraft's indent takes about two.
pub const INDENTED: usize = WIDTH - 2;

/// The one answer on top of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing to fix and nothing to consider.
    Ready,
    /// It can be made; something costs time or tools.
    Costly,
    /// At least one problem stops it.
    NotYet,
}

/// The answer for the number of kinds of problems (rules, not places) that must be fixed and that
/// are to be considered.
pub fn answer(to_fix: usize, to_consider: usize) -> Answer {
    match (to_fix, to_consider) {
        (0, 0) => Answer::Ready,
        (0, _) => Answer::Costly,
        _ => Answer::NotYet,
    }
}

/// What the order of the steps needs to know of one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rank<'a> {
    pub rule: &'a str,
    /// It stops the part from being made.
    pub to_fix: bool,
    /// A button can fix it.
    pub button: bool,
    /// What it costs in the score.
    pub points: f64,
}

/// The order of the steps, as indexes of `steps`. A pair `(first, then)` of `pairs` says that the
/// fix of `first` can make `then` worse, or undo it, so `then` comes after it: that wins over all
/// else. After that: what must be fixed, what a button can fix, the most points, the given order.
/// Pairs that go round in a circle do not stop it: the best step that is left comes next.
pub fn order(steps: &[Rank], pairs: &[(&str, &str)]) -> Vec<usize> {
    let mut left: Vec<usize> = (0..steps.len()).collect();
    left.sort_by(|&a, &b| {
        let (a, b) = (&steps[a], &steps[b]);
        (b.to_fix, b.button)
            .cmp(&(a.to_fix, a.button))
            .then(b.points.total_cmp(&a.points))
    });
    let mut out = Vec::with_capacity(steps.len());
    while !left.is_empty() {
        let waits = |i: usize| {
            pairs.iter().any(|(first, then)| {
                steps[i].rule == *then && left.iter().any(|&j| j != i && steps[j].rule == *first)
            })
        };
        let next = left.iter().position(|&i| !waits(i)).unwrap_or(0);
        out.push(left.remove(next));
    }
    out
}

/// The step before the one at `at` whose fix can change it, by the same `pairs` as [`order`]: the
/// last such one, as an index of `rules`. That step is to be done first.
pub fn waits_for(rules: &[&str], at: usize, pairs: &[(&str, &str)]) -> Option<usize> {
    let then = rules.get(at)?;
    let mut earlier = rules.get(..at)?.iter();
    earlier.rposition(|first| pairs.contains(&(*first, *then)))
}

/// The cells of the answer and the counts, the first two rows of the summary table.
pub fn answer_rows(answer: &str, counts: &str) -> Vec<(String, Cell)> {
    [answer, counts]
        .iter()
        .enumerate()
        .flat_map(|(i, t)| row("summary", &i.to_string(), t))
        .collect()
}

/// The cells of the step table `bind`: `lines` are (indented, sentence); a sentence longer than
/// the panel's width goes on in the next row, so none is cut.
pub fn step_rows(bind: &str, lines: &[(bool, String)]) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    let mut k = 0;
    for (indented, text) in lines {
        for line in wrap(text, if *indented { INDENTED } else { WIDTH }) {
            out.extend(cell_row(bind, k, &format!("{bind}{k}"), &line));
            out.push((
                format!("/{bind}/{k}/indent"),
                Cell::Integer(i64::from(*indented)),
            ));
            k += 1;
        }
    }
    out
}
