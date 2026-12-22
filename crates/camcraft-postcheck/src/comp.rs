//! Cutter radius compensation (G40, G41, G42): when a control refuses to switch it, the codes that
//! it refuses while it is on, and an arc as the move that starts or ends it. The rules and their
//! facts come from the binding; the modal behaviour is from RS-274/NGC (NIST IR 6556). Our own
//! code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::{Rule, Switch};
use crate::known::{Mode, has_geometry};
use crate::run::{Ctx, fmt_num};
use crate::state::{AXES, Effects, Plane, State, g, has_axis};

/// The switch of the compensation that the next move in the plane carries out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Lead {
    #[default]
    None,
    /// G41 or G42 turned it on.
    Start,
    /// G40 turned it off.
    Cancel,
    /// A switch, but it is not known which, or whether a move has carried it out.
    Unsure,
}

/// The state before the codes of a block.
pub(crate) struct Before {
    pub comp: Mode<bool>,
    pub plane: Mode<Plane>,
    pub side: Mode<Code>,
    pub d: Mode<f64>,
}

impl State {
    /// Cutter radius compensation is on, and that is certain.
    pub fn comp_on(&self) -> bool {
        self.comp == Mode::Set(true)
    }

    /// Takes G40, or G41 or G42 (and G41.1 or G42.1 where a fact says so).
    pub(crate) fn set_comp(&mut self, c: Code) {
        let on = c != g(400);
        self.comp_side = Mode::Set(c);
        self.lead = match (self.comp, on) {
            (Mode::Unknown, _) => Lead::Unsure,
            (Mode::Set(true), false) => match self.lead {
                // Turned on and off with no move between: there is nothing to cancel.
                Lead::Start => Lead::None,
                Lead::Unsure => Lead::Unsure,
                _ => Lead::Cancel,
            },
            (Mode::Set(false) | Mode::Unset, true) => Lead::Start,
            _ => self.lead,
        };
        self.comp = Mode::Set(on);
    }

    /// Takes the block as the move that carries out a switch of the compensation. Returns the
    /// switch when that move is an arc.
    pub(crate) fn take_lead(&mut self, b: &Block, fx: &Effects) -> Option<Lead> {
        if self.lead == Lead::None {
            return None;
        }
        if words_owned(fx) {
            if has_geometry(b) || fx.axis_user.is_some() {
                self.lead = Lead::Unsure;
            }
            return None;
        }
        match self.motion {
            Mode::Set(c) if is_arc(c) => {
                let moves = has_geometry(b) || fx.motion_code.is_some();
                moves.then(|| std::mem::take(&mut self.lead))
            }
            Mode::Set(c) if c == g(0) || c == g(10) => {
                let in_plane = match self.plane {
                    Mode::Unset => Some(Plane::Xy),
                    p => p.get(),
                }
                .map(Plane::axes)
                .is_some_and(|(i, j)| b.has(AXES[i]) || b.has(AXES[j]));
                if in_plane {
                    self.lead = Lead::None;
                } else if has_axis(b) {
                    self.lead = Lead::Unsure;
                }
                None
            }
            _ => {
                if has_axis(b) {
                    self.lead = Lead::Unsure;
                }
                None
            }
        }
    }
}

fn is_arc(c: Code) -> bool {
    c == g(20) || c == g(30)
}

fn name(c: Code) -> String {
    format!("{}{}", c.0, fmt_num(c.1))
}

fn plane_code(p: Plane) -> &'static str {
    match p {
        Plane::Xy => "G17",
        Plane::Zx => "G18",
        Plane::Yz => "G19",
    }
}

/// What one rule says about a block that has one of its codes.
enum Outcome {
    Quiet,
    Finding(&'static str, String),
    NotChecked(String),
}

/// Checks one block, after its codes have changed the state and before its motion.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, fx: &Effects, before: &Before) {
    let codes: Vec<Code> = b.words.iter().filter_map(|w| w.code()).collect();
    let hits: Vec<(&Rule, Code)> = cx
        .rules()
        .filter_map(|(r, of)| Some((r, *codes.iter().find(|c| of.contains(c))?)))
        .collect();
    let mut plane_ruled = false;
    let mut again_ruled = false;
    for (rule, code) in hits {
        plane_ruled |=
            is_plane(code) && matches!(rule, Rule::CompPlane { .. } | Rule::PlaneUnderComp { .. });
        again_ruled |= matches!(
            rule,
            Rule::CompAlreadyOn { .. } | Rule::CompInArcMode { .. }
        );
        match outcome(&cx.state, b, rule, code, before) {
            Outcome::Quiet => {}
            Outcome::Finding(id, message) => {
                if matches!(rule, Rule::CompInArcMode { .. }) {
                    // The arc of this block is the same fault.
                    cx.state.lead = Lead::None;
                }
                cx.emit(rule, id, b.line, message);
            }
            Outcome::NotChecked(why) => cx.report.skip(b.line, why),
        }
    }
    let stays_on = before.comp == Mode::Set(true) && cx.state.comp_on();
    let replaned = codes.iter().any(|c| is_plane(*c)) && before.plane != cx.state.plane;
    if stays_on && replaned && !plane_ruled {
        let why = "plane change while cutter radius compensation is on: no fact says what this control does";
        cx.report.skip(b.line, why);
    }
    let arc = cx.state.motion.get().is_some_and(is_arc);
    // A block whose axis words belong to another operation (G10, G28, G4, G31, G53, or a code
    // the walk does not follow such as Haas G12) does not move along the arc.
    let arc_move = stays_on && has_geometry(b) && arc && !words_owned(fx);
    again_ruled |= arc_move && change_in_arc(cx, b, before);
    let again = b.has_code(g(410)) || b.has_code(g(420));
    if arc_move && again && !again_ruled {
        let why =
            "G41 or G42 in an arc while compensation is on: a change of side or D is not checked";
        cx.report.skip(b.line, why);
    }
    if let Some(lead) = cx.state.take_lead(b, fx) {
        arc_lead(cx, b.line, lead);
    }
}

/// True when the axis words of the block belong to an operation other than the modal motion.
pub(crate) fn words_owned(fx: &Effects) -> bool {
    fx.dwell || fx.skip || fx.machine || fx.unread.is_some() || fx.axis_user.is_some()
}

fn is_plane(c: Code) -> bool {
    c.0 == 'G' && matches!(c.1, 170 | 180 | 190)
}

fn outcome(s: &State, b: &Block, rule: &Rule, code: Code, before: &Before) -> Outcome {
    let was_on = before.comp == Mode::Set(true);
    let on = s.comp_on();
    let code_name = name(code);
    match rule {
        Rule::CompAlreadyOn { .. } if was_on && !b.has_code(g(400)) => Outcome::Finding(
            "comp-already-on",
            format!("{code_name} while cutter radius compensation is already on"),
        ),
        Rule::CompWords { words, .. } => match words.chars().find(|w| !b.has(*w)) {
            Some(w) => Outcome::Finding("comp-words", format!("{code_name} with no {w} word")),
            None => Outcome::Quiet,
        },
        Rule::CompPlane { planes, .. } if on => match s.plane {
            Mode::Set(p) if planes.iter().any(|x| x == plane_code(p)) => Outcome::Finding(
                "comp-plane",
                format!("cutter radius compensation is on in {}", plane_code(p)),
            ),
            Mode::Unknown => Outcome::NotChecked(format!(
                "{code_name} in a plane that is not known: not checked against the planes of cutter compensation"
            )),
            _ => Outcome::Quiet,
        },
        Rule::PlaneUnderComp { .. } if was_on && on => match before.plane {
            Mode::Set(p) if Mode::Set(p) != s.plane => Outcome::Finding(
                "plane-under-comp",
                format!(
                    "change from {} to {code_name} while cutter radius compensation is on",
                    plane_code(p)
                ),
            ),
            _ => Outcome::NotChecked(format!(
                "{code_name} while cutter radius compensation is on: not known to be a change of plane"
            )),
        },
        Rule::CodeUnderComp { l, .. } if on => under_comp(b, &code_name, l),
        Rule::CompInArcMode { .. } => in_arc_mode(s, code, before.comp),
        _ => Outcome::Quiet,
    }
}

/// A code that the control refuses while compensation is on. A rule with L numbers holds only for
/// a block whose L word is one of them; an L word that is not a number is listed.
fn under_comp(b: &Block, code: &str, l: &[u32]) -> Outcome {
    if !l.is_empty() {
        let Some(word) = b.word('L') else {
            return Outcome::Quiet;
        };
        let Some(v) = word.value else {
            return Outcome::NotChecked(format!(
                "{code} {} while cutter radius compensation is on: the L word is not a number",
                word.raw
            ));
        };
        if !l.iter().any(|n| f64::from(*n) == v) {
            return Outcome::Quiet;
        }
        let msg = format!("{code} {} while cutter radius compensation is on", word.raw);
        return Outcome::Finding("code-under-comp", msg);
    }
    Outcome::Finding(
        "code-under-comp",
        format!("{code} while cutter radius compensation is on"),
    )
}

/// G40, G41 or G42 while the motion mode is an arc. A G40 with nothing to cancel is no switch. A
/// G41 or G42 while compensation is on is no start: the facts do not agree on it, so it is listed.
fn in_arc_mode(s: &State, code: Code, before: Mode<bool>) -> Outcome {
    let cancels = code == g(400);
    if cancels && matches!(before, Mode::Set(false) | Mode::Unset) {
        return Outcome::Quiet;
    }
    let code = name(code);
    match s.motion {
        Mode::Set(m) if is_arc(m) && !cancels && before == Mode::Set(true) => {
            Outcome::NotChecked(format!(
                "{code} again in {}: the facts do not agree on whether this control refuses it",
                name(m)
            ))
        }
        Mode::Set(m) if is_arc(m) && before.is_unknown() => Outcome::NotChecked(format!(
            "{code} in {}: not known whether cutter radius compensation was on",
            name(m)
        )),
        Mode::Set(m) if is_arc(m) => Outcome::Finding(
            "comp-in-arc-mode",
            format!("{code} while the motion mode is {}", name(m)),
        ),
        Mode::Unknown => Outcome::NotChecked(format!("{code} with no known motion mode")),
        _ => Outcome::Quiet,
    }
}

/// A change of side or of D in an arc block while compensation stays on, where a fact of the control
/// refuses it. A change that is not certain is listed. Returns whether the control has the rule.
fn change_in_arc(cx: &mut Ctx<'_>, b: &Block, before: &Before) -> bool {
    let arc = cx.state.motion.get().map(name).unwrap_or_default();
    let mut found = Vec::new();
    let mut unsure = Vec::new();
    if let Some(side) = [g(410), g(420)].into_iter().find(|c| b.has_code(*c)) {
        let new = name(side);
        match before.side.get() {
            Some(s) if s == side => {}
            Some(s) if s == g(410) || s == g(420) => found.push(format!(
                "{new} in {arc} while {} is on: a change of side in an arc",
                name(s)
            )),
            _ => unsure.push(format!(
                "{new} in {arc}: not known which side compensation was on"
            )),
        }
    }
    if let Some(w) = b.word('D') {
        match (w.value, before.d) {
            (Some(v), Mode::Set(d)) if v == d => {}
            (Some(_), Mode::Set(d)) => found.push(format!(
                "{} in {arc} while D{d} is active: a change of D in an arc",
                w.raw,
            )),
            _ => unsure.push(format!(
                "{} in {arc} while compensation is on: not known whether it changes the active D",
                w.raw
            )),
        }
    }
    let mut ruled = false;
    cx.with_rules(
        |r| matches!(r, Rule::CompChangeInArc { .. }),
        |cx, r| {
            ruled = true;
            for msg in &found {
                cx.emit(r, "comp-change-in-arc", b.line, msg.clone());
            }
        },
    );
    if ruled {
        for why in unsure {
            cx.report.skip(b.line, why);
        }
    }
    ruled
}

/// An arc is the first move after a switch of the compensation.
fn arc_lead(cx: &mut Ctx<'_>, line: usize, lead: Lead) {
    let (switch, what) = match lead {
        Lead::Start => (Switch::Start, "G41 or G42: compensation starts on an arc"),
        Lead::Cancel => (Switch::Cancel, "G40: compensation ends on an arc"),
        Lead::Unsure | Lead::None => {
            let why = "arc after G40, G41 or G42: not known whether it starts or ends cutter compensation";
            cx.report.skip(line, why);
            return;
        }
    };
    let mut cited = false;
    cx.with_rules(
        |r| matches!(r, Rule::CompArc { at, .. } if *at == switch),
        |cx, r| {
            cited = true;
            let msg = format!("the first move after {what}");
            cx.emit(r, "comp-arc", line, msg);
        },
    );
    if !cited {
        let why = format!("the first move after {what}; no fact says what this control does");
        cx.report.skip(line, why);
    }
}
