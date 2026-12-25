//! The interpreter: reads a program block by block, in the order of execution that
//! RS-274 (NIST RS274NGC, public) defines, and applies the rules that ncfacts gives.
//! Provenance: NIST RS274NGC interpreter description (public); the rules of the
//! control come from `Rules` (ncfacts). The seeded rs274 comparison checks the result.

use findings::Severity;
use nc_lint::token::{Block, tokenize};
use nc_lint::unread::{LINE_ENDS, lone_return};

use crate::issue::{Blend, Event, EventKind, Frame, Issue, Move, MoveKind, Outcome, Run};
use crate::machine::{Basis, Machine};
use crate::rules::{Cite, Code, Rules};
use crate::travel::NO_SPAN;

/// Axis letters in the order X Y Z A B C.
pub const AXES: [char; 6] = ['X', 'Y', 'Z', 'A', 'B', 'C'];

/// Whether the run goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Go,
    Stop,
}

/// The modal state of the control.
#[derive(Debug, Clone)]
pub struct State {
    pub inch: bool,
    /// The program has set its units (G20 or G21); before that `inch` is only assumed.
    pub units_set: bool,
    pub plane: i64,
    pub absolute: bool,
    pub arc_absolute: bool,
    pub inverse_time: bool,
    pub comp: bool,
    pub tlo: bool,
    pub work: i64,
    /// The work offset in force with the P of G54.1 (zero for the others).
    pub wcs: (i64, i64),
    pub path: i64,
    pub retract_r: bool,
    pub motion: Option<Code>,
    pub pos: [f64; 6],
    /// What X, Y and Z of `pos` are measured from, and the same for the next end point.
    pub frame: [Frame; 3],
    pub next_frame: [Frame; 3],
    /// The axes that cutter compensation holds away from `pos`, and the same for the next
    /// end point.
    pub beside: [bool; 3],
    pub next_beside: [bool; 3],
    pub feed: f64,
    pub speed: f64,
    pub spindle: i64,
    pub coolant: bool,
    pub tool_sel: i64,
    pub tool: i64,
    /// Sticky P and Q of the canned cycles.
    pub cycle_p: f64,
    /// How corners are run (set by G61, G61.1, G64).
    pub blend: Blend,
}

/// The path mode before the program sets one: no fact gives the mode at power-up.
pub const START_BLEND: &str =
    "no path mode (G61, G61.1 or G64) set yet: the facts do not give the mode at program start";

impl Default for State {
    fn default() -> Self {
        State {
            inch: false,
            units_set: false,
            plane: 170,
            absolute: true,
            arc_absolute: false,
            inverse_time: false,
            comp: false,
            tlo: false,
            work: 540,
            wcs: (540, 0),
            path: 640,
            retract_r: false,
            motion: None,
            pos: [0.0; 6],
            frame: [Frame::Start; 3],
            next_frame: [Frame::Start; 3],
            beside: [false; 3],
            next_beside: [false; 3],
            feed: 0.0,
            speed: 0.0,
            spindle: 50,
            coolant: false,
            tool_sel: 0,
            tool: 0,
            cycle_p: 0.0,
            blend: Blend::Unknown(START_BLEND.to_string()),
        }
    }
}

impl State {
    /// Something moved the machine to a place that no fact gives.
    pub(crate) fn lose_position(&mut self) {
        self.frame = [Frame::Unknown; 3];
        self.next_frame = self.frame;
    }
}

/// The simulator for one program.
pub struct Sim<'a> {
    pub rules: &'a Rules,
    pub machine: &'a Machine,
    pub st: State,
    pub run: Run,
    pub span: [(f64, f64); 3],
    pub span_flagged: [bool; 3],
}

/// Runs a program through the interpreter.
pub fn simulate(text: &str, rules: &Rules, machine: &Machine) -> Run {
    let mut sim = Sim {
        rules,
        machine,
        st: State::default(),
        run: Run {
            outcome: Outcome::Accepted,
            issues: Vec::new(),
            moves: Vec::new(),
            events: Vec::new(),
            not_simulated: None,
            not_checked: Vec::new(),
            moves_without_units: 0,
            final_modal: Vec::new(),
        },
        span: NO_SPAN,
        span_flagged: [false; 3],
    };
    if lone_return(text) {
        sim.run.not_checked.push((1, LINE_ENDS.to_string()));
    }
    let blocks = tokenize(text);
    if let Some((max, cite)) = &rules.limits.program_lines
        && blocks.len() > *max
    {
        let line = *max + 1;
        sim.refuse_at(
            line,
            "",
            "NS-LIMIT-LINES",
            format!("program has {} lines", blocks.len()),
            "the control reads at most this many lines of a program".to_string(),
            Some(cite.clone()),
        );
        return sim.finish();
    }
    for b in &blocks {
        if sim.exec(b) == Flow::Stop {
            break;
        }
    }
    sim.finish()
}

impl Sim<'_> {
    fn finish(mut self) -> Run {
        self.run.final_modal = self.modal_words();
        if self.run.outcome == Outcome::Accepted && self.run.moves.is_empty() {
            let why = "the program has no move, so nothing was checked";
            self.run.not_checked.push((1, why.to_string()));
        }
        self.run
    }

    fn modal_words(&self) -> Vec<String> {
        let s = &self.st;
        let g = |c: i64| format!("G{}", c as f64 / 10.0);
        vec![
            format!(
                "units={}",
                match (s.units_set, s.inch) {
                    (false, _) => "not set",
                    (true, true) => "G20",
                    (true, false) => "G21",
                }
            ),
            format!("plane={}", g(s.plane)),
            format!("distance={}", if s.absolute { "G90" } else { "G91" }),
            format!("feed_mode={}", if s.inverse_time { "G93" } else { "G94" }),
            format!("comp={}", if s.comp { "on" } else { "G40" }),
            format!("tool_length={}", if s.tlo { "G43" } else { "G49" }),
            format!("work={}", g(s.work)),
            format!("tool={}", s.tool),
            format!("spindle=M{}", s.spindle / 10),
            format!("coolant={}", if s.coolant { "on" } else { "off" }),
            format!("motion={}", s.motion.map_or("none".into(), |m| g(m.1))),
        ]
    }

    pub(crate) fn refuse_at(
        &mut self,
        line: usize,
        block: &str,
        rule: &str,
        what: String,
        why: String,
        cite: Option<Cite>,
    ) -> Flow {
        let basis = cite
            .is_none()
            .then(|| "RS-274 / NIST RS274NGC (public standard)".to_string());
        self.run.issues.push(Issue {
            line,
            block: block.to_string(),
            rule_id: rule.to_string(),
            what,
            why,
            severity: Severity::WillFail,
            refusal: true,
            measured: None,
            cite,
            basis,
            basis_page: None,
            fix: None,
        });
        self.run.outcome = Outcome::Refused;
        Flow::Stop
    }

    pub(crate) fn refuse(
        &mut self,
        b: &Block,
        rule: &str,
        what: String,
        why: String,
        cite: Option<Cite>,
    ) -> Flow {
        self.refuse_at(b.line, &b.text, rule, what, why, cite)
    }

    pub(crate) fn not_sim(&mut self, b: &Block, reason: String) -> Flow {
        self.run.outcome = Outcome::NotSimulated;
        self.run.not_simulated = Some((b.line, reason));
        Flow::Stop
    }

    /// A finding that does not stop the run (a machine limit). Repeats of the
    /// same rule with the same text are listed once. `value` is the machine value that
    /// sets the limit (a key of `SOURCED_VALUES`): the finding takes its source and page.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn note_with(
        &mut self,
        b: &Block,
        value: &str,
        rule: &str,
        sev: Severity,
        what: String,
        why: &str,
        measured: Option<(String, String)>,
        fix: Option<String>,
    ) {
        if self
            .run
            .issues
            .iter()
            .any(|i| i.rule_id == rule && i.what == what)
        {
            return;
        }
        let (source, basis, page) = self.machine.source_of(value);
        self.run.issues.push(Issue {
            line: b.line,
            block: b.text.clone(),
            rule_id: rule.to_string(),
            what,
            why: why.to_string(),
            severity: sev,
            refusal: false,
            measured,
            cite: None,
            basis: Some(source.to_string()),
            basis_page: page.filter(|_| basis == Basis::Manual),
            fix,
        });
    }

    fn exec(&mut self, b: &Block) -> Flow {
        if b.is_percent {
            return Flow::Go;
        }
        if b.is_macro {
            return self.not_sim(
                b,
                "macro statement (O-word, #parameter or expression)".to_string(),
            );
        }
        if let Some((_, w)) = b.format_issues.first() {
            let what = format!("malformed word `{w}`");
            return self.refuse(
                b,
                "NS-WORD-FORMAT",
                what,
                "a word is an address letter followed by a number".to_string(),
                None,
            );
        }
        if let Some(f) = self.check_block_limits(b) {
            return f;
        }
        let codes: Vec<Code> = b.codes('G').chain(b.codes('M')).collect();
        for &code in &codes {
            if let Some(f) = self.check_support(b, code) {
                return f;
            }
        }
        if let Some(f) = self.check_groups(b, &codes) {
            return f;
        }
        if let Some(f) = self.check_needs(b, &codes) {
            return f;
        }
        self.execute(b)
    }

    pub(crate) fn push_move(
        &mut self,
        line: usize,
        kind: MoveKind,
        end: [f64; 6],
        arc: Option<([f64; 3], bool)>,
    ) {
        self.run.moves.push(Move {
            line,
            kind,
            start: self.st.pos,
            end,
            feed: self.st.feed,
            inverse_time: self.st.inverse_time,
            arc,
            inch: self.st.inch,
            plane: self.st.plane,
            blend: self.st.blend.clone(),
            home: false,
            start_frame: self.st.frame,
            end_frame: self.st.next_frame,
            beside_path: self.st.comp
                || self.st.beside.contains(&true)
                || self.st.next_beside.contains(&true),
        });
        self.st.pos = end;
        self.st.frame = self.st.next_frame;
        self.st.beside = self.st.next_beside;
    }

    /// Records a dwell, tool change, spindle start or stop after the moves so far.
    pub(crate) fn event(&mut self, line: usize, kind: EventKind) {
        self.run.events.push(Event {
            line,
            after_move: self.run.moves.len(),
            kind,
        });
    }
}

/// `G1`, `G91.1`, `M6` from a code.
pub fn code_name(c: Code) -> String {
    let n = c.1 as f64 / 10.0;
    if c.1 % 10 == 0 {
        format!("{}{}", c.0, c.1 / 10)
    } else {
        format!("{}{n}", c.0)
    }
}
