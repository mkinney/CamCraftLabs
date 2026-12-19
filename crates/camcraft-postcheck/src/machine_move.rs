//! A move in machine coordinates (G53): the states in which a control refuses it, and its feed
//! and spindle in G1. The rules and their facts come from the binding; the modal behaviour is
//! from RS-274/NGC (NIST IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::Block;

use crate::binding::Rule;
use crate::known::Mode;
use crate::run::{Ctx, fmt_num};
use crate::state::{Effects, g, has_axis, is_cycle};

/// Checks a block with G53. A move in a mode other than G0 and G1 is a finding where a fact says
/// that the control refuses it, and is listed as not checked elsewhere.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, fx: &Effects) {
    cx.first_motion(b.line, true);
    if !has_axis(b) {
        return;
    }
    if cx.state.comp_on() {
        cx.with_rules(
            |r| matches!(r, Rule::MachineMoveUnderComp { .. }),
            |cx, r| {
                let msg = "G53 move while cutter radius compensation is on";
                cx.emit(r, "machine-move-under-comp", b.line, msg.into());
            },
        );
    }
    match cx.state.motion {
        Mode::Set(mode) if mode == g(0) => cx.forget_axes(b),
        Mode::Set(mode) if mode == g(10) => {
            cx.feed(b, mode, fx);
            cx.spindle(b, mode);
            cx.forget_axes(b);
        }
        Mode::Set(mode) => {
            let name = fmt_num(mode.1);
            let mut cited = false;
            cx.with_rules(
                |r| matches!(r, Rule::MachineMoveMode { .. }),
                |cx, r| {
                    cited = true;
                    let msg = format!("G53 move in G{name}: neither G0 nor G1 is active");
                    cx.emit(r, "machine-move-mode", b.line, msg);
                },
            );
            if !cited {
                let why = format!(
                    "G53 move in G{name}, not G0 or G1: no fact says what this control does"
                );
                cx.report.skip(b.line, why);
            }
            if is_cycle(mode) {
                cx.state.take_cycle_words(b);
            }
            // An arc or a cycle can move more axes than the block names.
            cx.state.pos = [None; 3];
        }
        Mode::Unset | Mode::Unknown => {
            cx.report.skip(b.line, "G53 move with no known motion mode");
            cx.state.pos = [None; 3];
        }
    }
}
