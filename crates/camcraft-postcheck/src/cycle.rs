//! Canned-cycle checks (G73, G81 to G89): required words kept through a cycle run, peck depth,
//! R plane against depth, compensation and feed mode, and the hole points for the travel check.
//! Cycle words and their modal behaviour from RS-274/NGC (NIST IR 6556) section 3.5.16.

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};
use crate::state::{Effects, value};

/// Checks one block of a canned cycle with motion mode `mode`.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, mode: Code, fx: &Effects) {
    let line = b.line;
    cx.report.checked.cycle_blocks += 1;
    let name = format!("G{}", fmt_num(mode.1));
    let words = &mut cx.state.cycle;
    for (slot, letter) in [
        (&mut words.z, 'Z'),
        (&mut words.r, 'R'),
        (&mut words.q, 'Q'),
        (&mut words.p, 'P'),
    ] {
        if b.has(letter) {
            *slot = value(b, letter);
        }
    }
    let kept = cx.state.cycle;
    let starts = fx.motion_code.is_some();
    let comp = cx.state.comp;
    let inverse = cx.state.inverse_time.get() == Some(true);
    // With no G90 or G91 in the program, the words are read as absolute.
    let absolute = cx.state.absolute.is_unset() || cx.state.absolute.get() == Some(true);
    let has = |l: char| match l {
        'Z' => kept.z.is_some(),
        'R' => kept.r.is_some(),
        'Q' => kept.q.is_some(),
        'P' => kept.p.is_some(),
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
            Rule::CycleWords { words, .. } if starts && !kept.unknown && codes.contains(&mode) => {
                let missing: String = words.chars().filter(|l| !has(*l)).collect();
                (!missing.is_empty()).then(|| {
                    let list: Vec<String> = missing.chars().map(String::from).collect();
                    (
                        r,
                        format!("{name} with no {} given in this cycle run", list.join(", ")),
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
            Rule::CycleRBelowZ { .. } if absolute && (b.has('R') || b.has('Z')) => {
                match (kept.r, kept.z) {
                    (Some(rv), Some(zv)) if rv < zv => Some((
                        r,
                        format!("{name} R plane {rv} is below the hole depth Z{zv}"),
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
    if !absolute {
        cx.report.skip(
            line,
            "canned cycle in incremental or unknown distance mode: positions not followed",
        );
        cx.state.pos = [None; 3];
        return;
    }
    let mut hole = cx.state.target(b);
    hole[2] = None;
    for z in [kept.z, kept.r].into_iter().flatten() {
        hole[2] = Some(z);
        crate::travel::point(cx, line, hole);
    }
    if mode.0 == 'G' {
        crate::travel::feed_max(cx, line, mode);
    }
    // The retract height after the hole depends on G98/G99 and the start height.
    cx.state.pos = [hole[0], hole[1], None];
}
