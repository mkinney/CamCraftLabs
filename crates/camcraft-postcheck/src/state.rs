//! Modal state of a milling control while it reads a program: units, plane, distance and
//! arc-centre modes, feed mode, offsets, compensation, tool, spindle, coolant, canned-cycle words
//! and position. Modal groups and their meaning from RS-274/NGC (NIST IR 6556) and ISO 6983.

use camcraft_nclint::token::{Block, Code};

/// Program units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    Inch,
    Mm,
}

/// Active plane: the two in-plane axes and the centre letters of each, as indices into XYZ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
    Xy,
    Zx,
    Yz,
}

impl Plane {
    /// In-plane axes (first, second), counter-clockwise as seen from the positive normal.
    pub fn axes(self) -> (usize, usize) {
        match self {
            Plane::Xy => (0, 1),
            Plane::Zx => (2, 0),
            Plane::Yz => (1, 2),
        }
    }
}

/// Centre-offset letters by axis index.
pub const CENTRE: [char; 3] = ['I', 'J', 'K'];
/// Axis letters by index.
pub const AXES: [char; 3] = ['X', 'Y', 'Z'];

/// `G` code with number `n` (G43.4 is `g(434)`).
pub const fn g(n: i64) -> Code {
    ('G', n)
}
/// `M` code with number `n`, written as ten times the number.
pub const fn m(n: i64) -> Code {
    ('M', n)
}

/// Whether `c` is a drilling, boring or tapping cycle of G73 and G81 to G89.
pub fn is_cycle(c: Code) -> bool {
    let drill = c.0 == 'G' && (810..=890).contains(&c.1) && c.1 % 10 == 0;
    c == g(730) || drill
}

/// Whether `c` sets the motion mode (group 1 of RS-274/NGC).
pub fn is_motion(c: Code) -> bool {
    c.0 == 'G' && (matches!(c.1, 0 | 10 | 20 | 30 | 800 | 382..=385 | 740 | 760) || is_cycle(c))
}

/// Codes whose axis words are not a move of the active motion mode.
fn uses_axis_words(c: Code) -> bool {
    c.0 == 'G' && matches!(c.1, 100 | 280 | 300 | 520 | 920)
}

/// The words kept through a run of one canned cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CycleWords {
    pub z: Option<f64>,
    pub r: Option<f64>,
    pub q: Option<f64>,
    pub p: Option<f64>,
}

/// The modal state.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub units: Option<Units>,
    pub plane: Option<Plane>,
    pub absolute: Option<bool>,
    pub offset_set: bool,
    pub arc_absolute: bool,
    pub motion: Option<Code>,
    pub comp: bool,
    pub length_comp: bool,
    pub inverse_time: bool,
    pub css: bool,
    /// A G93/G94 switch happened and no F has followed it.
    pub feed_switched: bool,
    pub feed: Option<f64>,
    pub tool_selected: Option<i64>,
    /// The tool changed (M6) and no G43 has followed.
    pub length_pending: bool,
    pub spindle_on: bool,
    pub coolant_on: bool,
    pub pos: [Option<f64>; 3],
    pub cycle: CycleWords,
    pub motion_seen: bool,
}

/// What a block does besides the motion of the active mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effects {
    /// The block has M6.
    pub tool_change: bool,
    /// The block has a code that uses its axis words itself (G10, G28, G30, G52, G92).
    pub axis_user: Option<Code>,
    /// The block moves in machine coordinates (G53).
    pub machine: bool,
    /// The block has a motion code.
    pub motion_code: Option<Code>,
    /// The block has a feed word.
    pub has_f: bool,
    /// The block ends the program (M2, M30).
    pub end: bool,
    /// The block is a one-shot skip (probe) move, G31 (ISO 6983 skip function).
    pub skip: bool,
}

/// The value of the first word with this letter.
pub fn value(block: &Block, letter: char) -> Option<f64> {
    block.word(letter).and_then(|w| w.value)
}

/// The block has an X, Y or Z word.
pub fn has_axis(block: &Block) -> bool {
    AXES.iter().any(|a| block.has(*a))
}

impl State {
    /// A state that starts in the arc-centre mode of the control.
    pub fn new(arc_absolute: bool) -> Self {
        Self {
            arc_absolute,
            ..Self::default()
        }
    }

    /// Applies every code of the block except the motion itself, in the order of execution of
    /// RS-274/NGC (feed mode, F, S, T, M6, spindle, coolant, plane, units, compensation,
    /// offsets, distance modes). Returns what the motion step needs to know.
    pub fn apply_modes(&mut self, block: &Block) -> Effects {
        let mut fx = Effects::default();
        let codes: Vec<Code> = block.words.iter().filter_map(|w| w.code()).collect();
        let gs = codes.iter().filter(|c| c.0 == 'G');
        let ms = codes.iter().filter(|c| c.0 == 'M');
        for &c in gs.clone() {
            match c.1 {
                930 if !self.inverse_time => {
                    self.inverse_time = true;
                    self.feed_switched = true;
                }
                940 if self.inverse_time => {
                    self.inverse_time = false;
                    self.feed_switched = true;
                }
                960 => self.css = true,
                970 => self.css = false,
                _ => {}
            }
        }
        if let Some(f) = value(block, 'F') {
            self.feed = Some(f);
            self.feed_switched = false;
            fx.has_f = true;
        }
        if let Some(t) = value(block, 'T') {
            self.tool_selected = Some(t.round() as i64);
        }
        for &c in ms.clone() {
            match c.1 {
                60 => fx.tool_change = true,
                30 | 40 => self.spindle_on = true,
                50 => self.spindle_on = false,
                70 | 80 => self.coolant_on = true,
                90 => self.coolant_on = false,
                20 | 300 => fx.end = true,
                _ => {}
            }
        }
        if fx.tool_change {
            self.length_pending = true;
        }
        for &c in gs {
            match c.1 {
                170 => self.plane = Some(Plane::Xy),
                180 => self.plane = Some(Plane::Zx),
                190 => self.plane = Some(Plane::Yz),
                200 => self.set_units(Units::Inch),
                210 => self.set_units(Units::Mm),
                400 => self.comp = false,
                410 | 411 | 420 | 421 => self.comp = true,
                430 | 431 | 434 => {
                    self.length_comp = true;
                    self.length_pending = false;
                }
                490 => self.length_comp = false,
                540..=593 => self.offset_set = true,
                900 => self.absolute = Some(true),
                910 => self.absolute = Some(false),
                901 => self.arc_absolute = true,
                911 => self.arc_absolute = false,
                530 => fx.machine = true,
                310 => fx.skip = true,
                _ if uses_axis_words(c) => fx.axis_user = Some(c),
                _ if is_motion(c) => fx.motion_code = Some(c),
                _ => {}
            }
        }
        fx
    }

    /// Resets at program end (M2/M30): comp off, spindle and coolant off (RS-274/NGC 3.6.1).
    pub fn end_program(&mut self) {
        self.comp = false;
        self.spindle_on = false;
        self.coolant_on = false;
        self.motion = None;
    }

    fn set_units(&mut self, u: Units) {
        let factor = match (self.units, u) {
            (Some(Units::Inch), Units::Mm) => 25.4,
            (Some(Units::Mm), Units::Inch) => 1.0 / 25.4,
            _ => 1.0,
        };
        for p in self.pos.iter_mut().flatten() {
            *p *= factor;
        }
        self.units = Some(u);
    }

    /// The end point of a move with the block's axis words; `None` for an axis whose start is
    /// unknown and that the block does not give in absolute mode.
    pub fn target(&self, block: &Block) -> [Option<f64>; 3] {
        let mut out = self.pos;
        let incremental = self.absolute == Some(false);
        for (i, a) in AXES.iter().enumerate() {
            if let Some(v) = value(block, *a) {
                out[i] = if incremental {
                    self.pos[i].map(|p| p + v)
                } else {
                    Some(v)
                };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use camcraft_nclint::token::tokenize;

    fn block(s: &str) -> Block {
        tokenize(s).remove(0)
    }

    #[test]
    fn cycles_and_motion_codes() {
        assert!(is_cycle(g(830)) && is_cycle(g(730)) && is_cycle(g(890)));
        assert!(!is_cycle(g(800)) && !is_cycle(g(835)) && !is_cycle(('M', 830)));
        assert!(is_motion(g(0)) && is_motion(g(383)) && is_motion(g(810)));
        assert!(!is_motion(g(170)));
    }

    #[test]
    fn modes_tool_and_units() {
        let mut s = State::new(false);
        s.pos = [Some(1.0), None, Some(2.0)];
        let fx = s.apply_modes(&block("G20 G17 G90 G54 T5 M6 S1000 M3 M8 F10"));
        assert!(fx.tool_change && fx.has_f);
        assert_eq!(s.tool_selected, Some(5));
        assert!(s.spindle_on && s.coolant_on && s.offset_set && s.length_pending);
        s.apply_modes(&block("G21"));
        assert_eq!(s.pos[0], Some(25.4));
        s.apply_modes(&block("G43 H5"));
        assert!(!s.length_pending);
        s.apply_modes(&block("G93"));
        assert!(s.inverse_time && s.feed_switched);
    }

    #[test]
    fn incremental_target() {
        let mut s = State::new(false);
        s.absolute = Some(false);
        s.pos = [Some(1.0), None, Some(0.0)];
        let t = s.target(&block("G1 X1 Y2 Z-1"));
        assert_eq!(t, [Some(2.0), None, Some(-1.0)]);
    }
}
