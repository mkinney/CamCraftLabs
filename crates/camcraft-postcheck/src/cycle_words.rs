//! Canned-cycle word checks that hold for every block of a cycle run: the repeat count L, a
//! negative dwell P, rotary axis words and XYZ mixed with UVW; and the codes that a control refuses
//! while a cycle is active. Each rule cites its control's fact;
//! the words of a cycle block are those of RS-274/NGC (NIST IR 6556) section 3.5.16.

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::known::Mode;
use crate::run::{Ctx, fmt_num};
use crate::state::{Effects, is_cycle, value};

/// Letters that make a block in cycle mode a cycle block: the linear, rotary and UVW axes.
const AXIS_LETTERS: [char; 9] = ['X', 'Y', 'Z', 'A', 'B', 'C', 'U', 'V', 'W'];

/// Checks the words of one block while the motion mode is the canned cycle `mode`.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, mode: Code, fx: &Effects) {
    let cycle_block =
        fx.motion_code.is_some() || b.words.iter().any(|w| AXIS_LETTERS.contains(&w.letter));
    if fx.dwell || !cycle_block {
        return;
    }
    let name = format!("G{}", fmt_num(mode.1));
    let letters = |set: &[char]| -> Vec<String> {
        set.iter()
            .filter(|l| b.has(**l))
            .map(char::to_string)
            .collect()
    };
    let raw = |l: char| b.word(l).map_or_else(String::new, |w| w.raw.clone());
    let rotary = letters(&['A', 'B', 'C']);
    let linear = letters(&['X', 'Y', 'Z']);
    let uvw = letters(&['U', 'V', 'W']);
    let hits: Vec<(&Rule, String, &'static str)> = cx
        .rules()
        .filter_map(|(r, codes)| match r {
            Rule::CycleRepeatCount { .. } => value(b, 'L')
                .filter(|l| *l < 1.0 || l.fract() != 0.0)
                .map(|_| {
                    let msg = format!("{name} repeat count {} is not a positive integer", raw('L'));
                    (r, msg, "cycle-repeat-count")
                }),
            Rule::CycleDwellNegative { .. } if codes.contains(&mode) => {
                value(b, 'P').filter(|p| *p < 0.0).map(|_| {
                    let msg = format!("{name} dwell {} is negative", raw('P'));
                    (r, msg, "cycle-dwell-negative")
                })
            }
            Rule::CycleRotaryAxis { .. } if !rotary.is_empty() => Some((
                r,
                format!("{name} with a rotary axis word ({})", rotary.join(", ")),
                "cycle-rotary-axis",
            )),
            Rule::CycleMixedAxes { .. } if !linear.is_empty() && !uvw.is_empty() => Some((
                r,
                format!(
                    "{name} mixes {} with {} in one block",
                    linear.join(", "),
                    uvw.join(", ")
                ),
                "cycle-mixed-axes",
            )),
            _ => None,
        })
        .collect();
    for (r, msg, id) in hits {
        cx.emit(r, id, b.line, msg);
    }
}

/// Checks a block for a code that the control refuses while a drilling cycle is active, after the
/// codes of the block: a G80 in the same block has cancelled the cycle.
pub(crate) fn code_in_cycle(cx: &mut Ctx<'_>, b: &Block) {
    let hits: Vec<(&Rule, String)> = cx
        .rules()
        .filter(|(r, _)| matches!(r, Rule::CodeInCycle { .. }))
        .filter_map(|(r, codes)| {
            let c = codes.iter().find(|c| b.has_code(**c))?;
            Some((r, format!("{}{}", c.0, fmt_num(c.1))))
        })
        .collect();
    for (r, code) in hits {
        match cx.state.motion {
            Mode::Set(mode) if is_cycle(mode) => {
                let cycle = fmt_num(mode.1);
                let msg = format!("{code} while the canned cycle G{cycle} is active: no G80");
                cx.emit(r, "code-in-cycle", b.line, msg);
            }
            Mode::Unknown => {
                let why = format!("{code}: not known whether a canned cycle is active");
                cx.report.skip(b.line, why);
            }
            _ => {}
        }
    }
}
