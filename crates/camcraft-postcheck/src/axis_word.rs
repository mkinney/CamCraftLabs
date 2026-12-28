//! A code that takes its values from the axis words of its block (G92 sets the coordinate offset
//! from them) and has none of them. Each rule cites its control's fact; G92 and its axis words are
//! those of RS-274/NGC (NIST IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::run::{Ctx, fmt_num};

/// The axis letters of RS-274/NGC: linear, rotary and the parallel U, V, W. A word of any of them
/// is enough for this check; whether the machine has that axis is a different question.
const AXIS_LETTERS: [char; 9] = ['X', 'Y', 'Z', 'A', 'B', 'C', 'U', 'V', 'W'];

/// The block has a word of one of the nine axis letters. Only X, Y and Z have a position in the walk:
/// `state::has_axis` tells those.
pub(crate) fn names_axis(b: &Block) -> bool {
    b.words.iter().any(|w| AXIS_LETTERS.contains(&w.letter))
}

/// Checks one block against the `axis-word-required` rules of the binding. The first rule that a code
/// breaks reports it, so a rule for a part of the blocks stands before the rule for all.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if names_axis(b) {
        return;
    }
    let l_word = b.word('L');
    let l_value = l_word.and_then(|w| w.value);
    let mut hits: Vec<(&Rule, Code, String)> = Vec::new();
    for (r, codes) in cx.rules() {
        let Rule::AxisWordRequired {
            without,
            l,
            or_letters,
            ..
        } = r
        else {
            continue;
        };
        if without.as_ref().is_some_and(|w| w.any_in(b)) || or_letters.chars().any(|c| b.has(c)) {
            continue;
        }
        if !l.is_empty() && !l.iter().any(|n| l_value == Some(f64::from(*n))) {
            continue;
        }
        if let Some(code) = codes.iter().find(|c| b.has_code(**c))
            && !hits.iter().any(|(_, seen, _)| seen == code)
        {
            let with = l_word.filter(|_| !l.is_empty());
            let with = with.map_or_else(String::new, |w| format!(" {}", w.raw));
            hits.push((r, *code, with));
        }
    }
    for (r, code, with) in hits {
        let msg = format!("{}{}{with} with no axis word", code.0, fmt_num(code.1));
        cx.emit(r, "axis-word-required", b.line, msg);
    }
}
