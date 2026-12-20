//! A code that takes its values from the axis words of its block (G92 sets the coordinate offset
//! from them) and has none of them. Each rule cites its control's fact; G92 and its axis words are
//! those of RS-274/NGC (NIST IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::Block;

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};

/// The axis letters of RS-274/NGC: linear, rotary and the parallel U, V, W. A word of any of them
/// is enough for this check; whether the machine has that axis is a different question.
const AXIS_LETTERS: [char; 9] = ['X', 'Y', 'Z', 'A', 'B', 'C', 'U', 'V', 'W'];

/// Checks one block against each `axis-word-required` rule of the binding.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if b.words.iter().any(|w| AXIS_LETTERS.contains(&w.letter)) {
        return;
    }
    let hits: Vec<(&Rule, String)> = cx
        .rules()
        .filter(|(r, _)| matches!(r, Rule::AxisWordRequired { .. }))
        .filter_map(|(r, codes)| {
            let code = codes.iter().find(|c| b.has_code(**c))?;
            let name = format!("{}{}", code.0, fmt_num(code.1));
            Some((r, format!("{name} with no axis word")))
        })
        .collect();
    for (r, msg) in hits {
        cx.emit(r, "axis-word-required", b.line, msg);
    }
}
