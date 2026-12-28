//! What the walk knows of the modal state: a mode that the program never set, one that a line
//! outside this checker may have changed, and one it knows; and how such a line changes the state.
//! Our own design (CamCraftLabs#663); the modal groups are those of RS-274/NGC (NIST IR 6556).

use camcraft_nclint::token::{Block, Code};

use crate::comp::Lead;
use crate::state::{AXES, CycleWords, Effects, Plane, State, g, has_axis, is_cycle, value};
use crate::transform::is_transform;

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
    pub(crate) fn merge(self, other: Self) -> Self {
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

/// What the F word means (modal group 5 of RS-274/NGC).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedMode {
    /// G94, also the mode before the program sets one.
    PerMinute,
    /// G93.
    InverseTime,
    /// G95.
    PerRevolution,
}

impl FeedMode {
    /// The mode that a G code sets, if it sets one.
    pub(crate) fn of(c: Code) -> Option<Self> {
        match c {
            ('G', 930) => Some(FeedMode::InverseTime),
            ('G', 940) => Some(FeedMode::PerMinute),
            ('G', 950) => Some(FeedMode::PerRevolution),
            _ => None,
        }
    }

    /// The G code that sets the mode.
    pub(crate) fn code(self) -> Code {
        match self {
            FeedMode::InverseTime => g(930),
            FeedMode::PerMinute => g(940),
            FeedMode::PerRevolution => g(950),
        }
    }
}

impl State {
    /// Forgets everything that a subprogram or a macro can change.
    pub fn forget_all(&mut self) {
        self.units = Mode::Unknown;
        self.plane = Mode::Unknown;
        self.plane_code = Mode::Unknown;
        self.absolute = Mode::Unknown;
        self.offset = Mode::Unknown;
        self.arc_absolute = Mode::Unknown;
        self.motion = Mode::Unknown;
        self.spline = Mode::Unknown;
        self.feed_mode = Mode::Unknown;
        self.css = Mode::Unknown;
        self.feed = Mode::Unknown;
        self.tool_selected = Mode::Unknown;
        self.spindle = Spindle::Unknown;
        self.comp = Mode::Unknown;
        self.comp_side = Mode::Unknown;
        self.comp_d = Mode::Unknown;
        self.lead = Lead::None;
        self.feed_switched = false;
        self.length_pending = false;
        self.saved = Mode::Unknown;
        self.tool_offset += 1;
        self.transforms.forget();
        self.frame.forget();
        self.forget_moves();
    }

    /// Resets at program end (M2/M30): comp off, spindle off (RS-274/NGC 3.6.1).
    pub fn end_program(&mut self) {
        self.comp = Mode::Set(false);
        self.lead = Lead::None;
        self.spindle = Spindle::Off;
        self.motion = Mode::Unset;
        self.spline = Mode::Unset;
        self.saved = Mode::Unset;
    }

    /// After a block whose words may belong to a G code that the walk does not know: that code
    /// may have moved every axis, and may be the motion mode now, unless the block names one.
    pub(crate) fn forget_motion(&mut self, fx: &Effects) {
        self.forget_moves();
        if fx.motion_code.is_none() {
            self.motion = Mode::Unknown;
        }
    }

    /// Forgets the position and the cycle words.
    fn forget_moves(&mut self) {
        self.pos = [None; 3];
        self.cycle = CycleWords {
            depth: Mode::Unknown,
            r: Mode::Unknown,
            q: Mode::Unknown,
            p: Mode::Unknown,
            axis: None,
        };
    }

    /// The axis that a canned cycle drills along. In G17 (or with no plane set) it is Z. In G18
    /// and G19 it is known only where a fact says that it follows the plane.
    pub fn drill_axis(&self) -> Option<usize> {
        match self.plane {
            Mode::Unset | Mode::Set(Plane::Xy) => Some(2),
            Mode::Set(p) if self.cycle_follows_plane => Some(p.normal()),
            _ => None,
        }
    }

    /// The position on the drilling axis is unknown; with no known axis, on every axis.
    pub fn forget_drill_axis(&mut self) {
        match self.drill_axis() {
            Some(i) => self.pos[i] = None,
            None => self.pos = [None; 3],
        }
    }

    /// Takes the cycle words of a block. A depth or R kept from another drilling axis is unknown
    /// on this one; returns whether the block leaves such a word in use.
    pub fn take_cycle_words(&mut self, b: &Block) -> bool {
        let axis = self.drill_axis();
        let c = &mut self.cycle;
        let mut stale = [false; 2];
        if c.axis != axis {
            for (w, s) in [&mut c.depth, &mut c.r].into_iter().zip(&mut stale) {
                *s = !w.is_unset();
                if *s {
                    *w = Mode::Unknown;
                }
            }
            c.axis = axis;
        }
        let depth = axis.map(|i| AXES[i]);
        for (slot, letter) in [
            (&mut c.depth, depth),
            (&mut c.r, Some('R')),
            (&mut c.q, Some('Q')),
            (&mut c.p, Some('P')),
        ] {
            if let Some(l) = letter.filter(|l| b.has(*l)) {
                *slot = value(b, l).map_or(Mode::Unknown, Mode::Set);
            }
        }
        (stale[0] && c.depth.is_unknown()) || (stale[1] && c.r.is_unknown())
    }

    /// Applies a line whose values this checker does not evaluate (`G1 X#1 F100`): its codes
    /// count, the axes that it moves are unknown after it.
    pub fn follow(&mut self, b: &Block) {
        let code_unknown = |l| b.words.iter().any(|w| w.letter == l && w.value.is_none());
        if code_unknown('G') || code_unknown('M') {
            self.forget_all();
            return;
        }
        if is_call(b) {
            self.after_call();
            return;
        }
        let fx = self.apply_modes(b);
        if let Some(mc) = fx.motion_code {
            self.start_motion(mc);
        }
        self.take_lead(b, &fx);
        self.note_spline(b, &fx);
        if has_geometry(b) {
            self.transforms.doubt_cancelled();
        }
        if fx.takes_motion(b) {
            self.forget_motion(&fx);
            return;
        }
        if self.transforms.any() && has_geometry(b) {
            self.pos = [None; 3];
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
            self.take_cycle_words(b);
            self.forget_drill_axis();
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
        let (c, d) = (self.cycle, ran.cycle);
        let cycle = CycleWords {
            depth: c.depth.merge(d.depth),
            r: c.r.merge(d.r),
            q: c.q.merge(d.q),
            p: c.p.merge(d.p),
            axis: c.axis.filter(|_| c.axis == d.axis),
        };
        State {
            units: self.units.merge(ran.units),
            plane: self.plane.merge(ran.plane),
            plane_code: self.plane_code.merge(ran.plane_code),
            absolute: self.absolute.merge(ran.absolute),
            offset: self.offset.merge(ran.offset),
            arc_absolute: self.arc_absolute.merge(ran.arc_absolute),
            motion: self.motion.merge(ran.motion),
            spline: self.spline.merge(ran.spline),
            feed_mode: self.feed_mode.merge(ran.feed_mode),
            css: self.css.merge(ran.css),
            feed: self.feed.merge(ran.feed),
            tool_selected: self.tool_selected.merge(ran.tool_selected),
            spindle: if self.spindle == ran.spindle {
                self.spindle
            } else {
                Spindle::Unknown
            },
            comp: self.comp.merge(ran.comp),
            comp_side: self.comp_side.merge(ran.comp_side),
            comp_d: self.comp_d.merge(ran.comp_d),
            lead: if self.lead == ran.lead {
                self.lead
            } else {
                Lead::Unsure
            },
            // These make a finding only when they are certain.
            feed_switched: self.feed_switched && ran.feed_switched,
            length_pending: self.length_pending && ran.length_pending,
            pos,
            cycle,
            saved: self.saved.merge(ran.saved),
            tool_offset: if self.tool_offset == ran.tool_offset {
                self.tool_offset
            } else {
                self.tool_offset.max(ran.tool_offset) + 1
            },
            transforms: self.transforms.merge(ran.transforms),
            frame: self.frame.merge(ran.frame),
            ..self.clone()
        }
    }
}

impl Effects {
    /// A G code that the walk does not know may have moved the axes or set the motion mode: the
    /// block has words for it, or the code can be a motion mode whose words come in the next block.
    pub(crate) fn takes_motion(&self, b: &Block) -> bool {
        self.unread
            .is_some_and(|c| has_geometry(b) || !is_setting(c))
    }
}

/// The codes outside [`reads_axes_in_active_mode`] that are never a motion mode: with no axis or
/// arc words in their block, the motion mode stays. They are the transforms, G43.1, the block
/// look-ahead of Haas (G103), its smoothness (G187), and normal direction control (G40.1, G41.1,
/// G42.1).
pub(crate) fn is_setting(c: Code) -> bool {
    is_transform(c) || matches!(c.1, 401 | 411 | 421 | 431 | 1030 | 1870)
}

/// The block has a word that a move can use: an axis, an arc centre or a radius.
pub(crate) fn has_geometry(b: &Block) -> bool {
    has_axis(b) || ['I', 'J', 'K', 'R'].iter().any(|l| b.has(*l))
}

/// The G codes, other than motion codes, that leave the axis words of their block to the active
/// motion mode: modes (feed, plane, units, compensation, work offset, path, distance, spindle,
/// cycle return), dwell, exact stop, and the codes that switch a function off (G15, G50, G67,
/// G69, G92.1 to G92.3). Any other code may use the words itself: the walk does not guess.
#[rustfmt::skip]
pub(crate) fn reads_axes_in_active_mode(c: Code) -> bool {
    matches!(
        c.1,
        40 | 90 | 150 | 170 | 180 | 190 | 200 | 210 | 400 | 410 | 411 | 420 | 421 | 430 | 434
            | 440 | 490 | 500 | 530 | 540..=593 | 610 | 611 | 640 | 670 | 690 | 900 | 901 | 910
            | 911 | 921..=923 | 930 | 940 | 950 | 960 | 970 | 980 | 990
    )
}

/// The block calls a subprogram or a macro (M97, M98, G65, G66); its words are arguments.
pub(crate) const CALL_CODES: [Code; 4] = [('M', 970), ('M', 980), g(650), g(660)];

pub fn is_call(b: &Block) -> bool {
    CALL_CODES.iter().any(|c| b.has_code(*c))
}

/// The block has a probe move (G38.2 to G38.5, G31).
pub fn is_probe(b: &Block) -> bool {
    b.codes('G')
        .any(|c| c.1 == 310 || (382..=385).contains(&c.1))
}
