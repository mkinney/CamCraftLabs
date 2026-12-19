//! Canned-cycle checks (G73, G81 to G89): required words kept through a cycle run, peck depth,
//! R plane against depth, compensation and feed mode, and the hole points for the travel check.
//! The depth and R are on the drilling axis of the active plane.
//! Cycle words and their modal behaviour from RS-274/NGC (NIST IR 6556) section 3.5.16.

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};
use crate::state::{AXES, Effects, value};

/// Checks one block of a canned cycle with motion mode `mode`.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, mode: Code, fx: &Effects) {
    let line = b.line;
    cx.report.checked.cycle_blocks += 1;
    let name = format!("G{}", fmt_num(mode.1));
    if cx.state.take_cycle_words(b) {
        cx.report.skip(
            line,
            "canned cycle: depth or R kept from before a change of drilling axis, not checked",
        );
    }
    let kept = cx.state.cycle;
    let axis = kept.axis;
    if axis.is_none() {
        let why = if cx.state.plane.is_unknown() {
            "canned cycle in an unknown plane: depth and R not checked"
        } else {
            "canned cycle in G18 or G19 with no fact for its drilling axis: depth and R not checked"
        };
        cx.report.skip(line, why);
    }
    let depth_letter = axis.map_or('Z', |i| AXES[i]);
    let starts = fx.motion_code.is_some();
    let comp = cx.state.comp;
    let transformed = cx.state.transforms.any();
    let inverse = cx.state.inverse_time.get() == Some(true);
    // With no G90 or G91 in the program, the words are read as absolute.
    let absolute = cx.state.absolute.is_unset() || cx.state.absolute.get() == Some(true);
    // A word that may have been given is not missing.
    let has = |l: char| match l {
        'Z' => axis.is_none() || !kept.depth.is_unset(),
        'R' => !kept.r.is_unset(),
        'Q' => !kept.q.is_unset(),
        'P' => !kept.p.is_unset(),
        other => b.has(other),
    };
    let hits: Vec<(&Rule, String, &'static str)> = cx
        .rules()
        .filter_map(|(r, codes)| match r {
            Rule::CycleUnderComp { .. } if comp && starts => Some((
                r,
                format!("{name} while cutter radius compensation is on"),
                "cycle-under-comp",
            )),
            Rule::CycleInverseTime { .. } if inverse && starts => Some((
                r,
                format!("{name} in inverse-time feed mode (G93)"),
                "cycle-inverse-time",
            )),
            Rule::CycleWords { words, .. } if starts && codes.contains(&mode) => {
                let missing: Vec<String> = words
                    .chars()
                    .filter(|l| !has(*l))
                    .map(|l| if l == 'Z' { depth_letter } else { l }.to_string())
                    .collect();
                (!missing.is_empty()).then(|| {
                    let list = missing.join(", ");
                    (
                        r,
                        format!("{name} with no {list} given in this cycle run"),
                        "cycle-words",
                    )
                })
            }
            Rule::PeckPositive { zero_only, .. } if codes.contains(&mode) => value(b, 'Q')
                .filter(|q| if *zero_only { *q == 0.0 } else { *q <= 0.0 })
                .map(|q| {
                    (
                        r,
                        format!("{name} peck depth Q{q} is not greater than zero"),
                        "peck-positive",
                    )
                }),
            Rule::CycleRBelowZ { .. }
                if absolute
                    && !transformed
                    && axis.is_some()
                    && (b.has('R') || b.has(depth_letter)) =>
            {
                match (kept.r.get(), kept.depth.get()) {
                    (Some(rv), Some(dv)) if rv < dv => Some((
                        r,
                        format!("{name} R plane {rv} is below the hole depth {depth_letter}{dv}"),
                        "cycle-r-below-z",
                    )),
                    _ => None,
                }
            }
            _ => None,
        })
        .collect();
    for (r, msg, id) in hits {
        cx.emit(r, id, line, msg);
    }
    if transformed {
        // Listed by the caller: the words are checked, the positions are not.
        crate::travel::feed_max(cx, line, mode);
        cx.state.pos = [None; 3];
        return;
    }
    if !absolute {
        cx.report.skip(
            line,
            "canned cycle in incremental or unknown distance mode: positions not followed",
        );
        cx.state.pos = [None; 3];
        return;
    }
    let mut hole = cx.state.target(b);
    let levels = [kept.depth.get(), kept.r.get()];
    match axis {
        Some(i) if levels != [None; 2] => {
            for level in levels.into_iter().flatten() {
                hole[i] = Some(level);
                crate::travel::point(cx, line, hole);
            }
        }
        // Each axis word is a coordinate that the cycle goes to, whichever axis it drills along.
        _ => crate::travel::point(cx, line, hole),
    }
    if mode.0 == 'G' {
        crate::travel::feed_max(cx, line, mode);
    }
    // The retract height after the hole depends on G98/G99 and the start height.
    cx.state.pos = hole;
    cx.state.forget_drill_axis();
}
