//! The walk over a program: applies each block to the modal state and runs the checks of the
//! control's binding at the points where the control would refuse or depend on machine state.
//! Execution order of a block from RS-274/NGC (NIST IR 6556) section 3.8; our own code.

use camcraft_nclint::token::{Block, Code, parse_code};

use crate::Error;
use crate::binding::{Binding, Rule, Severity};
use crate::comp::{self, Before};
use crate::flow::Jumps;
use crate::known::{Mode, has_geometry, is_call};
use crate::limits::Limits;
use crate::report::{Category, Cite, Coverage, Finding, Report};
use crate::rotation;
use crate::state::{AXES, Effects, State, g, has_axis, is_cycle, is_sync};

/// The running check of one program.
pub(crate) struct Ctx<'a> {
    pub binding: &'a Binding,
    pub limits: Option<&'a Limits>,
    pub state: State,
    pub report: Report,
    /// Codes of the rules that list codes, parsed once.
    codes: Vec<Vec<Code>>,
    /// Quiet flags: a repeated finding is reported once until its state changes.
    pub(crate) feed_reported: bool,
    pub(crate) spindle_reported: bool,
    /// The tool in the spindle has made a probe move (G38) since its change.
    pub(crate) tool_probed: bool,
    /// Open O-word conditions and loops: the label, and whether it is a `do`.
    pub(crate) flow: Vec<(String, bool)>,
    /// The state before the subroutine definition that is being read.
    pub(crate) before_sub: Option<State>,
    jumps: Jumps,
    pub(crate) limit_hits: [[usize; 2]; 3],
    pub(crate) speed_reported: bool,
    pub(crate) feed_max_reported: bool,
    /// The limits were not applied for want of units; listed once.
    pub(crate) no_units_reported: bool,
}

impl<'a> Ctx<'a> {
    pub fn new(
        binding: &'a Binding,
        limits: Option<&'a Limits>,
        jumps: Jumps,
    ) -> Result<Self, Error> {
        let mut codes = Vec::with_capacity(binding.rules.len());
        for r in &binding.rules {
            let parsed: Result<Vec<Code>, String> =
                r.codes().iter().map(|c| parse_code(c)).collect();
            codes.push(parsed.map_err(Error::Binding)?);
        }
        let coverage = Category::ALL
            .iter()
            .map(|&category| Coverage {
                category,
                rules: if category == Category::SoftLimits {
                    limits.map_or(0, Limits::count)
                } else {
                    binding
                        .rules
                        .iter()
                        .filter(|r| r.category() == category)
                        .count()
                },
            })
            .collect();
        Ok(Self {
            binding,
            limits,
            state: State::new(binding),
            report: Report {
                control: binding.control.clone(),
                findings: Vec::new(),
                coverage,
                checked: Default::default(),
                skipped: Vec::new(),
                skipped_total: 0,
                blocks: 0,
            },
            codes,
            feed_reported: false,
            spindle_reported: false,
            tool_probed: false,
            flow: Vec::new(),
            before_sub: None,
            jumps,
            limit_hits: [[0; 2]; 3],
            speed_reported: false,
            feed_max_reported: false,
            no_units_reported: false,
        })
    }

    /// The rules of the binding with their parsed codes.
    pub fn rules(&self) -> impl Iterator<Item = (&'a Rule, &[Code])> {
        let b: &'a Binding = self.binding;
        b.rules.iter().zip(self.codes.iter().map(Vec::as_slice))
    }

    /// Adds a finding of `rule` at `line`.
    pub fn emit(&mut self, rule: &Rule, check: &'static str, line: usize, message: String) {
        let severity = rule.severity();
        self.report.findings.push(Finding {
            line,
            category: rule.category(),
            check,
            severity,
            message,
            cite: Cite::Fact {
                control: self.binding.control.clone(),
                fact: rule.fact().clone(),
            },
        });
    }

    /// Adds a finding that rests on something other than a fact.
    pub fn emit_other(
        &mut self,
        line: usize,
        category: Category,
        check: &'static str,
        message: String,
        cite: Cite,
    ) {
        let severity = match cite {
            Cite::Limits { .. } => Severity::Error,
            _ => Severity::Warning,
        };
        self.report.findings.push(Finding {
            line,
            category,
            check,
            severity,
            message,
            cite,
        });
    }

    /// Runs one block.
    pub fn block(&mut self, b: &Block) {
        if b.is_percent || (b.words.is_empty() && !b.is_macro) {
            return;
        }
        self.report.blocks += 1;
        if self.jumps.reach(b) {
            self.state.forget_all();
        }
        if b.is_macro {
            self.unevaluated(b);
            self.report.skip(b.line, "macro statement, not evaluated");
            return;
        }
        if !self.flow.is_empty() {
            // Inside an O-word branch or loop: whether it runs depends on values that this
            // checker does not evaluate, so its blocks (a conditional M2, a message) are skipped,
            // and what they can change is unknown after them.
            self.follow(b);
            self.report
                .skip(b.line, "inside an O-word condition or loop, not evaluated");
            return;
        }
        self.modal_groups(b);
        if is_call(b) {
            self.report
                .skip(b.line, "subprogram or macro call, not followed");
            self.state.forget_all();
            return;
        }
        crate::words::check(self, b);
        let before = Before {
            comp: self.state.comp,
            plane: self.state.plane,
            side: self.state.comp_side,
            d: self.state.comp_d,
        };
        let turned = rotation::Before::of(&self.state);
        let fx = self.state.apply_modes(b);
        if fx.tool_change {
            self.tool_change(b, before.comp == Mode::Set(true));
        }
        if fx.has_f {
            self.feed_reported = false;
        }
        if b.has('S') {
            crate::travel::speed(self, b.line, b);
        }
        if let Some(mc) = fx.motion_code {
            self.state.start_motion(mc);
        }
        comp::check(self, b, &fx, &before);
        crate::io_words::check(self, b);
        rotation::check(self, b, &fx, &turned);
        crate::cycle_words::code_in_cycle(self, b);
        crate::block_words::check(self, b, &fx);
        crate::axis_word::check(self, b);
        crate::offset_number::check(self, b);
        if fx.skip {
            crate::skip::check(self, b);
        }
        self.motion(b, &fx);
        if fx.end {
            self.state.end_program();
        }
    }

    fn motion(&mut self, b: &Block, fx: &Effects) {
        if fx.dwell && self.binding.dwell_takes_x.is_some() {
            return;
        }
        if let Some(c) = fx.unread.filter(|_| has_geometry(b)) {
            let code = fmt_num(c.1);
            let why = format!("G{code} with axis or arc words: this checker does not follow it");
            self.report.skip(b.line, why);
            self.state.forget_motion(fx);
            return;
        }
        if fx.takes_motion(b) {
            self.state.forget_motion(fx);
        }
        if fx.machine {
            crate::machine_move::check(self, b, fx);
            return;
        }
        if let Some(user) = fx.axis_user {
            if user == g(280) || user == g(300) {
                self.first_motion(b.line, true);
                self.state.pos = [None; 3];
            } else {
                self.forget_axes(b);
            }
            return;
        }
        if fx.skip && has_axis(b) {
            // G31: a one-shot probe move at the feed rate; the modal motion stays as it was.
            self.first_motion(b.line, false);
            self.feed(b, g(310), fx);
            self.tool_probed = true;
            self.list_transform(b.line);
            crate::travel::point(self, b.line, self.state.target(b));
            self.state.pos = [None; 3];
            return;
        }
        let arc_mode = matches!(self.state.motion, Mode::Set(c) if c == g(20) || c == g(30));
        let arc_words = ['I', 'J', 'K', 'R'].iter().any(|l| b.has(*l));
        let moves = has_axis(b) || (arc_mode && (arc_words || fx.motion_code.is_some()));
        let Mode::Set(mode) = self.state.motion else {
            if moves {
                self.report
                    .skip(b.line, "axis words with no known motion mode");
                // It may be a cycle, which also moves its drilling axis.
                self.state.forget_drill_axis();
                self.forget_axes(b);
            }
            return;
        };
        if mode == g(800) {
            if has_axis(b) {
                self.with_rules(
                    |r| matches!(r, Rule::AxisAfterCancel { .. }),
                    |cx, r| {
                        cx.emit(
                            r,
                            "axis-after-cancel",
                            b.line,
                            "axis words after G80 with no motion code".into(),
                        )
                    },
                );
            }
            return;
        }
        if is_cycle(mode) {
            crate::cycle_words::check(self, b, mode, fx);
        }
        if is_cycle(mode) && fx.motion_code.is_some() && !has_axis(b) {
            self.with_rules(
                |r| matches!(r, Rule::CycleAxisWord { .. }),
                |cx, r| {
                    cx.emit(
                        r,
                        "cycle-axis-word",
                        b.line,
                        "canned cycle block with no X, Y or Z word".into(),
                    )
                },
            );
            return;
        }
        if crate::probe::is_probe_mode(mode) {
            crate::probe::check_words(self, b, mode, fx.motion_code.is_some());
        }
        if !moves {
            return;
        }
        self.first_motion(b.line, false);
        let transformed = self.list_transform(b.line);
        let feed_move = mode == g(10) || mode == g(20) || mode == g(30) || is_cycle(mode);
        let probe = crate::probe::is_probe_mode(mode);
        if feed_move || probe {
            self.feed(b, mode, fx);
        }
        if probe {
            self.tool_probed = true;
            crate::probe::check(self, b, mode, transformed);
            // A probe move stops where it touches: the end position is not known.
            crate::travel::point(self, b.line, self.state.target(b));
            self.state.pos = [None; 3];
            return;
        }
        if is_sync(mode) {
            self.report.checked.feed_moves += 1;
            crate::travel::sync_feed_max(self, b.line, mode);
        }
        if feed_move || is_sync(mode) {
            self.spindle(b, mode);
            self.length_after_change(b.line);
        }
        if is_cycle(mode) {
            crate::cycle::check(self, b, mode, fx);
            return;
        }
        let target = self.state.target(b);
        if !transformed && (mode == g(20) || mode == g(30)) {
            crate::arc_checks::check(self, b, mode == g(20), target);
        } else {
            crate::travel::point(self, b.line, target);
        }
        self.state.pos = target;
        if mode == g(331) {
            // A rigid tap reverses out of the hole: it does not stay at its end point.
            self.forget_axes(b);
        }
    }

    /// Lists a move whose position is not checked because a coordinate transform is, or may be,
    /// active. Returns whether it did.
    fn list_transform(&mut self, line: usize) -> bool {
        let why = self.state.transforms.reason();
        let listed = why.is_some();
        if let Some(why) = why {
            self.report.skip(line, why);
        }
        listed
    }

    /// The position of each axis named in the block is unknown after it.
    pub(crate) fn forget_axes(&mut self, b: &Block) {
        for (p, a) in self.state.pos.iter_mut().zip(AXES) {
            if b.has(a) {
                *p = None;
            }
        }
    }

    /// Calls `f` for each rule that `pick` selects.
    pub fn with_rules(
        &mut self,
        pick: impl Fn(&Rule) -> bool,
        mut f: impl FnMut(&mut Self, &Rule),
    ) {
        let b: &'a Binding = self.binding;
        for r in b.rules.iter().filter(|r| pick(r)) {
            f(self, r);
        }
    }

    fn modal_groups(&mut self, b: &Block) {
        let block_codes: Vec<Code> = b.words.iter().filter_map(|w| w.code()).collect();
        let hits: Vec<(&'a Rule, Vec<String>)> = self
            .rules()
            .filter(|(r, _)| matches!(r, Rule::ModalGroup { .. }))
            .filter_map(|(r, codes)| {
                let found: Vec<String> = block_codes
                    .iter()
                    .filter(|c| codes.contains(c))
                    .map(|c| format!("{}{}", c.0, fmt_num(c.1)))
                    .collect();
                (found.len() > 1).then_some((r, found))
            })
            .collect();
        for (r, found) in hits {
            if let Rule::ModalGroup { group, .. } = r {
                let msg = format!(
                    "{} in one block: both in modal group {group}",
                    found.join(" and ")
                );
                self.emit(r, "modal-group", b.line, msg);
            }
        }
    }
}

/// `830` as `83`, `591` as `59.1`.
pub fn fmt_num(n: i64) -> String {
    if n % 10 == 0 {
        (n / 10).to_string()
    } else {
        format!("{}.{}", n / 10, n % 10)
    }
}
