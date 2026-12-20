//! Skip moves (G31, the skip function of ISO 6983): the words that a control needs in the block.
//! The rules and their facts come from the binding. Our own code (CamCraftLabs#663).

use camcraft_nclint::token::Block;

use crate::binding::Rule;
use crate::run::Ctx;

/// The axes that a skip move can name.
const AXES: [char; 6] = ['X', 'Y', 'Z', 'A', 'B', 'C'];

/// Checks the words of one G31 block.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if !b.has('F') {
        cx.with_rules(
            |r| matches!(r, Rule::SkipFeed { .. }),
            |cx, r| {
                let msg = "G31 with no F word in its block".to_string();
                cx.emit(r, "skip-feed", b.line, msg);
            },
        );
    }
    if !AXES.iter().any(|l| b.has(*l)) {
        cx.with_rules(
            |r| matches!(r, Rule::SkipAxis { .. }),
            |cx, r| {
                let msg = "G31 with no axis word (X, Y, Z, A, B or C)".to_string();
                cx.emit(r, "skip-axis", b.line, msg);
            },
        );
    }
}
