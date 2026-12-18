//! What the walk knows of the modal state: a mode that the program never set, one that a line
//! outside this checker may have changed, and one it knows; and how such a line changes the state.
//! Our own design (CamCraftLabs#663); the modal groups are those of RS-274/NGC (NIST IR 6556).

use camcraft_nclint::token::Block;

use crate::state::{AXES, CycleWords, State, g, has_axis, is_cycle};

/// One modal value.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Mode<T> {
    /// The program has not set it: the control's own default applies.
    #[default]
    Unset,
    /// A line that this checker does not evaluate may have set it.
    Unknown,
    Set(T),
}

impl<T: Copy + PartialEq> Mode<T> {
    /// The value, when it is known.
    pub fn get(self) -> Option<T> {
        match self {
            Mode::Set(v) => Some(v),
            _ => None,
        }
    }

    pub fn is_unset(self) -> bool {
        matches!(self, Mode::Unset)
    }

    pub fn is_unknown(self) -> bool {
        matches!(self, Mode::Unknown)
    }

    /// The value after a line that may or may not have run.
    fn merge(self, other: Self) -> Self {
        if self == other { self } else { Mode::Unknown }
    }
}

/// The spindle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Spindle {
    #[default]
    Off,
    On,
    /// Not started since an M6, on a control with no fact that M6 stops the spindle.
    NotSinceChange,
    /// A line that this checker does not evaluate may have changed it.
    Unknown,
}

impl State {
    /// Forgets everything that a subprogram or a macro can change.
    pub fn forget_all(&mut self) {
        self.units = Mode::Unknown;
        self.plane = Mode::Unknown;
        self.absolute = Mode::Unknown;
        self.offset = Mode::Unknown;
        self.arc_absolute = Mode::Unknown;
        self.motion = Mode::Unknown;
        self.inverse_time = Mode::Unknown;
        self.css = Mode::Unknown;
        self.feed = Mode::Unknown;
        self.tool_selected = Mode::Unknown;
        self.spindle = Spindle::Unknown;
        self.comp = false;
        self.feed_switched = false;
        self.length_pending = false;
        self.pos = [None; 3];
        self.cycle = CycleWords {
            unknown: true,
            ..CycleWords::default()
        };
    }

    /// Applies a line whose values this checker does not evaluate (`G1 X#1 F100`): its codes
    /// count, the axes that it moves are unknown after it.
    pub fn follow(&mut self, b: &Block) {
        let code_unknown = |l| b.words.iter().any(|w| w.letter == l && w.value.is_none());
        if code_unknown('G') || code_unknown('M') || is_call(b) {
            self.forget_all();
            return;
        }
        let fx = self.apply_modes(b);
        if let Some(mc) = fx.motion_code {
            self.start_motion(mc);
        }
        if b.has_code(g(280)) || b.has_code(g(300)) || is_probe(b) {
            self.pos = [None; 3];
            return;
        }
        for (i, a) in AXES.iter().enumerate() {
            if b.has(*a) {
                self.pos[i] = None;
            }
        }
        if has_axis(b) && self.motion.get().is_none_or(is_cycle) {
            self.pos[2] = None;
            self.cycle.unknown = true;
        }
    }

    /// The state after lines that may or may not have run: `self` without them, `ran` with them.
    pub fn merge(&self, ran: &State) -> State {
        let mut pos = self.pos;
        for (p, q) in pos.iter_mut().zip(ran.pos) {
            if *p != q {
                *p = None;
            }
        }
        let cycle = if self.cycle == ran.cycle {
            self.cycle
        } else {
            CycleWords {
                unknown: true,
                ..CycleWords::default()
            }
        };
        State {
            units: self.units.merge(ran.units),
            plane: self.plane.merge(ran.plane),
            absolute: self.absolute.merge(ran.absolute),
            offset: self.offset.merge(ran.offset),
            arc_absolute: self.arc_absolute.merge(ran.arc_absolute),
            motion: self.motion.merge(ran.motion),
            inverse_time: self.inverse_time.merge(ran.inverse_time),
            css: self.css.merge(ran.css),
            feed: self.feed.merge(ran.feed),
            tool_selected: self.tool_selected.merge(ran.tool_selected),
            spindle: if self.spindle == ran.spindle {
                self.spindle
            } else {
                Spindle::Unknown
            },
            // These make a finding only when they are certain.
            comp: self.comp && ran.comp,
            feed_switched: self.feed_switched && ran.feed_switched,
            length_pending: self.length_pending && ran.length_pending,
            pos,
            cycle,
            ..self.clone()
        }
    }
}

/// The block calls a subprogram or a macro (M97, M98, G65, G66); its words are arguments.
pub fn is_call(b: &Block) -> bool {
    [('M', 970), ('M', 980), g(650), g(660)]
        .iter()
        .any(|c| b.has_code(*c))
}

/// The block has a probe move (G38.2 to G38.5, G31).
pub fn is_probe(b: &Block) -> bool {
    b.codes('G')
        .any(|c| c.1 == 310 || (382..=385).contains(&c.1))
}
