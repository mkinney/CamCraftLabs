//! Straight probe moves (G38.2 to G38.5): a move that is too short for the control, or that has no
//! length, one in inverse-time feed, one that turns a rotary axis, and one with no X, Y or Z word. The rules and their facts come from the binding; the
//! distance modes are those of RS-274/NGC (NIST IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::known::{FeedMode, Mode};
use crate::run::{Ctx, fmt_num};
use crate::state::{AXES, State, Units, has_axis, value};

/// Axes that the walk keeps no position for.
const OTHER_AXES: [char; 6] = ['A', 'B', 'C', 'U', 'V', 'W'];

/// Rounding of program numbers; far below the resolution of a control.
const EPS: f64 = 1e-9;

/// How far a move goes along X, Y and Z, in program units.
struct Length {
    /// The length over the axes whose start and end are known. The move is at least this long.
    known: f64,
    /// Every axis that the block names is in `known`.
    whole: bool,
}

/// Checks one probe move `mode`, before the position is taken as unknown. `transformed`: a
/// coordinate transform is or may be active, and the move is listed for it already.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, mode: Code, transformed: bool) {
    let name = format!("G{}", fmt_num(mode.1));
    if cx.state.feed_mode == Mode::Set(FeedMode::InverseTime) {
        cx.with_rules(
            |r| matches!(r, Rule::ProbeInverseTime { .. }),
            |cx, r| {
                let msg = format!("{name} in inverse-time feed (G93)");
                cx.emit(r, "probe-inverse-time", b.line, msg);
            },
        );
    }
    if transformed {
        return;
    }
    let rules: Vec<&Rule> = cx
        .rules()
        .filter(|(r, codes)| matches!(r, Rule::ProbeLength { .. }) && codes.contains(&mode))
        .map(|(r, _)| r)
        .collect();
    let length = length(&cx.state, b);
    for r in rules {
        let Rule::ProbeLength { min_in, min_mm, .. } = r else {
            continue;
        };
        let min = if *min_in == 0.0 && *min_mm == 0.0 {
            Some((0.0, ""))
        } else {
            cx.state.units.get().map(|u| match u {
                Units::Inch => (*min_in, "in"),
                Units::Mm => (*min_mm, "mm"),
            })
        };
        let Some((min, unit)) = min else {
            let why = format!("length of the {name} move not checked: the units are not known");
            cx.report.skip(b.line, why);
            continue;
        };
        let long_enough = if min == 0.0 {
            length.known > EPS
        } else {
            length.known >= min - EPS
        };
        if long_enough {
            continue;
        }
        if !length.whole {
            let why = format!("length of the {name} move not checked: its start is not known");
            cx.report.skip(b.line, why);
        } else if min == 0.0 {
            let msg = format!("{name} ends where it starts: the probe does not move");
            cx.emit(r, "probe-length", b.line, msg);
        } else {
            let msg = format!(
                "{name} moves {:.4} {unit}, less than the {min} {unit} that the control needs",
                length.known
            );
            cx.emit(r, "probe-length", b.line, msg);
        }
    }
}

/// The rotary axes that a probe move may not turn.
const ROTARY: [char; 3] = ['A', 'B', 'C'];

/// Whether `mode` is a straight probe move, G38.2 to G38.5.
pub(crate) fn is_probe_mode(mode: Code) -> bool {
    mode.0 == 'G' && (382..=385).contains(&mode.1)
}

/// Checks the axis words of a block in probe mode `mode`, also one with no X, Y or Z word.
/// `named`: the block has the probe code itself. A rotary word in G91 is the turn, so a word
/// other than zero is refused; in G90 it is refused only when it differs from the position of the
/// axis, which the walk does not follow, so the line is listed.
pub(crate) fn check_words(cx: &mut Ctx<'_>, b: &Block, mode: Code, named: bool) {
    let rotary: Vec<char> = ROTARY.into_iter().filter(|l| b.has(*l)).collect();
    // Any axis word, U, V or W too, makes a block in the modal probe mode a probe move.
    let moves = has_axis(b) || OTHER_AXES.iter().any(|l| b.has(*l));
    if !named && !moves {
        return;
    }
    let name = format!("G{}", fmt_num(mode.1));
    if !has_axis(b) {
        cx.with_rules(
            |r| matches!(r, Rule::ProbeLinearAxis { .. }),
            |cx, r| {
                let msg = format!("{name} with no X, Y or Z word");
                cx.emit(r, "probe-linear-axis", b.line, msg);
            },
        );
    }
    let has_rule = cx
        .rules()
        .any(|(r, _)| matches!(r, Rule::ProbeRotary { .. }));
    if !has_rule {
        return;
    }
    for letter in rotary {
        let turn = match (cx.state.absolute, value(b, letter)) {
            (Mode::Set(false), Some(v)) => v,
            _ => {
                let why = format!(
                    "{letter} word of the {name} move not checked: the position of {letter} is not followed"
                );
                cx.report.skip(b.line, why);
                continue;
            }
        };
        if turn.abs() <= EPS {
            continue;
        }
        cx.with_rules(
            |r| matches!(r, Rule::ProbeRotary { .. }),
            |cx, r| {
                let msg = format!("{name} turns the rotary axis {letter} by {turn} in G91");
                cx.emit(r, "probe-rotary", b.line, msg);
            },
        );
    }
}

/// The length of the move of block `b`. In incremental mode the words are the move, so its start
/// does not matter.
fn length(s: &State, b: &Block) -> Length {
    let mut whole = !OTHER_AXES.iter().any(|l| b.has(*l));
    let mut sum = 0.0;
    for (axis, start) in AXES.into_iter().zip(s.pos) {
        if !b.has(axis) {
            continue;
        }
        let word = value(b, axis);
        let along = match s.absolute {
            Mode::Set(false) => word,
            Mode::Set(true) => word.zip(start).map(|(to, from)| to - from),
            Mode::Unset | Mode::Unknown => None,
        };
        match along {
            Some(d) => sum += d * d,
            None => whole = false,
        }
    }
    Length {
        known: sum.sqrt(),
        whole,
    }
}
