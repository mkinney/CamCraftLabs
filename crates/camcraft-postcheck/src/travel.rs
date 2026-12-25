//! Soft-limit checks against the user's machine limits: each programmed end point (and arc
//! extreme, hole depth and R plane) against the travel, the spindle speed and the feed. Our own
//! code (CamCraftLabs#663); the limits and their source come from the user.

use camcraft_nclint::token::{Block, Code};

use crate::known::{FeedMode, Mode};
use crate::report::{Category, Cite};
use crate::run::{Ctx, fmt_num};
use crate::state::{AXES, value};

fn cite(cx: &Ctx<'_>) -> Cite {
    Cite::Limits {
        source: cx.limits.map_or(String::new(), |l| l.source.clone()),
    }
}

/// Checks a point in program units against the travel. The first point past each end of each
/// axis is a finding; [`finish`] adds the count of all of them. A move in coordinates that are not
/// those of the limits is listed as not checked.
pub(crate) fn point(cx: &mut Ctx<'_>, line: usize, p: [Option<f64>; 3]) {
    let Some(limits) = cx.limits else { return };
    let travel = limits.travel();
    if travel.iter().all(Option::is_none) {
        return;
    }
    if let Some(why) = cx.state.frame.reason() {
        if cx.off_limits != line {
            cx.off_limits = line;
            cx.report.skip(line, why);
        }
        return;
    }
    let Some(k) = limits.factor(cx.state.units.get()) else {
        no_units(cx, line);
        return;
    };
    for i in 0..3 {
        let (Some(v), Some([lo, hi])) = (p[i], travel[i]) else {
            continue;
        };
        let v = v * k;
        let side = if v < lo - 1e-9 {
            0
        } else if v > hi + 1e-9 {
            1
        } else {
            continue;
        };
        cx.limit_hits[i][side] += 1;
        if cx.limit_hits[i][side] == 1 {
            let (word, lim) = if side == 0 {
                ("below", lo)
            } else {
                ("above", hi)
            };
            let msg = format!(
                "{} {v:.4} {} is {word} the travel limit {lim} {}",
                AXES[i], limits.units, limits.units
            );
            let c = cite(cx);
            cx.emit_other(line, Category::SoftLimits, "soft-limit", msg, c);
        }
    }
}

/// Lists the axes that a move names and that have a travel limit, but whose end point is not
/// known: an incremental move from a position that is not known.
pub(crate) fn unknown(cx: &mut Ctx<'_>, b: &Block, target: [Option<f64>; 3]) {
    let Some(limits) = cx.limits else { return };
    let travel = limits.travel();
    let open = |i: &usize| b.has(AXES[*i]) && travel[*i].is_some() && target[*i].is_none();
    let names: Vec<String> = (0..3).filter(open).map(|i| AXES[i].to_string()).collect();
    if !names.is_empty() {
        let names = names.join(" and ");
        let why = format!("travel limit of {names} not applied: the end point is not known here");
        cx.report.skip(b.line, why);
    }
}

/// Lists, once, that the travel and feed limits were not applied.
fn no_units(cx: &mut Ctx<'_>, line: usize) {
    if !cx.no_units_reported {
        cx.no_units_reported = true;
        cx.report.skip(
            line,
            "travel and feed limits not applied: the program units (G20/G21) are not known here",
        );
    }
}

/// Checks the spindle speed of a block with an S word. The maximum is in rpm, so an S that is a
/// surface speed (G96), or may be one, is listed as not checked.
pub(crate) fn speed(cx: &mut Ctx<'_>, line: usize, block: &Block) {
    let (Some(max), Some(s)) = (cx.limits.and_then(|l| l.spindle_max), value(block, 'S')) else {
        return;
    };
    let why = match cx.state.css {
        Mode::Set(true) => Some("S is a surface speed (G96)"),
        Mode::Unknown => Some("the spindle mode (G96, G97) is not known here"),
        _ => None,
    };
    if let Some(why) = why {
        cx.report
            .skip(line, format!("spindle maximum not checked: {why}"));
        return;
    }
    if s > max && !cx.speed_reported {
        cx.speed_reported = true;
        let c = cite(cx);
        cx.emit_other(
            line,
            Category::SoftLimits,
            "spindle-max",
            format!("S{s} is above the spindle maximum {max} rpm"),
            c,
        );
    }
}

/// Checks the feed of a feed move against the maximum. The maximum is a feed per minute, so an F
/// that is something else, or is not known, is listed as not checked.
pub(crate) fn feed_max(cx: &mut Ctx<'_>, line: usize) {
    let Some(limits) = cx.limits else { return };
    let Some(max) = limits.feed_max else { return };
    let why = match cx.state.feed_mode {
        Mode::Set(FeedMode::PerRevolution) => Some("F is a feed per revolution (G95)"),
        Mode::Set(FeedMode::InverseTime) => Some("F is an inverse time (G93)"),
        Mode::Unknown => Some("the feed mode (G93, G94, G95) is not known here"),
        _ if cx.state.feed.is_unknown() => Some("F is not known here"),
        _ => None,
    };
    if let Some(why) = why {
        cx.report
            .skip(line, format!("feed maximum not checked: {why}"));
        return;
    }
    let Some(f) = cx.state.feed.get() else { return };
    let Some(k) = limits.factor(cx.state.units.get()) else {
        no_units(cx, line);
        return;
    };
    if cx.feed_max_reported || f * k <= max + 1e-9 {
        return;
    }
    cx.feed_max_reported = true;
    let msg = format!("F{f} is above the feed maximum {max} {}/min", limits.units);
    let c = cite(cx);
    cx.emit_other(line, Category::SoftLimits, "feed-max", msg, c);
}

/// Lists a spindle-synchronized move (G33, G33.1) as not checked against the feed maximum: the lead
/// and the spindle give its feed, so it needs no F, and the real spindle speed is not known.
pub(crate) fn sync_feed_max(cx: &mut Ctx<'_>, line: usize, mode: Code) {
    if cx.limits.is_some_and(|l| l.feed_max.is_some()) {
        let code = fmt_num(mode.1);
        let why = format!(
            "feed maximum not checked: the lead and the spindle speed give the feed (G{code})"
        );
        cx.report.skip(line, why);
    }
}

/// Adds the number of points past each limit to its first finding.
pub(crate) fn finish(cx: &mut Ctx<'_>) {
    let hits = cx.limit_hits;
    let mut seen = [[false; 2]; 3];
    for f in cx
        .report
        .findings
        .iter_mut()
        .filter(|f| f.check == "soft-limit")
    {
        for (i, a) in AXES.iter().enumerate() {
            if !f.message.starts_with(*a) {
                continue;
            }
            let side = usize::from(f.message.contains(" above "));
            if !seen[i][side] {
                seen[i][side] = true;
                f.message
                    .push_str(&format!(" ({} points past this limit)", hits[i][side]));
            }
        }
    }
}
