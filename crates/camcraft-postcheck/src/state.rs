//! Modal state of a milling control while it reads a program: units, plane, distance and
//! arc-centre modes, feed mode, offsets, compensation, tool, spindle, coolant, canned-cycle words
//! and position. Modal groups and their meaning from RS-274/NGC (NIST IR 6556) and ISO 6983.

use camcraft_nclint::token::{Block, Code};

use crate::binding::Binding;
use crate::comp::Lead;
use crate::frame::JobFrame;
use crate::known::{FeedMode, Mode, Spindle, is_setting, reads_axes_in_active_mode};
use crate::saved::Saved;
use crate::transform::Transforms;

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

    /// The axis perpendicular to the plane.
    pub fn normal(self) -> usize {
        let (a, b) = self.axes();
        3 - a - b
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

/// Whether `c` sets a motion mode that the walk follows (group 1 of RS-274/NGC). G74 and G76 are
/// not here: they are other cycles on each control, and the walk does not follow them.
pub fn is_motion(c: Code) -> bool {
    let plain = c.0 == 'G' && matches!(c.1, 0 | 10 | 20 | 30 | 800 | 382..=385);
    plain || is_sync(c) || is_cycle(c)
}

/// Whether `c` is a spindle-synchronized move: G33 (thread) or G33.1 (rigid tap).
pub fn is_sync(c: Code) -> bool {
    c == g(330) || c == g(331)
}

/// Codes whose axis words are not a move of the active motion mode.
fn uses_axis_words(c: Code) -> bool {
    c.0 == 'G' && matches!(c.1, 100 | 280 | 300 | 520 | 920)
}

/// The letters of [`CycleWords`], in the order of its fields; Z stands for the depth word.
const CYCLE_WORDS: [char; 4] = ['Z', 'R', 'Q', 'P'];

/// The words kept through a run of one canned cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CycleWords {
    /// The word of the drilling axis: Z in G17.
    pub depth: Mode<f64>,
    pub r: Mode<f64>,
    pub q: Mode<f64>,
    pub p: Mode<f64>,
    /// The drilling axis that `depth` and `r` belong to, when it is known.
    pub axis: Option<usize>,
}

/// The modal state.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub units: Mode<Units>,
    pub plane: Mode<Plane>,
    /// The last plane code, also one that the walk does not follow (G17.1, G18.1, G19.1).
    pub(crate) plane_code: Mode<Code>,
    pub absolute: Mode<bool>,
    /// The work offset code, e.g. 540 for G54.
    pub offset: Mode<i64>,
    pub arc_absolute: Mode<bool>,
    pub motion: Mode<Code>,
    /// The last motion code is G5: the next G5 goes on with its series.
    pub(crate) spline: Mode<bool>,
    /// Cutter radius compensation is on.
    pub comp: Mode<bool>,
    /// The switch of the compensation that no move has carried out yet.
    pub(crate) lead: Lead,
    /// The last of G40, G41 and G42 (and G41.1, G42.1 where they are compensation).
    pub comp_side: Mode<Code>,
    /// The last D word: the offset of the cutter radius.
    pub comp_d: Mode<f64>,
    pub feed_mode: Mode<FeedMode>,
    pub css: Mode<bool>,
    /// A switch of the feed mode (G93, G94, G95) happened and no F has followed it.
    pub feed_switched: bool,
    pub feed: Mode<f64>,
    pub tool_selected: Mode<i64>,
    /// The tool changed (M6) and no G43 has followed.
    pub length_pending: bool,
    pub spindle: Spindle,
    pub pos: [Option<f64>; 3],
    pub cycle: CycleWords,
    pub(crate) transforms: Transforms,
    /// Where the coordinates are against those of the travel limits.
    pub(crate) frame: JobFrame,
    /// The program has made a move in machine coordinates (G53, G28, G30).
    pub machine_seen: bool,
    /// The program has made a move in work coordinates.
    pub motion_seen: bool,
    /// The control has a fact that M6 stops the spindle.
    pub(crate) change_stops_spindle: bool,
    /// Which of `CYCLE_WORDS` a change to a different cycle keeps.
    pub(crate) cycle_keeps: [bool; 4],
    /// The control has a fact that the drilling axis is perpendicular to the active plane.
    pub(crate) cycle_follows_plane: bool,
    /// The control has a fact that the axis words of G43.1 are offset values.
    pub(crate) length_takes_axes: bool,
    /// The control has a fact that G41.1 and G42.1 turn cutter radius compensation on.
    pub(crate) dynamic_comp: bool,
    /// The control has a fact that M72 restores the modes that M70 or M73 saved.
    pub(crate) saves_state: bool,
    /// How often a line has set the tool offset, or may have: the same number is the same offset.
    pub(crate) tool_offset: u32,
    /// The modes saved at this call level.
    pub(crate) saved: Mode<Saved>,
}

/// What a block does besides the motion of the active mode.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effects {
    /// The block has M6.
    pub tool_change: bool,
    /// The block has a code that uses its axis words itself (G10, G28, G30, G52, G92, and G43.1
    /// where a fact says so).
    pub axis_user: Option<Code>,
    /// A G code that the walk does not know: the axis words of the block may belong to it. One
    /// that can be a motion mode comes before one that cannot.
    pub unread: Option<Code>,
    /// The block moves in machine coordinates (G53).
    pub machine: bool,
    /// The block has a motion code.
    pub motion_code: Option<Code>,
    /// The block has a feed word.
    pub has_f: bool,
    /// The block ends the program (M2, M30).
    pub end: bool,
    /// The block is a dwell (G4).
    pub dwell: bool,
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

impl Effects {
    fn note_unread(&mut self, c: Code) {
        if self.unread.is_none_or(is_setting) {
            self.unread = Some(c);
        }
    }
}

impl State {
    /// The state of the control of `binding` before the first block.
    pub fn new(binding: &Binding) -> Self {
        let kept = &binding.cycle_words_kept;
        Self {
            arc_absolute: Mode::Set(binding.arc_centre_absolute_at_start),
            change_stops_spindle: binding.tool_change_stops_spindle.is_some(),
            cycle_follows_plane: binding.cycle_follows_plane.is_some(),
            dynamic_comp: binding.dynamic_comp.is_some(),
            saves_state: binding.saves_state.is_some(),
            length_takes_axes: binding.length_offset_takes_axes.is_some(),
            cycle_keeps: CYCLE_WORDS.map(|l| kept.iter().any(|k| k.words.contains(l))),
            ..Self::default()
        }
    }

    /// Sets the motion mode, and starts a new cycle run when the mode begins or changes one.
    pub fn start_motion(&mut self, code: Code) {
        let was = self.motion;
        self.motion = Mode::Set(code);
        let in_cycle = was.is_unknown() || was.get().is_some_and(is_cycle);
        if !is_cycle(code) || !in_cycle {
            self.cycle = CycleWords::default();
        } else if was.get().is_some_and(|c| c != code) {
            // A different cycle: only the words that the control keeps stay.
            let c = self.cycle;
            let [depth, r, q, p] = self.cycle_keeps;
            let keep = |on: bool, w: Mode<f64>| if on { w } else { Mode::Unset };
            self.cycle = CycleWords {
                depth: keep(depth, c.depth),
                r: keep(r, c.r),
                q: keep(q, c.q),
                p: keep(p, c.p),
                axis: c.axis,
            };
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
            if let Some(on) = FeedMode::of(c) {
                // Before any of these codes the mode is G94. After a line that is not evaluated,
                // it is not known whether this code is a switch.
                self.feed_switched |= match self.feed_mode {
                    Mode::Unset => on != FeedMode::PerMinute,
                    Mode::Unknown => false,
                    Mode::Set(was) => was != on,
                };
                self.feed_mode = Mode::Set(on);
            }
            match c.1 {
                960 => self.css = Mode::Set(true),
                970 => self.css = Mode::Set(false),
                _ => {}
            }
        }
        if block.has('F') {
            self.feed = value(block, 'F').map_or(Mode::Unknown, Mode::Set);
            self.feed_switched = false;
            fx.has_f = true;
        }
        if block.has('D') {
            self.comp_d = value(block, 'D').map_or(Mode::Unknown, Mode::Set);
        }
        if block.has('T') {
            let t = value(block, 'T').map(|t| t.round() as i64);
            self.tool_selected = t.map_or(Mode::Unknown, Mode::Set);
        }
        // The change comes before the spindle codes of its block.
        if block.has_code(m(60)) {
            fx.tool_change = true;
            self.length_pending = true;
            self.spindle = if self.spindle == Spindle::Off || self.change_stops_spindle {
                Spindle::Off
            } else {
                Spindle::NotSinceChange
            };
            // The change can move the axes to its own position.
            self.pos = [None; 3];
        }
        for &c in ms {
            match c.1 {
                30 | 40 => self.spindle = Spindle::On,
                50 => self.spindle = Spindle::Off,
                20 | 300 => fx.end = true,
                _ => {}
            }
        }
        self.save_or_restore(block);
        for &c in gs {
            if self.transforms.apply(c, block) {
                // The same point has other coordinates now.
                self.pos = [None; 3];
            }
            if matches!(c.1, 170 | 171 | 180 | 181 | 190 | 191) {
                self.plane_code = Mode::Set(c);
            }
            match c.1 {
                40 => fx.dwell = true,
                170 => self.plane = Mode::Set(Plane::Xy),
                180 => self.plane = Mode::Set(Plane::Zx),
                190 => self.plane = Mode::Set(Plane::Yz),
                200 => self.set_units(Units::Inch),
                210 => self.set_units(Units::Mm),
                400 | 410 | 420 => self.set_comp(c),
                411 | 421 if self.dynamic_comp => self.set_comp(c),
                411 | 421 => fx.note_unread(c),
                430 | 431 | 434 => {
                    self.length_pending = false;
                    self.pos[2] = None;
                    if c.1 == 431 {
                        // With a motion code the control refuses the block: it is not read as
                        // either, and is listed.
                        if self.length_takes_axes && !codes.iter().any(|c| is_motion(*c)) {
                            fx.axis_user = Some(c);
                        } else {
                            fx.note_unread(c);
                        }
                    }
                }
                490 => self.pos[2] = None,
                540..=593 => {
                    // The same point has other coordinates in another offset. G54.1 picks its
                    // offset with P, so it always counts as a change.
                    if self.offset != Mode::Set(c.1) || c.1 == 541 {
                        self.pos = [None; 3];
                    }
                    self.offset = Mode::Set(c.1);
                }
                921..=923 => self.pos = [None; 3],
                900 => self.absolute = Mode::Set(true),
                910 => self.absolute = Mode::Set(false),
                901 => self.arc_absolute = Mode::Set(true),
                911 => self.arc_absolute = Mode::Set(false),
                530 => fx.machine = true,
                310 => fx.skip = true,
                _ if uses_axis_words(c) => fx.axis_user = Some(c),
                _ if is_motion(c) => fx.motion_code = Some(c),
                _ if !reads_axes_in_active_mode(c) => fx.note_unread(c),
                _ => {}
            }
        }
        self.frame.apply(block, self.motion_seen);
        // G10 comes after the choice of the work offset in its block.
        if self.transforms.rotate_offset(block, self.offset) {
            self.pos = [None; 3];
        }
        fx
    }

    pub(crate) fn set_units(&mut self, u: Units) {
        let factor = match (self.units, u) {
            (Mode::Set(Units::Inch), Units::Mm) => Some(25.4),
            (Mode::Set(Units::Mm), Units::Inch) => Some(1.0 / 25.4),
            (Mode::Set(_), _) => Some(1.0),
            // The position so far is in a unit that is not known.
            _ => None,
        };
        for p in &mut self.pos {
            *p = p.zip(factor).map(|(p, f)| p * f);
        }
        self.units = Mode::Set(u);
    }

    /// The end point of a move with the block's axis words; `None` for an axis that is not known:
    /// its start or the distance mode is unknown, its word has no number, or a coordinate
    /// transform is active.
    pub fn target(&self, block: &Block) -> [Option<f64>; 3] {
        if self.transforms.any() {
            return [None; 3];
        }
        let mut out = self.pos;
        for (i, a) in AXES.iter().enumerate() {
            if block.has(*a) {
                let v = value(block, *a);
                out[i] = match self.absolute {
                    Mode::Set(false) => self.pos[i].zip(v).map(|(p, v)| p + v),
                    Mode::Unknown => None,
                    _ => v,
                };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
