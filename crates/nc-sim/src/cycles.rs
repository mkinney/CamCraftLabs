//! Canned cycles G73, G81 to G86 and G89 (XY plane, absolute distances, retract
//! to the R plane or the start height). Provenance: NIST RS274NGC section on
//! canned cycles (public); the peck clearance is a machine value (machine file).

use nc_lint::token::Block;

use crate::execute::num;
use crate::interp::{Flow, Sim, code_name};
use crate::issue::{EventKind, MoveKind};
use crate::rules::Code;

impl Sim<'_> {
    pub(crate) fn cycle(&mut self, b: &Block, m: Code) -> Flow {
        let name = code_name(m);
        if self.st.plane != 170 || !self.st.absolute {
            return self.not_sim(
                b,
                format!("{name} outside the XY plane or in incremental mode"),
            );
        }
        if let Some(l) = num(b, 'L')
            && l != 1.0
        {
            return self.not_sim(b, format!("{name} with a repeat count L{l}"));
        }
        let (Some(z), Some(r)) = (num(b, 'Z'), num(b, 'R')) else {
            return self.not_sim(
                b,
                format!("{name} without Z and R in the block (sticky values are not modelled)"),
            );
        };
        if let Some(p) = num(b, 'P') {
            self.st.cycle_p = p;
        }
        for (n, cite) in self.rules.needs.get(&m).cloned().unwrap_or_default() {
            if let crate::rules::Need::Letter(l) = n
                && !b.has(l)
            {
                return self.refuse(
                    b,
                    "NS-WORD-MISSING",
                    format!("{name} without {l}"),
                    format!("{name} needs a {l} word"),
                    Some(cite),
                );
            }
        }
        let q = num(b, 'Q');
        if matches!(m.1, 730 | 830) && q.is_none() {
            // Facts that do not make Q a required word give no peck depth either.
            return self.not_sim(
                b,
                format!("{name} without Q (no peck depth; sticky values are not modelled)"),
            );
        }
        if matches!(m.1, 730 | 830)
            && let Some(q) = q
            && q <= 0.0
        {
            let cite = self.rules.alarm(m, "negative or zero").cloned();
            return self.refuse(
                b,
                "NS-CYCLE-Q",
                format!("{name} with Q{q}"),
                "the peck depth must be larger than zero".to_string(),
                cite,
            );
        }
        if m.1 == 860 && self.st.spindle == 50 {
            let cite = self.rules.alarm(m, "spindle is not turning").cloned();
            return self.refuse(
                b,
                "NS-CYCLE-SPINDLE",
                "G86 with the spindle stopped".to_string(),
                "the boring cycle needs the spindle turning before it starts".to_string(),
                cite,
            );
        }
        if let Some(f) = self.need_cycle_feed(b, m) {
            return f;
        }
        self.st.next_frame = self.cycle_frame();
        let start = self.st.pos;
        let x = num(b, 'X').unwrap_or(start[0]);
        let y = num(b, 'Y').unwrap_or(start[1]);
        let clear = if self.st.retract_r {
            r
        } else {
            start[2].max(r)
        };
        let mut p = start;
        if start[2] < r {
            p[2] = r;
            self.emit(b, MoveKind::Traverse, p, None, true);
        }
        self.set_beside(b, false);
        p[0] = x;
        p[1] = y;
        self.emit(b, MoveKind::Traverse, p, None, true);
        if p[2] > r {
            p[2] = r;
            self.emit(b, MoveKind::Traverse, p, None, true);
        }
        let at = |z: f64| [x, y, z, p[3], p[4], p[5]];
        let k = self.machine.to_program(self.st.inch);
        let gap = self.machine.cycles.peck_clearance * k;
        // Bottom dwell (G82, G84, G86, G89), G84 spindle reversal and G86 spindle stop
        // and restart are recorded for the cycle time; the path does not change.
        let dwell = self.st.cycle_p;
        match m.1 {
            810 | 820 | 860 => {
                self.emit(b, MoveKind::Feed, at(z), None, true);
                if m.1 != 810 {
                    self.dwell_event(b.line, m, dwell);
                }
                self.emit(b, MoveKind::Traverse, at(clear), None, true);
                if m.1 == 860 {
                    self.event(b.line, EventKind::SpindleStart);
                }
            }
            840 | 850 | 890 => {
                self.emit(b, MoveKind::Feed, at(z), None, true);
                if m.1 == 840 {
                    self.event(b.line, EventKind::SpindleReverse);
                }
                if m.1 != 850 {
                    self.dwell_event(b.line, m, dwell);
                }
                self.emit(b, MoveKind::Feed, at(r), None, true);
                if clear > r {
                    self.emit(b, MoveKind::Traverse, at(clear), None, true);
                }
            }
            730 | 830 => {
                let Some(q) = q else {
                    return self.not_sim(b, format!("{name} without Q"));
                };
                let mut cur = r;
                loop {
                    let next = (cur - q).max(z);
                    self.emit(b, MoveKind::Feed, at(next), None, true);
                    if next <= z {
                        break;
                    }
                    if m.1 == 730 {
                        self.emit(b, MoveKind::Traverse, at(next + gap), None, true);
                    } else {
                        self.emit(b, MoveKind::Traverse, at(r), None, true);
                        self.emit(b, MoveKind::Traverse, at(next + gap), None, true);
                    }
                    cur = next;
                }
                self.emit(b, MoveKind::Traverse, at(clear), None, true);
            }
            _ => return self.not_sim(b, format!("{name}: documented, not modelled yet")),
        }
        Flow::Go
    }

    fn need_cycle_feed(&mut self, b: &Block, m: Code) -> Option<Flow> {
        if self.st.feed <= 0.0 && !self.st.inverse_time {
            let cite = self.rules.alarm(('G', 10), "no f word").cloned();
            return Some(self.refuse(
                b,
                "NS-FEED-MISSING",
                format!("{} with no feed rate set", code_name(m)),
                "a cycle feeds into the work and needs an F word, here or before".to_string(),
                cite,
            ));
        }
        None
    }
}
