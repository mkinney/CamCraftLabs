//! What the program readers of the check refuse, by its line, because they do
//! not follow it: a word, a code or a line end that they would otherwise pass
//! over in silence, so that the check reports on another path than the
//! control takes. Only what is on a list here is read. Source: our own
//! design; the words are those of RS-274 / ISO 6983.

use crate::error::Error;

/// M codes that move no axis of the program and call no other program: stop
/// and end, spindle, tool change, coolant, the brake of a rotary axis (M10,
/// M11: Haas mill manual 96-8210, PDF p. 296) and coolant through the spindle
/// (M88, p. 483). Its end, M89, is not here: it is a modal cycle call on
/// Heidenhain controls (`data/ncfacts/heidenhain-tnc640.jsonl`).
const M_CODES: [i64; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 19, 30, 88];

/// The same for a lathe alone: low and high gear (Haas lathe manual 96-8910,
/// PDF p. 473) and the end of high-pressure coolant (p. 476). On a mill M41
/// and M42 can be a mirror image (`data/ncfacts/gsk-218m.jsonl`).
const LATHE_M_CODES: [i64; 3] = [41, 42, 89];

/// The guard of one program: it knows the work offset of the job.
#[derive(Debug, Clone, Default)]
pub struct Guard {
    /// The program is for a lathe.
    lathe: bool,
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

/// Refuses a line that holds a carriage return with no line feed: some
/// controls end the block there, and a reader of lines does not.
pub fn line_end(line: &str) -> Result<(), Error> {
    if line.trim_end_matches('\r').contains('\r') {
        return Err(Error::Program(
            "a carriage return with no line feed: where the block ends is not known".into(),
        ));
    }
    Ok(())
}

fn value(words: &[(char, f64)], letter: char) -> Option<f64> {
    words.iter().find(|w| w.0 == letter).map(|w| w.1)
}

impl Guard {
    /// The guard of a turning program.
    pub fn lathe() -> Self {
        Self {
            lathe: true,
            ..Self::default()
        }
    }

    /// Checks one block before the reader applies it. Returns `false` for a
    /// block that is nothing but a dwell (G4: its X, U or P is a time, not a
    /// place) or a smoothness level (G187).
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
            let known = |m: i64| M_CODES.contains(&m) || (self.lathe && LATHE_M_CODES.contains(&m));
            if !tenths(v).is_some_and(|t| t % 10 == 0 && known(t / 10)) {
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
        if codes.contains(&1870) {
            // Haas: a smoothness level, P1 to P3 (96-8210, PDF p. 447). With
            // other words it can be a thread milling or threading cycle, which
            // needs an axis and a feed (Mitsubishi M800, PDF p. 484).
            let level = |w: &(char, f64)| match w.0 {
                'P' => [1.0, 2.0, 3.0].contains(&w.1),
                l => matches!(l, 'G' | 'N'),
            };
            if codes.len() > 1 || !words.iter().all(level) {
                return refuse("G187 with more than P1, P2 or P3 is not supported".into());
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

    /// Checks the words of a block. A letter that the reader does not use can
    /// be another path (a corner radius, a chamfer, an incremental axis, an
    /// axis that the case does not have), also when it is the only one in the
    /// block. `axes` are the axis letters of the reader, `arc` tells that an
    /// arc is in force, `moves` that the block moves the tool.
    pub fn words(
        &mut self,
        words: &[(char, f64)],
        axes: &[char],
        arc: bool,
        moves: bool,
    ) -> Result<(), Error> {
        self.moved |= moves;
        let code = |letter: char, of: &dyn Fn(i64) -> bool| {
            let mut codes = words.iter().filter(|w| w.0 == letter);
            codes.any(|w| tenths(w.1).is_some_and(of))
        };
        let offset = code('G', &|t| (540..=593).contains(&t));
        // The tolerances of G64 (LinuxCNC p. 955) and the angle of a spindle
        // stop (Haas mill manual 96-8210, PDF p. 473; LinuxCNC p. 980).
        let blend = code('G', &|t| t == 640);
        let orient = !moves && code('M', &|t| t == 190);
        for &(l, _) in words {
            let known = match l {
                'G' | 'M' | 'N' | 'O' | 'F' | 'S' | 'T' | 'H' | 'D' => true,
                'I' | 'J' => arc,
                'R' => arc || orient,
                'P' => offset || blend || orient,
                'Q' => blend || orient,
                _ => false,
            };
            if !known && !axes.contains(&l) {
                return Err(Error::Program(format!(
                    "the word {l} is not supported here: the check does not follow what it does"
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
