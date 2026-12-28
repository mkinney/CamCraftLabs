//! The modal state that a program saves and restores: M70 and M73 save it, M71 drops it, M72 brings it
//! back (LinuxCNC and PathPilot, as the cited facts of each control say). Which modes come back was
//! compared with `rs274` as an external program; our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::frame::JobFrame;
use crate::known::{FeedMode, Mode, Spindle};
use crate::run::Ctx;
use crate::state::{Plane, State, Units, g, m};
use crate::transform::Transforms;

/// The codes: save, drop, restore, and save with a restore at the end of the subroutine.
const SAVE: Code = m(700);
const DROP: Code = m(710);
const RESTORE: Code = m(720);
const SAVE_FOR_SUB: Code = m(730);

/// The modes that a restore brings back. The motion mode is not one of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Saved {
    units: Mode<Units>,
    plane: Mode<Plane>,
    plane_code: Mode<Code>,
    absolute: Mode<bool>,
    offset: Mode<i64>,
    arc_absolute: Mode<bool>,
    comp: Mode<bool>,
    comp_side: Mode<Code>,
    comp_d: Mode<f64>,
    feed_mode: Mode<FeedMode>,
    feed_switched: bool,
    feed: Mode<f64>,
    css: Mode<bool>,
    spindle: Spindle,
    transforms: Transforms,
    frame: JobFrame,
    tool_offset: u32,
}

/// A code of the tool length offset group: G43 and its forms, G44 and G49.
fn sets_tool_offset(c: Code) -> bool {
    c.0 == 'G' && matches!(c.1, 430..=449 | 490)
}

/// A mode after a restore. One that the program had not set at the save goes back to the default of
/// the control, which is not known here when another value is active now.
fn back<T: Copy + PartialEq>(now: Mode<T>, saved: Mode<T>) -> Mode<T> {
    if saved.is_unset() {
        now.merge(saved)
    } else {
        saved
    }
}

impl State {
    /// Applies M70 to M73, after the spindle codes and before the G codes of the block.
    pub(crate) fn save_or_restore(&mut self, b: &Block) {
        if self.saves_state {
            self.saved_codes(b);
        }
        // A tool change can be a program of the machine that sets the offset.
        if b.has_code(m(60)) || b.codes('G').any(sets_tool_offset) {
            self.tool_offset += 1;
        }
    }

    fn saved_codes(&mut self, b: &Block) {
        let mut codes = b.codes('M').filter(|c| (700..=730).contains(&c.1));
        let Some(c) = codes.next() else {
            return;
        };
        if codes.next().is_some() {
            // The order of two of them in one block is not known.
            self.forget_all();
            return;
        }
        match c {
            SAVE | SAVE_FOR_SUB => self.saved = Mode::Set(self.snapshot()),
            DROP => self.saved = Mode::Unset,
            RESTORE => match self.saved {
                Mode::Set(s) => self.restore(&s),
                Mode::Unknown => self.forget_all(),
                // The control has nothing to restore.
                Mode::Unset => {}
            },
            _ => {}
        }
    }

    /// After a call: it can change every mode, but not what this level has saved.
    pub(crate) fn after_call(&mut self) {
        let saved = self.saved;
        self.forget_all();
        self.saved = saved;
    }

    fn snapshot(&self) -> Saved {
        Saved {
            units: self.units,
            plane: self.plane,
            plane_code: self.plane_code,
            absolute: self.absolute,
            offset: self.offset,
            arc_absolute: self.arc_absolute,
            comp: self.comp,
            comp_side: self.comp_side,
            comp_d: self.comp_d,
            feed_mode: self.feed_mode,
            feed_switched: self.feed_switched,
            feed: self.feed,
            css: self.css,
            spindle: self.spindle,
            transforms: self.transforms,
            frame: self.frame,
            tool_offset: self.tool_offset,
        }
    }

    fn restore(&mut self, s: &Saved) {
        // The units come first: the position and the feed are read in them.
        match s.units {
            Mode::Set(u) => self.set_units(u),
            other => {
                if self.units != other {
                    self.pos = [None; 3];
                }
                self.units = back(self.units, other);
            }
        }
        // The tool offset comes back too, and it can be one of X, Y and Z (G43.1 X10).
        let same_offset = self.tool_offset == s.tool_offset;
        self.tool_offset = s.tool_offset;
        if !same_offset || self.offset != s.offset || self.transforms != s.transforms {
            self.pos = [None; 3];
        }
        self.offset = back(self.offset, s.offset);
        self.transforms = self.transforms.merge(s.transforms);
        self.frame.select_again(&s.frame);
        self.plane = back(self.plane, s.plane);
        self.plane_code = back(self.plane_code, s.plane_code);
        self.absolute = back(self.absolute, s.absolute);
        self.arc_absolute = back(self.arc_absolute, s.arc_absolute);
        self.feed_mode = back(self.feed_mode, s.feed_mode);
        self.feed = back(self.feed, s.feed);
        self.feed_switched = s.feed_switched;
        self.css = back(self.css, s.css);
        self.restore_comp(s);
        if self.spindle != s.spindle {
            self.spindle = match s.spindle {
                Spindle::NotSinceChange => Spindle::Unknown,
                known => known,
            };
        }
    }

    /// Compensation that was off goes off. One that was on stays when it is still the same; what the
    /// control does to start it again is not known.
    fn restore_comp(&mut self, s: &Saved) {
        let on = Mode::Set(true);
        let same = (self.comp, self.comp_side, self.comp_d) == (s.comp, s.comp_side, s.comp_d);
        if s.comp == Mode::Set(false) || (s.comp.is_unset() && self.comp == on) {
            if self.comp != Mode::Set(false) {
                self.set_comp(g(400));
            }
        } else if !same && (s.comp == on || self.comp.is_unknown() || s.comp.is_unknown()) {
            self.comp = Mode::Unknown;
            self.comp_side = Mode::Unknown;
            self.comp_d = Mode::Unknown;
            self.lead = crate::comp::Lead::None;
        }
    }
}

/// Checks an M72: a state is saved at this call level.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if !cx.state.saves_state || !b.has_code(RESTORE) {
        return;
    }
    if cx.state.saved.is_unknown() {
        let why = "M72: whether a state is saved here is not known, so the modes after it are not";
        cx.report.skip(b.line, why);
        return;
    }
    if !cx.state.saved.is_unset() {
        return;
    }
    let ours = |r: &Rule| matches!(r, Rule::RestoreUnsaved { .. });
    let rule = cx.rules().map(|(r, _)| r).find(|r| ours(r));
    match rule {
        Some(r) => {
            let msg = "M72 with no state saved before it by M70 or M73 at this call level";
            cx.emit(r, "restore-unsaved", b.line, msg.into());
        }
        None => {
            let why = "M72 with no state saved before it: no fact says what this control does";
            cx.report.skip(b.line, why);
        }
    }
}
