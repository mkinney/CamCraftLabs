//! Reads the moves of a posted multi-axis word-address program (RS-274 /
//! ISO 6983 subset: G0 and G1 with X Y Z and the machine's rotary words,
//! G20/G21, G90/G91, G17-G19, G93/G94, G43.4/G43.5 and `(OPERATION: ...)`
//! comments) as waypoints: the program position and rotary angles after each
//! block, with the state before it when that is known. Source: our own
//! design; the word syntax is RS-274. Arcs and canned cycles are refused by
//! name rather than guessed.

use super::kin::Kinematics;
use crate::error::Error;
use crate::nc::{split_comments, words};

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub xyz: [f64; 3],
    /// Rotary angles in degrees, in the order of `Kinematics::rotary`.
    pub angles: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Waypoint {
    /// NC line (1-based).
    pub line: usize,
    /// The operation named by the last `(OPERATION: name - ...)` comment.
    pub op: String,
    pub rapid: bool,
    pub to: State,
    /// Where the move starts; none after a move to machine home or at the
    /// start of the program (the control picks the way there).
    pub from: Option<State>,
}

pub fn read(text: &str, kin: &Kinematics) -> Result<Vec<Waypoint>, Error> {
    let n = kin.rotary.len();
    let mut st = Reader {
        pos: [None; 3],
        angles: vec![None; n],
        motion: None,
        absolute: true,
        scale: 1.0,
        op: String::new(),
        tcp: true,
        unknown: true,
    };
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let (code, comments) = split_comments(raw);
        for c in &comments {
            if let Some(rest) = c.trim().strip_prefix("OPERATION:") {
                st.op = rest.split(" - ").next().unwrap_or("").trim().to_string();
            }
        }
        let w = words(&code).map_err(|e| Error::Program(format!("line {line}: {e}")))?;
        if let Some(mut p) = st
            .block(&w, kin)
            .map_err(|e| Error::Program(format!("line {line}: {e}")))?
        {
            p.line = line;
            p.op = st.op.clone();
            out.push(p);
        }
    }
    Ok(out)
}

struct Reader {
    pos: [Option<f64>; 3],
    angles: Vec<Option<f64>>,
    motion: Option<u8>,
    absolute: bool,
    scale: f64,
    op: String,
    /// Tool centre point control is on (G43.4/G43.5); G49 and G43 turn it
    /// off. Assumed on at the start, as the machine description states.
    tcp: bool,
    /// The next move has no known start.
    unknown: bool,
}

impl Reader {
    fn block(
        &mut self,
        words: &[(char, f64)],
        kin: &Kinematics,
    ) -> Result<Option<Waypoint>, Error> {
        let mut home = false;
        let mut here = None;
        for &(_, v) in words.iter().filter(|w| w.0 == 'G') {
            match (v * 10.0).round() as i64 {
                g @ (0 | 10) => here = Some((g / 10) as u8),
                20 | 30 => {
                    return Err(Error::Program(
                        "arcs (G2/G3) are not supported by the multi-axis check".into(),
                    ));
                }
                170..=190 | 500 | 501 | 690 | 921 | 930 | 940 | 540..=590 => {}
                // G49 and plain G43 end tool centre point control; G43.4 and
                // G43.5 start it.
                490 | 430 => self.tcp = false,
                434 | 435 => {
                    if !self.tcp {
                        // The tip is not where the program left it.
                        self.unknown = true;
                    }
                    self.tcp = true;
                }
                200 => self.scale = 25.4,
                210 => self.scale = 1.0,
                900 => self.absolute = true,
                910 => self.absolute = false,
                280 | 300 | 530 => home = true,
                800 => self.motion = None,
                730 | 740 | 760 | 810..=890 => {
                    return Err(Error::Program(format!(
                        "canned cycle G{v} is not supported"
                    )));
                }
                680 | 682 | 510 | 511 | 520 | 920 | 922 | 923 => {
                    return Err(Error::Program(format!(
                        "G{v} changes the frame the words are read in and is not supported by the multi-axis check"
                    )));
                }
                _ => {}
            }
        }
        let get = |c: char| words.iter().find(|w| w.0 == c).map(|w| w.1);
        let lin = [get('X'), get('Y'), get('Z')];
        let rot: Vec<Option<f64>> = kin.rotary.iter().map(|r| get(r.letter)).collect();
        let named = lin.iter().chain(rot.iter()).any(Option::is_some);
        if home {
            // A move to machine home: the axes named go to an unknown place.
            for (p, a) in self.pos.iter_mut().zip(lin) {
                if a.is_some() {
                    *p = None;
                }
            }
            for (p, a) in self.angles.iter_mut().zip(&rot) {
                if a.is_some() {
                    *p = None;
                }
            }
            if here.is_some() {
                self.motion = here;
            }
            self.unknown |= named;
            return Ok(None);
        }
        if here.is_some() {
            self.motion = here;
        }
        if !named {
            return Ok(None);
        }
        if !self.tcp && kin.rtcp {
            if lin.iter().any(Option::is_some) {
                return Err(Error::Program(
                    "a move naming X, Y or Z while tool centre point control is off (after G49) is not supported by the multi-axis check"
                        .into(),
                ));
            }
            // A rotary-only move with control off moves the tip: the angles
            // are kept and the next start is unknown.
            for (a, w) in self.angles.iter_mut().zip(&rot) {
                *a = Self::apply(*w, *a, self.absolute, 1.0);
            }
            self.unknown = true;
            return Ok(None);
        }
        let motion = self
            .motion
            .ok_or_else(|| Error::Program("axis words without a motion mode".into()))?;
        let before = self.state();
        let from = if self.unknown { None } else { before };
        for (p, w) in self.pos.iter_mut().zip(lin) {
            *p = Self::apply(w, *p, self.absolute, self.scale);
        }
        for (a, w) in self.angles.iter_mut().zip(&rot) {
            *a = Self::apply(*w, *a, self.absolute, 1.0);
        }
        let Some(to) = self.state() else {
            // A rapid may leave an axis unstated at the start; a feed may not.
            if motion == 0 {
                self.unknown = true;
                return Ok(None);
            }
            return Err(Error::Program(
                "a feed move to a position that is not known (after G28/G53 or at the start)"
                    .into(),
            ));
        };
        if motion == 1 && from.is_none() {
            return Err(Error::Program(
                "feed move from an unknown position (after G28/G53 or at the start)".into(),
            ));
        }
        self.unknown = false;
        Ok(Some(Waypoint {
            line: 0,
            op: String::new(),
            rapid: motion == 0,
            to,
            from,
        }))
    }

    fn apply(word: Option<f64>, old: Option<f64>, absolute: bool, scale: f64) -> Option<f64> {
        match (word, old, absolute) {
            (Some(w), _, true) => Some(w * scale),
            (Some(w), Some(o), false) => Some(o + w * scale),
            (Some(_), None, false) => None,
            (None, o, _) => o,
        }
    }

    /// The current state when every axis is known.
    fn state(&self) -> Option<State> {
        Some(State {
            xyz: [self.pos[0]?, self.pos[1]?, self.pos[2]?],
            angles: self.angles.iter().copied().collect::<Option<Vec<f64>>>()?,
        })
    }
}

#[cfg(test)]
#[path = "program_tests.rs"]
mod tests;
