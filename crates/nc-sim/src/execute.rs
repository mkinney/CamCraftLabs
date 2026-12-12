//! Execution of one block: F, S, T, M6, spindle, coolant, dwell, modes, home,
//! motion, program end, in the order of RS274NGC. Provenance: NIST RS274NGC
//! "order of execution" (public); rule texts come from ncfacts via `Rules`.

use findings::Severity;
use nc_lint::token::Block;

use crate::interp::{AXES, Flow, Sim, code_name};
use crate::issue::EventKind;
use crate::rules::Code;

/// G codes that the simulator models; a documented code outside this list is "not simulated".
const MODELLED_G: &[i64] = &[
    0, 10, 20, 30, 40, 170, 180, 190, 200, 210, 400, 410, 420, 430, 490, 530, 540, 550, 560, 570,
    580, 590, 591, 592, 593, 610, 611, 640, 730, 800, 810, 820, 830, 840, 850, 860, 890, 900, 901,
    910, 911, 930, 940, 980, 990, 280, 300, 541, 382, 383, 384, 385,
];
const MODELLED_M: &[i64] = &[0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 300];

impl Sim<'_> {
    pub(crate) fn execute(&mut self, b: &Block) -> Flow {
        let codes: Vec<Code> = b.codes('G').chain(b.codes('M')).collect();
        for &c in &codes {
            let ok = if c.0 == 'G' {
                MODELLED_G.contains(&c.1)
            } else {
                MODELLED_M.contains(&c.1)
            };
            if !ok {
                return self.not_sim(b, format!("{}: documented, not modelled yet", code_name(c)));
            }
        }
        let has = |n: i64| codes.contains(&('G', n));
        let hasm = |n: i64| codes.contains(&('M', n));
        // Feed mode first: it decides what F means.
        if has(930) {
            self.st.inverse_time = true;
        }
        if has(940) {
            self.st.inverse_time = false;
        }
        if let Some(f) = num(b, 'F') {
            self.st.feed = f;
        }
        if let Some(s) = num(b, 'S') {
            self.st.speed = s;
        }
        if let Some(f) = self.tool_words(b, hasm(60)) {
            return f;
        }
        if hasm(60) {
            self.event(b.line, EventKind::ToolChange);
            self.st.lose_position(); // the change moves the machine; no fact says where it ends
        }
        let was = self.st.spindle;
        if hasm(30) {
            self.st.spindle = 30;
        }
        if hasm(40) {
            self.st.spindle = 40;
        }
        if hasm(50) {
            self.st.spindle = 50;
        }
        if hasm(70) || hasm(80) {
            self.st.coolant = true;
        }
        if hasm(90) {
            self.st.coolant = false;
        }
        self.spindle_event(b, was);
        self.spindle_limits(b);
        if has(40) {
            match num(b, 'P') {
                Some(p) if p < 0.0 => {
                    let cite = self.rules.alarm(('G', 40), "negative").cloned();
                    return self.refuse(
                        b,
                        "NS-DWELL-NEGATIVE",
                        format!("dwell P{p} is negative"),
                        "a dwell time cannot be negative".to_string(),
                        cite,
                    );
                }
                Some(p) => self.dwell_event(b.line, ('G', 40), p),
                None => {}
            }
        }
        if let Some(f) = self.modes(b, &codes) {
            return f;
        }
        if has(100) {
            // G10 L1 sets a tool table entry (no position changes); L2 and L20 move the work offsets.
            if !matches!(num(b, 'L'), Some(l) if l == 1.0) {
                return self.not_sim(
                    b,
                    "G10 changes work offsets: positions need offset tracking".to_string(),
                );
            }
        }
        let motion = self.motion_code(b, &codes);
        let r = match (has(280) || has(300), has(530), motion) {
            (true, _, _) => self.home(b, if has(280) { 'G' } else { 'H' }),
            (false, _, Some(m)) => self.do_motion(b, m, has(530)),
            (false, true, None) => {
                let cite = self.rules.alarm(('G', 530), "g00 or g01").cloned();
                self.refuse(
                    b,
                    "NS-G53-MOTION",
                    "G53 without G0 or G1 active".to_string(),
                    "G53 moves in machine coordinates only together with G0 or G1".to_string(),
                    cite,
                )
            }
            (false, false, None) => {
                if AXES.iter().any(|a| b.has(*a)) {
                    let cite = self.rules.alarm(('G', 800), "axis words").cloned();
                    self.refuse(
                        b,
                        "NS-AXIS-NO-MOTION",
                        "axis words with no motion code active".to_string(),
                        "axis words need a motion code (G0, G1, ...) in the block or in force"
                            .to_string(),
                        cite,
                    )
                } else {
                    Flow::Go
                }
            }
        };
        if r == Flow::Stop {
            return r;
        }
        if hasm(0) || hasm(10) {
            self.event(b.line, EventKind::OperatorStop);
        }
        if hasm(20) || hasm(300) {
            self.st.spindle = 50;
            self.st.coolant = false;
            self.st.comp = false;
            return Flow::Stop; // program end; the outcome stays Accepted
        }
        Flow::Go
    }

    fn tool_words(&mut self, b: &Block, change: bool) -> Option<Flow> {
        if let Some(t) = num(b, 'T') {
            let max = self.rules.limits.tool_max.clone();
            if let Some((max, cite)) = max
                && (t < 0.0 || t.fract() != 0.0 || t as i64 > max)
            {
                return Some(self.refuse(
                    b,
                    "NS-TOOL-RANGE",
                    format!("T{t} is outside the tool numbers of the control"),
                    format!("tool numbers run from 0 to {max}"),
                    Some(cite),
                ));
            }
            self.st.tool_sel = t as i64;
        }
        if change {
            self.st.tool = self.st.tool_sel;
            let pockets = self.machine.changer.pockets;
            if self.st.tool > pockets && self.st.tool != 0 {
                let t = self.st.tool;
                self.note_with(
                    b,
                    "changer.pockets",
                    "NS-TOOL-POCKET",
                    Severity::Note,
                    format!("T{t} has no pocket in the tool changer"),
                    "the changer of this machine has fewer pockets than this tool number; load the tool by hand or keep it out of the changer",
                    None,
                    None,
                );
            }
        }
        None
    }

    fn spindle_limits(&mut self, b: &Block) {
        let running = matches!(self.st.spindle, 30 | 40);
        if !running {
            return;
        }
        let (min, max, s) = (
            self.machine.spindle.min_rpm,
            self.machine.spindle.max_rpm,
            self.st.speed,
        );
        if s > max {
            self.note_with(
                b,
                "spindle.max_rpm",
                "NS-RPM-MAX",
                Severity::Costly,
                format!("spindle speed S{s} is above the machine maximum"),
                "the machine cannot turn the spindle faster than its maximum",
                Some((format!("S{s} rpm"), format!("{max} rpm maximum"))),
                Some(format!("lower S to at most {max}")),
            );
        } else if s > 0.0 && s < min {
            self.note_with(
                b,
                "spindle.min_rpm",
                "NS-RPM-MIN",
                Severity::Costly,
                format!("spindle speed S{s} is below the machine minimum"),
                "the machine cannot turn the spindle slower than its minimum",
                Some((format!("S{s} rpm"), format!("{min} rpm minimum"))),
                Some(format!("raise S to at least {min}")),
            );
        }
    }

    fn modes(&mut self, b: &Block, codes: &[Code]) -> Option<Flow> {
        let has = |n: i64| codes.contains(&('G', n));
        let was_inch = self.st.inch;
        if has(200) {
            self.st.inch = true;
        }
        if has(210) {
            self.st.inch = false;
        }
        if was_inch != self.st.inch {
            let k = if self.st.inch { 1.0 / 25.4 } else { 25.4 };
            for p in self.st.pos.iter_mut().take(3) {
                *p *= k;
            }
            self.st.feed *= k;
            for s in self.span.iter_mut() {
                s.0 *= k;
                s.1 *= k;
            }
            // No fact says which units such an F is in, so it is never guessed.
            if num(b, 'F').is_some() {
                return Some(self.not_sim(
                    b,
                    "F in a block that changes units (G20/G21): the facts do not say which units it is in"
                        .to_string(),
                ));
            }
        }
        for &p in &[170, 180, 190] {
            if has(p) {
                self.st.plane = p;
            }
        }
        for &p in &[900, 910] {
            if has(p) {
                self.st.absolute = p == 900;
            }
        }
        for &p in &[901, 911] {
            if has(p) {
                self.st.arc_absolute = p == 901;
            }
        }
        for &p in &[980, 990] {
            if has(p) {
                self.st.retract_r = p == 990;
            }
        }
        for &p in &[540, 550, 560, 570, 580, 590, 591, 592, 593] {
            if has(p) {
                if self.st.comp {
                    let cite = self
                        .rules
                        .alarm(('G', 540), "cutter radius compensation")
                        .cloned();
                    return Some(
                        self.refuse(
                            b,
                            "NS-WCS-COMP",
                            format!("{} while cutter compensation is on", code_name(('G', p))),
                            "the work coordinate system cannot change while compensation is on"
                                .to_string(),
                            cite,
                        ),
                    );
                }
                self.st.work = p;
                self.st.wcs = (p, 0);
            }
        }
        for &p in &[610, 611, 640] {
            if has(p) {
                self.st.path = p;
                self.set_path_mode(b, p);
            }
        }
        if has(490) {
            self.st.tlo = false;
        }
        if has(430) {
            let max = self.rules.limits.tool_max.as_ref().map(|m| m.0);
            if let Some(h) = num(b, 'H')
                && (h < 0.0 || h.fract() != 0.0 || max.is_some_and(|m| h as i64 > m))
            {
                let cite = self.rules.alarm(('G', 430), "non-integer").cloned();
                return Some(self.refuse(
                    b,
                    "NS-G43-H",
                    format!("G43 H{h} is not a valid tool number"),
                    "H must be a whole tool number that the control has".to_string(),
                    cite,
                ));
            }
            self.st.tlo = true;
        }
        if has(400) {
            self.st.comp = false;
        }
        if has(410) || has(420) {
            let code = if has(410) { ('G', 410) } else { ('G', 420) };
            let d = num(b, 'D');
            let bad = match d {
                Some(d) => d == 0.0 || d.fract() != 0.0 || d < 0.0,
                None => self.st.tool == 0,
            };
            if bad {
                let cite = self.rules.alarm(code, "zero or not a valid").cloned();
                return Some(
                    self.refuse(
                        b,
                        "NS-COMP-D",
                        format!("{} with a zero or invalid D", code_name(code)),
                        "cutter compensation needs a valid tool number in D (or a tool loaded)"
                            .to_string(),
                        cite,
                    ),
                );
            }
            if self.st.comp {
                let cite = self.rules.alarm(code, "already on").cloned();
                return Some(self.refuse(
                    b,
                    "NS-COMP-ON",
                    format!("{} while compensation is already on", code_name(code)),
                    "cancel compensation with G40 before it is turned on again".to_string(),
                    cite,
                ));
            }
            self.st.comp = true;
        }
        if has(541) {
            let max = self.rules.limits.work_offset_max.clone();
            if let (Some(p), Some((max, cite))) = (num(b, 'P'), max)
                && (p < 1.0 || p as i64 > max)
            {
                return Some(self.refuse(
                    b,
                    "NS-G541-P",
                    format!("G54.1 P{p} is outside 1 to {max}"),
                    format!("the control has {max} extra work offsets"),
                    Some(cite),
                ));
            }
            self.st.wcs = (541, num(b, 'P').unwrap_or(0.0) as i64);
        }
        None
    }

    fn motion_code(&mut self, b: &Block, codes: &[Code]) -> Option<Code> {
        let explicit = codes
            .iter()
            .find(|c| {
                c.0 == 'G' && matches!(c.1, 0 | 10 | 20 | 30 | 730 | 800 | 810..=899 | 382..=385)
            })
            .copied();
        // G10 (100) and G4 (40) are not motions; G10 is in the 0..=899 range by value only.
        let explicit = explicit.filter(|c| c.1 != 100);
        if let Some(c) = explicit {
            self.st.motion = if c.1 == 800 { None } else { Some(c) };
            if c.1 == 800 {
                return None;
            }
            return Some(c);
        }
        if AXES.iter().any(|a| b.has(*a)) {
            self.st.motion
        } else {
            None
        }
    }
}

/// The value of the first word with this letter.
pub fn num(b: &Block, letter: char) -> Option<f64> {
    b.word(letter).and_then(|w| w.value)
}
