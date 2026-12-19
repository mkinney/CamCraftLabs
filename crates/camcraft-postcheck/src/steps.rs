//! The checks that run at one step of the walk: the first motion (state the program must set),
//! a tool change, the length offset after it, the feed of a feed move and the spindle at a cut.
//! Modal behaviour from RS-274/NGC (NIST IR 6556); the rules and their facts from the binding.

use camcraft_nclint::token::{Block, Code};

use crate::binding::{Item, Rule};
use crate::known::{FeedMode, Mode, Spindle};
use crate::report::{Category, Cite};
use crate::run::{Ctx, fmt_num};
use crate::state::{Effects, g};

impl Ctx<'_> {
    /// The first motion of the program: the states the program must have set by now. A move in
    /// machine coordinates needs the units only; the first move in work coordinates the rest too.
    pub(crate) fn first_motion(&mut self, line: usize, machine: bool) {
        let units_seen = self.state.machine_seen;
        if self.state.motion_seen || (machine && units_seen) {
            return;
        }
        if machine {
            self.state.machine_seen = true;
        } else {
            self.state.motion_seen = true;
        }
        let s = self.state.clone();
        let unknown = s.units.is_unknown()
            || s.plane.is_unknown()
            || s.absolute.is_unknown()
            || s.offset.is_unknown();
        if unknown && !machine {
            self.report.skip(
                line,
                "first motion after a line that is not evaluated: the state it needs is not known",
            );
        }
        self.with_rules(
            |r| matches!(r, Rule::SetBeforeMotion { .. }),
            |cx, r| {
                let Rule::SetBeforeMotion { item, .. } = r else {
                    return;
                };
                let (unset, due, what) = match item {
                    Item::Units => (s.units.is_unset(), !units_seen, "units (G20/G21)"),
                    Item::Plane => (s.plane.is_unset(), !machine, "plane (G17/G18/G19)"),
                    Item::Distance => (s.absolute.is_unset(), !machine, "distance mode (G90/G91)"),
                    Item::WorkOffset => {
                        (s.offset.is_unset(), !machine, "work offset (G54 to G59.3)")
                    }
                };
                if unset && due {
                    cx.emit(
                        r,
                        "set-before-motion",
                        line,
                        format!("first motion before the program sets the {what}"),
                    );
                }
            },
        );
    }

    pub(crate) fn tool_change(&mut self, b: &Block, comp_before: bool) {
        self.report.checked.tool_changes += 1;
        let no_tool = self.state.tool_selected.is_unset();
        self.spindle_reported = false;
        self.tool_probed = false;
        self.with_rules(
            |r| {
                matches!(
                    r,
                    Rule::ToolChangeNoTool { .. } | Rule::ToolChangeUnderComp { .. }
                )
            },
            |cx, r| match r {
                Rule::ToolChangeNoTool { .. } if no_tool => cx.emit(
                    r,
                    "tool-change-no-tool",
                    b.line,
                    "M6 with no T word before it or in its block".into(),
                ),
                Rule::ToolChangeUnderComp { .. } if comp_before || cx.state.comp_on() => cx.emit(
                    r,
                    "tool-change-under-comp",
                    b.line,
                    "M6 while cutter radius compensation is on".into(),
                ),
                _ => {}
            },
        );
    }

    pub(crate) fn length_after_change(&mut self, line: usize) {
        if !self.state.length_pending {
            return;
        }
        self.state.length_pending = false;
        let t = self.tool();
        self.with_rules(
            |r| matches!(r, Rule::LengthAfterChange { .. }),
            |cx, r| {
                cx.emit(
                    r,
                    "length-after-change",
                    line,
                    format!("feed move after the change to T{t} with no G43 since the change"),
                )
            },
        );
    }

    /// The selected tool number, for a message.
    fn tool(&self) -> String {
        let t = self.state.tool_selected.get();
        t.map_or("?".into(), |t| t.to_string())
    }

    /// Counts one feed move and checks its feed: F given where the mode needs it, set at all, and
    /// not above the feed maximum.
    pub(crate) fn feed(&mut self, b: &Block, mode: Code, fx: &Effects) {
        let line = b.line;
        self.report.checked.feed_moves += 1;
        let arc_or_line = mode == g(10) || mode == g(20) || mode == g(30);
        let inverse = self.state.feed_mode == Mode::Set(FeedMode::InverseTime);
        if inverse && arc_or_line && !fx.has_f {
            self.with_rules(
                |r| matches!(r, Rule::InverseTimeEveryBlock { .. }),
                |cx, r| {
                    cx.emit(
                        r,
                        "inverse-time-every-block",
                        line,
                        "G93 is on and this feed move has no F".into(),
                    )
                },
            );
        }
        if self.state.feed_switched {
            self.state.feed_switched = false;
            if let Some(to) = self.state.feed_mode.get().map(FeedMode::code) {
                let hits: Vec<_> = self
                    .rules()
                    .filter(|(r, codes)| {
                        matches!(r, Rule::NewFeedAfterSwitch { .. }) && codes.contains(&to)
                    })
                    .map(|(r, _)| r)
                    .collect();
                let name = fmt_num(to.1);
                for r in hits {
                    let msg = format!("feed move after a switch to G{name} with no new F");
                    self.emit(r, "new-feed-after-switch", line, msg);
                }
            }
        }
        let zero = self.state.feed == Mode::Set(0.0);
        let missing = zero || self.state.feed.is_unset();
        if missing && !self.feed_reported {
            self.feed_reported = true;
            let what = if zero {
                "F is zero"
            } else {
                "no F has been set"
            };
            self.with_rules(
                |r| matches!(r, Rule::FeedSet { .. }),
                |cx, r| cx.emit(r, "feed-set", line, format!("feed move and {what}")),
            );
        }
        crate::travel::feed_max(self, line);
    }

    pub(crate) fn spindle(&mut self, b: &Block, mode: Code) {
        let line = b.line;
        match self.state.spindle {
            Spindle::On | Spindle::Unknown => return,
            Spindle::NotSinceChange => return self.spindle_since_change(line, mode),
            Spindle::Off => {}
        }
        let mut cited = false;
        self.rules()
            .filter(|(r, codes)| matches!(r, Rule::SpindleForCycle { .. }) && codes.contains(&mode))
            .map(|(r, _)| r)
            .collect::<Vec<_>>()
            .into_iter()
            .for_each(|r| {
                cited = true;
                self.emit(
                    r,
                    "spindle-for-cycle",
                    line,
                    format!("G{} with the spindle stopped", fmt_num(mode.1)),
                );
            });
        if self.state.css == Mode::Set(true) {
            cited = true;
            self.with_rules(
                |r| matches!(r, Rule::SpindleInCss { .. }),
                |cx, r| {
                    cx.emit(
                        r,
                        "spindle-in-css",
                        line,
                        "feed move in G96 with the spindle stopped".into(),
                    )
                },
            );
        }
        if !cited {
            self.own_spindle_rule(line, "with the spindle stopped");
        }
    }

    /// After an M6 that no fact says stops the spindle: the own rule, and the cited checks that
    /// need to know whether it turns are listed as not made.
    fn spindle_since_change(&mut self, line: usize, mode: Code) {
        let css = self.state.css == Mode::Set(true);
        let needs = self.rules().any(|(r, codes)| match r {
            Rule::SpindleForCycle { .. } => codes.contains(&mode),
            Rule::SpindleInCss { .. } => css,
            _ => false,
        });
        if needs {
            self.report.skip(
                line,
                "spindle not started since the tool change, and no fact that M6 stops it",
            );
        }
        self.own_spindle_rule(line, "with no spindle start since the tool change");
    }

    /// The own rule, once per tool. A tool that has probed (G38) since its change is a probe: its
    /// feed moves are not cuts.
    fn own_spindle_rule(&mut self, line: usize, how: &str) {
        if !self.spindle_reported && !self.tool_probed {
            self.spindle_reported = true;
            let t = self.tool();
            self.emit_other(
                line,
                Category::Spindle,
                "spindle-at-feed",
                format!("feed move {how} (T{t}; first of this tool)"),
                Cite::Own {
                    reason: "the control accepts it; a cutting tool fed into stock with the spindle stopped breaks. \
                             Expected for a probe or a drag tool."
                        .into(),
                },
            );
        }
    }
}
