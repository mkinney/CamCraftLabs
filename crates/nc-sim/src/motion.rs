//! Straight moves, arcs, probing and home moves of the interpreter.
//! Provenance: NIST RS274NGC (public) for the geometry of moves and arcs; rule
//! texts and citations come from ncfacts via `Rules`.

use findings::Severity;
use nc_lint::token::Block;

use crate::execute::num;
use crate::feed_limit::{ArcOf, axis_speeds};
use crate::interp::{AXES, Flow, Sim, code_name};
use crate::issue::{Frame, MoveKind};
use crate::rules::Code;

/// Position of the stored G28 and G30 points: the sim does not know the values that the
/// operator stored; it uses zero, like rs274 with its default parameter file.
const HOME: [f64; 6] = [0.0; 6];

/// (first axis, second axis, normal axis, offset letters) of a plane, as RS274NGC orders them.
pub(crate) fn plane_axes(plane: i64) -> (usize, usize, usize, char, char) {
    match plane {
        180 => (2, 0, 1, 'K', 'I'),
        190 => (1, 2, 0, 'J', 'K'),
        _ => (0, 1, 2, 'I', 'J'),
    }
}

impl Sim<'_> {
    pub(crate) fn do_motion(&mut self, b: &Block, m: Code, g53: bool) -> Flow {
        match m.1 {
            0 | 10 => self.linear(b, m, g53),
            20 | 30 => self.arc(b, m),
            382..=385 => self.probe(b, m),
            730 | 810..=890 => self.cycle(b, m),
            _ => self.not_sim(b, format!("{}: documented, not modelled yet", code_name(m))),
        }
    }

    fn need_feed(&mut self, b: &Block, m: Code) -> Option<Flow> {
        if self.st.inverse_time {
            if !b.has('F') {
                let cite = self.rules.alarm(('G', 930), "omits f").cloned();
                return Some(self.refuse(
                    b,
                    "NS-FEED-MISSING",
                    format!("{} in inverse time mode without F", code_name(m)),
                    "G93 needs an F word on every G1, G2 and G3 block".to_string(),
                    cite,
                ));
            }
        } else if self.st.feed <= 0.0 {
            let cite = self.rules.alarm(('G', 10), "no f word").cloned();
            return Some(self.refuse(
                b,
                "NS-FEED-MISSING",
                format!("{} with no feed rate set", code_name(m)),
                "a feed move needs an F word, here or before".to_string(),
                cite,
            ));
        }
        None
    }

    fn linear(&mut self, b: &Block, m: Code, g53: bool) -> Flow {
        if !AXES.iter().any(|a| b.has(*a)) {
            let cite = self.rules.alarm(m, "all axis words").cloned();
            return self.refuse(
                b,
                "NS-AXIS-MISSING",
                format!("{} with no axis word", code_name(m)),
                "a straight move needs at least one axis word".to_string(),
                cite,
            );
        }
        if g53 && self.st.comp {
            let cite = self.rules.alarm(('G', 530), "compensation").cloned();
            return self.refuse(
                b,
                "NS-G53-COMP",
                "G53 while cutter compensation is on".to_string(),
                "machine-coordinate moves are not allowed with compensation on".to_string(),
                cite,
            );
        }
        let feed_move = m.1 == 10;
        if feed_move && let Some(f) = self.need_feed(b, m) {
            return f;
        }
        let end = self.target(b, g53);
        let kind = if feed_move {
            MoveKind::Feed
        } else {
            MoveKind::Traverse
        };
        self.emit(b, kind, end, None, !g53);
        Flow::Go
    }

    /// Records a move and checks the machine limits that it touches.
    pub(crate) fn emit(
        &mut self,
        b: &Block,
        kind: MoveKind,
        end: [f64; 6],
        arc: Option<([f64; 3], bool)>,
        in_work_coords: bool,
    ) {
        let start = self.st.pos;
        self.push_move(b.line, kind, end, arc);
        if in_work_coords {
            self.track_travel(b, end);
        }
        if matches!(kind, MoveKind::Feed | MoveKind::Arc) {
            self.check_feed(b);
            let arc = arc.map(|(centre, ccw)| ArcOf {
                plane: self.st.plane,
                centre,
                ccw,
            });
            self.check_axis_feed(b, start, end, arc);
            if self.st.tool == 0 {
                self.no_tool(b);
            }
        }
    }

    fn no_tool(&mut self, b: &Block) {
        let before = self.run.issues.len();
        self.note_with(
            b,
            "", // no machine value: the source is set below
            "NS-TOOL-NONE",
            Severity::Costly,
            "feed move with no tool loaded".to_string(),
            "no M6 has loaded a tool: the move cuts air or the empty spindle moves through the work",
            None,
            Some("load a tool with T and M6 before the first cutting move".to_string()),
        );
        if self.run.issues.len() > before
            && let Some(i) = self.run.issues.last_mut()
        {
            i.basis =
                Some("nc-sim own rule (no manual page): a cutting move needs a tool".to_string());
        }
    }

    fn check_feed(&mut self, b: &Block) {
        if self.st.inverse_time {
            return;
        }
        let k = self.machine.to_program(self.st.inch);
        let max = self.machine.feed.max_per_min * k;
        if self.st.feed > max {
            let f = self.st.feed;
            self.note_with(
                b,
                "feed.max_per_min",
                "NS-FEED-MAX",
                Severity::Costly,
                format!("feed F{f} is above the machine maximum"),
                "the machine cannot feed faster than its maximum feed rate",
                Some((format!("F{f}"), format!("{max:.1} per minute maximum"))),
                Some(format!("lower F to at most {max:.1}")),
            );
        }
    }

    /// The feed of each axis against its own limit, where the machine file gives one.
    fn check_axis_feed(&mut self, b: &Block, start: [f64; 6], end: [f64; 6], arc: Option<ArcOf>) {
        if self.st.inverse_time {
            return;
        }
        let k = self.machine.to_program(self.st.inch);
        let speeds = axis_speeds(start, end, arc, self.st.feed);
        for (i, v) in speeds.iter().enumerate() {
            let Some(limit) = self.machine.feed.axis(i) else {
                continue;
            };
            let max = limit * k;
            if *v > max + 1e-9 {
                let (axis, f) = (AXES[i], self.st.feed);
                self.note_with(
                    b,
                    ["feed.x", "feed.y", "feed.z"][i],
                    "NS-FEED-MAX",
                    Severity::Costly,
                    format!("the {axis} feed of this move is above the machine's {axis} maximum"),
                    "an axis cannot feed faster than its own maximum feed rate",
                    Some((
                        format!("{v:.1} per minute on {axis} at F{f}"),
                        format!("{max:.1} per minute {axis} maximum"),
                    )),
                    Some(format!(
                        "lower F so that {axis} moves at most {max:.1} per minute"
                    )),
                );
            }
        }
    }

    fn track_travel(&mut self, b: &Block, end: [f64; 6]) {
        let k = self.machine.to_program(self.st.inch);
        let travel = [
            self.machine.travel.x,
            self.machine.travel.y,
            self.machine.travel.z,
        ];
        for i in 0..3 {
            let s = &mut self.span[i];
            s.0 = s.0.min(end[i]);
            s.1 = s.1.max(end[i]);
            let (span, limit) = (s.1 - s.0, travel[i] * k);
            if span > limit && !self.span_flagged[i] {
                self.span_flagged[i] = true;
                let axis = AXES[i];
                self.note_with(
                    b,
                    ["travel.x", "travel.y", "travel.z"][i],
                    "NS-TRAVEL",
                    Severity::WillFail,
                    format!("the program needs more {axis} travel than the machine has"),
                    "positions of the program are further apart than the axis can travel, so no work offset makes it fit",
                    Some((format!("{span:.3} span of {axis}"), format!("{limit:.3} travel"))),
                    Some(format!("move or split the part so that its {axis} extent fits")),
                );
            }
        }
    }

    pub(crate) fn home(&mut self, b: &Block, which: char) -> Flow {
        let code = if which == 'G' { ('G', 280) } else { ('G', 300) };
        if self.st.comp {
            let cite = self.rules.alarm(code, "compensation").cloned();
            return self.refuse(
                b,
                "NS-HOME-COMP",
                format!("{} while cutter compensation is on", code_name(code)),
                "return-to-home moves are not allowed with compensation on".to_string(),
                cite,
            );
        }
        let any = AXES.iter().any(|a| b.has(*a));
        let mid = if any {
            self.target(b, false)
        } else {
            self.st.pos
        };
        self.emit(b, MoveKind::Traverse, mid, None, false);
        let n = self.run.moves.len();
        let mut end = HOME;
        if any {
            for (i, a) in AXES.iter().enumerate() {
                if !b.has(*a) {
                    end[i] = mid[i];
                }
            }
        }
        for (i, f) in self.st.next_frame.iter_mut().enumerate() {
            if !any || b.has(AXES[i]) {
                *f = Frame::Unknown; // the stored position is not known
            }
        }
        self.emit(b, MoveKind::Traverse, end, None, false);
        // The second move ends at the stored position, which the simulator assumes.
        if let Some(m) = self.run.moves.get_mut(n) {
            m.home = true;
        }
        Flow::Go
    }

    fn probe(&mut self, b: &Block, m: Code) -> Flow {
        let checks: [(&str, &str, bool); 3] = [
            (
                "no x, y, or z",
                "NS-PROBE-AXIS",
                !['X', 'Y', 'Z'].iter().any(|a| b.has(*a)),
            ),
            ("feed rate is zero", "NS-PROBE-FEED", self.st.feed <= 0.0),
            ("inverse time", "NS-PROBE-G93", self.st.inverse_time),
        ];
        for (needle, rule, bad) in checks {
            if bad {
                let cite = self.rules.alarm(('G', 382), needle).cloned();
                return self.refuse(
                    b,
                    rule,
                    format!("{} refused", code_name(m)),
                    format!("probing: {needle}"),
                    cite,
                );
            }
        }
        let end = self.target(b, false);
        self.push_move(b.line, MoveKind::Probe, end, None);
        self.st.lose_position(); // it stops at the contact, wherever that is
        Flow::Go
    }

    fn arc(&mut self, b: &Block, m: Code) -> Flow {
        if let Some(f) = self.need_feed(b, m) {
            return f;
        }
        let ccw = m.1 == 30;
        let (a1, a2, an, l1, l2) = plane_axes(self.st.plane);
        let end = self.target(b, false);
        let start = self.st.pos;
        let (s1, s2, e1, e2) = (start[a1], start[a2], end[a1], end[a2]);
        let r = num(b, 'R');
        let (o1, o2) = (num(b, l1), num(b, l2));
        let (c1, c2);
        if let Some(r) = r {
            let (dx, dy) = (e1 - s1, e2 - s2);
            let d = dx.hypot(dy);
            if d == 0.0 {
                let cite = self
                    .rules
                    .alarm(('G', 20), "endpoint equals start")
                    .cloned();
                return self.refuse(
                    b,
                    "NS-ARC-RADIUS",
                    format!(
                        "{} in radius format with end point equal to start",
                        code_name(m)
                    ),
                    "a radius-format arc cannot be a full circle".to_string(),
                    cite,
                );
            }
            // A radius shorter than half the chord cannot reach the end point; the
            // control's answer is not in the facts, so it is not simulated (never guess).
            if r.abs() * (1.0 + 1e-9) < d / 2.0 {
                return self.not_sim(
                    b,
                    format!(
                        "{} with R{r} shorter than half the chord ({:.4}): no centre exists; the control's response is not in the facts (RS-274 requires the radius to reach the end point)",
                        code_name(m),
                        d / 2.0
                    ),
                );
            }
            let h = (r * r - d * d / 4.0).max(0.0).sqrt();
            let sign = if ccw == (r > 0.0) { 1.0 } else { -1.0 };
            c1 = (s1 + e1) / 2.0 + sign * h * (-dy / d);
            c2 = (s2 + e2) / 2.0 + sign * h * (dx / d);
        } else if o1.is_none() && o2.is_none() {
            let cite = self
                .rules
                .alarm(('G', 20), "both plane axis words")
                .cloned();
            return self.refuse(
                b,
                "NS-ARC-PLANE",
                format!(
                    "{} in plane G{} with neither {l1} nor {l2} nor R",
                    code_name(m),
                    self.st.plane as f64 / 10.0
                ),
                format!("an arc in this plane takes its centre from {l1} and {l2}, or a radius R"),
                cite,
            );
        } else if self.st.arc_absolute {
            c1 = o1.unwrap_or(s1);
            c2 = o2.unwrap_or(s2);
        } else {
            c1 = s1 + o1.unwrap_or(0.0);
            c2 = s2 + o2.unwrap_or(0.0);
        }
        let mut centre = [0.0; 3];
        centre[a1] = c1;
        centre[a2] = c2;
        centre[an] = end[an];
        self.emit(b, MoveKind::Arc, end, Some((centre, ccw)), true);
        Flow::Go
    }
}
