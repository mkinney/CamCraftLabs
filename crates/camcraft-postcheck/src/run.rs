//! The walk over a program: applies each block to the modal state and runs the checks of the
//! control's binding at the points where the control would refuse or depend on machine state.
//! Execution order of a block from RS-274/NGC (NIST IR 6556) section 3.8; our own code.

use camcraft_nclint::token::{Block, Code, parse_code};

use crate::Error;
use crate::binding::{Binding, Rule, Severity};
use crate::limits::Limits;
use crate::report::{Category, Cite, Coverage, Finding, Report};
use crate::state::{Effects, State, g, has_axis, is_cycle};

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
    /// Nesting depth of O-word conditions and loops.
    flow: Vec<(String, bool)>,
    pub(crate) limit_hits: [[usize; 2]; 3],
    pub(crate) speed_reported: bool,
    pub(crate) feed_max_reported: bool,
}

fn rule_codes(r: &Rule) -> &[String] {
    match r {
        Rule::ModalGroup { codes, .. }
        | Rule::CycleWords { codes, .. }
        | Rule::PeckPositive { codes, .. }
        | Rule::SpindleForCycle { codes, .. } => codes,
        _ => &[],
    }
}

impl<'a> Ctx<'a> {
    pub fn new(binding: &'a Binding, limits: Option<&'a Limits>) -> Result<Self, Error> {
        let mut codes = Vec::with_capacity(binding.rules.len());
        for r in &binding.rules {
            let parsed: Result<Vec<Code>, String> =
                rule_codes(r).iter().map(|c| parse_code(c)).collect();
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
            state: State::new(binding.arc_centre_absolute_at_start),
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
            limit_hits: [[0; 2]; 3],
            speed_reported: false,
            feed_max_reported: false,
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
        if b.is_macro {
            self.flow(b);
            self.report.skip(b.line, "macro statement, not evaluated");
            return;
        }
        if !self.flow.is_empty() {
            // Inside an O-word branch or loop: whether it runs depends on values that this
            // checker does not evaluate, so its blocks (a conditional M2, a message) are skipped.
            self.report
                .skip(b.line, "inside an O-word condition or loop, not evaluated");
            return;
        }
        self.modal_groups(b);
        let comp_before = self.state.comp;
        let fx = self.state.apply_modes(b);
        if fx.tool_change {
            self.tool_change(b, comp_before);
        }
        if fx.has_f {
            self.feed_reported = false;
        }
        if b.has('S') {
            crate::travel::speed(self, b.line, b);
        }
        if let Some(mc) = fx.motion_code {
            let was_cycle = self.state.motion.is_some_and(is_cycle);
            self.state.motion = Some(mc);
            if !is_cycle(mc) || !was_cycle {
                self.state.cycle = Default::default();
            }
        }
        self.motion(b, &fx);
        if fx.end {
            self.state.end_program();
        }
    }

    /// Follows the nesting of O-word `if`, `while`, `do` and `repeat` (LinuxCNC O-codes).
    fn flow(&mut self, b: &Block) {
        let t = b.text.to_ascii_uppercase();
        if !t.starts_with('O') {
            return;
        }
        let mut parts = t.split_whitespace();
        let label = parts.next().unwrap_or("").to_string();
        let open_do = self
            .flow
            .last()
            .is_some_and(|(l, is_do)| *is_do && *l == label);
        match parts.next().unwrap_or("") {
            // `oN while` closes the `oN do` above it; otherwise it opens a loop.
            "WHILE" if open_do => {
                self.flow.pop();
            }
            "IF" | "WHILE" | "REPEAT" => self.flow.push((label, false)),
            "DO" => self.flow.push((label, true)),
            "ENDIF" | "ENDWHILE" | "ENDREPEAT" => {
                self.flow.pop();
            }
            _ => {}
        }
    }

    fn motion(&mut self, b: &Block, fx: &Effects) {
        if fx.machine {
            self.first_motion(b.line, true);
            for (i, a) in crate::state::AXES.iter().enumerate() {
                if b.has(*a) {
                    self.state.pos[i] = None;
                }
            }
            return;
        }
        if let Some(user) = fx.axis_user {
            if user == g(280) || user == g(300) {
                self.first_motion(b.line, true);
                self.state.pos = [None; 3];
            } else {
                for (i, a) in crate::state::AXES.iter().enumerate() {
                    if b.has(*a) {
                        self.state.pos[i] = None;
                    }
                }
            }
            return;
        }
        if fx.skip && has_axis(b) {
            // G31: a one-shot probe move at the feed rate; the modal motion stays as it was.
            self.first_motion(b.line, false);
            self.report.checked.feed_moves += 1;
            self.feed(b, g(310), fx);
            self.tool_probed = true;
            crate::travel::point(self, b.line, self.state.target(b));
            self.state.pos = [None; 3];
            return;
        }
        let arc_mode = matches!(self.state.motion, Some(c) if c == g(20) || c == g(30));
        let arc_words = ['I', 'J', 'K', 'R'].iter().any(|l| b.has(*l));
        let moves = has_axis(b) || (arc_mode && (arc_words || fx.motion_code.is_some()));
        let Some(mode) = self.state.motion else {
            if moves {
                self.report
                    .skip(b.line, "axis words with no motion mode set");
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
        if !moves {
            return;
        }
        self.first_motion(b.line, false);
        let feed_move = mode == g(10) || mode == g(20) || mode == g(30) || is_cycle(mode);
        let probe = (382..=385).contains(&mode.1) && mode.0 == 'G';
        if feed_move || probe {
            self.report.checked.feed_moves += 1;
            self.feed(b, mode, fx);
        }
        if probe {
            self.tool_probed = true;
            // A probe move stops where it touches: the end position is not known.
            crate::travel::point(self, b.line, self.state.target(b));
            self.state.pos = [None; 3];
            return;
        }
        if feed_move {
            self.spindle(b, mode);
            self.length_after_change(b.line);
        }
        if is_cycle(mode) {
            crate::cycle::check(self, b, mode, fx);
            return;
        }
        let target = self.state.target(b);
        if mode == g(20) || mode == g(30) {
            crate::arc_checks::check(self, b, mode == g(20), target);
        } else {
            crate::travel::point(self, b.line, target);
        }
        if mode == g(10) || mode == g(0) || mode == g(20) || mode == g(30) {
            crate::travel::feed_max(self, b.line, mode);
        }
        self.state.pos = target;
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
