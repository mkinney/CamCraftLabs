//! What the program readers of the check refuse, by its line, because they do
//! not follow it: a word, a code or a line end that they would otherwise pass
//! over in silence, so that the check reports on another path than the
//! control takes. Only what is on a list here is read. Source: our own
//! design; the words are those of RS-274 / ISO 6983.

use crate::error::Error;

/// M codes that move no axis of the program and call no other program: stop
/// and end, spindle, tool change, coolant.
const M_CODES: [i64; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 19, 30];

/// The guard of one program: it knows the work offset of the job.
#[derive(Debug, Clone, Default)]
pub struct Guard {
    /// The work offset that the program selected first: the G code in tenths
    /// and the P word of a code that takes one.
    offset: Option<(i64, Option<i64>)>,
    /// The program moved before it selected a work offset.
    moved: bool,
}

/// The number of a G or M code in tenths (G43.4 is 434); none when it has more
/// digits than any code that the readers know.
pub fn tenths(v: f64) -> Option<i64> {
    let t = (v * 10.0).round();
    ((v * 10.0 - t).abs() < 1e-6).then_some(t as i64)
}

/// Refuses a G code that a reader does not know.
pub fn unread(v: f64) -> Error {
    Error::Program(format!(
        "G{v} is not supported: the check does not follow what it does"
    ))
}

/// Refuses a program with a carriage return that has no line feed: some
/// controls end the block there, and a reader of lines does not.
pub fn line_ends(text: &str) -> Result<(), Error> {
    let lone = |l: &str| l.trim_end_matches('\r').contains('\r');
    match text.split('\n').position(lone) {
        Some(n) => Err(Error::Program(format!(
            "line {}: a carriage return with no line feed: where the block ends is not known",
            n + 1
        ))),
        None => Ok(()),
    }
}

fn value(words: &[(char, f64)], letter: char) -> Option<f64> {
    words.iter().find(|w| w.0 == letter).map(|w| w.1)
}

impl Guard {
    /// Checks one block before the reader applies it. Returns `false` for a
    /// block that is a dwell (G4) only: its X, U or P is a time, not a place.
    pub fn block(&mut self, words: &[(char, f64)]) -> Result<bool, Error> {
        let refuse = |what: String| Err(Error::Program(what));
        for (i, (l, _)) in words.iter().enumerate() {
            if !matches!(l, 'G' | 'M') && words[..i].iter().any(|w| w.0 == *l) {
                return refuse(format!(
                    "the word {l} is given twice: which one the control takes is not known"
                ));
            }
        }
        for &(_, v) in words.iter().filter(|w| w.0 == 'M') {
            if !tenths(v).is_some_and(|t| t % 10 == 0 && M_CODES.contains(&(t / 10))) {
                return refuse(format!(
                    "M{v} is not supported: the check does not follow what it does"
                ));
            }
        }
        let codes: Vec<i64> = words
            .iter()
            .filter(|w| w.0 == 'G')
            .map(|w| tenths(w.1).ok_or_else(|| unread(w.1)))
            .collect::<Result<_, _>>()?;
        if codes.contains(&40) {
            let time = |l: char| matches!(l, 'G' | 'M' | 'N' | 'X' | 'U' | 'P' | 'F' | 'S');
            if codes.len() > 1 || !words.iter().all(|w| time(w.0)) {
                return refuse("a dwell (G4) with other codes or words is not supported".into());
            }
            return Ok(false);
        }
        for &c in codes.iter().filter(|c| (540..=593).contains(*c)) {
            let to = (c, value(words, 'P').and_then(tenths));
            if self.offset.is_some_and(|o| o != to) || (self.offset.is_none() && self.moved) {
                return refuse(format!(
                    "a change of the work offset (G{}) is not supported: the check knows one only",
                    c as f64 / 10.0
                ));
            }
            self.offset = Some(to);
        }
        Ok(true)
    }

    /// Checks the words of a block that moves the tool: a letter that the
    /// reader does not use there can be another path (a corner radius, a
    /// chamfer, an incremental axis). `axes` are the axis letters of the
    /// reader, `arc` tells that the move is an arc.
    pub fn move_words(
        &mut self,
        words: &[(char, f64)],
        axes: &[char],
        arc: bool,
    ) -> Result<(), Error> {
        self.moved = true;
        // The P of a work offset or of G64 in the same block.
        let takes_p = |t: i64| (540..=593).contains(&t) || t == 640;
        let mut codes = words.iter().filter(|w| w.0 == 'G');
        let p = codes.any(|w| tenths(w.1).is_some_and(takes_p));
        for &(l, _) in words {
            let known = match l {
                'G' | 'M' | 'N' | 'O' | 'F' | 'S' | 'T' | 'H' | 'D' => true,
                'I' | 'J' | 'R' => arc,
                'P' => p,
                _ => false,
            };
            if !known && !axes.contains(&l) {
                return Err(Error::Program(format!(
                    "the word {l} in a move is not supported: the check does not follow what it does"
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
