//! The P word of a G10 that sets a work offset (L2, L20): present, an integer, and in the range of
//! the coordinate systems that the control's fact names. Each rule cites its control's fact; G10 L2
//! and L20 are the work-offset forms of RS-274/NGC (NIST IR 6556). Our own code (CamCraftLabs#663).

use camcraft_nclint::token::Block;

use crate::binding::Rule;
use crate::run::Ctx;
use crate::state::g;

/// What a block gives one rule that holds for it.
enum Outcome {
    Finding(String),
    NotChecked(String),
}

/// Checks the P word of a G10 block against each `offset-number` rule of the binding.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block) {
    if !b.has_code(g(100)) {
        return;
    }
    let Some(l) = b.word('L') else {
        return;
    };
    let rules: Vec<&Rule> = cx
        .rules()
        .map(|(r, _)| r)
        .filter(|r| matches!(r, Rule::OffsetNumber { .. }))
        .collect();
    if rules.is_empty() {
        return;
    }
    let Some(l_value) = l.value else {
        let why = format!("G10 {}: the L word is not a number, P not checked", l.raw);
        cx.report.skip(b.line, why);
        return;
    };
    let mut outcomes = Vec::new();
    for r in rules {
        if let Rule::OffsetNumber {
            l: ls, min, max, ..
        } = r
            && ls.iter().any(|n| f64::from(*n) == l_value)
            && let Some(outcome) = judge(b, &l.raw, *min, *max)
        {
            outcomes.push((r, outcome));
        }
    }
    for (r, outcome) in outcomes {
        match outcome {
            Outcome::Finding(msg) => cx.emit(r, "offset-number", b.line, msg),
            Outcome::NotChecked(why) => cx.report.skip(b.line, why),
        }
    }
}

/// The P word of one G10 block (`l` is its L word as written) against the range `min..=max`.
/// `None` when P is in the range.
fn judge(b: &Block, l: &str, min: u32, max: u32) -> Option<Outcome> {
    let range = format!("an integer from {min} to {max}");
    let Some(p) = b.word('P') else {
        return Some(Outcome::Finding(format!(
            "G10 {l} with no P word: the coordinate system must be {range}"
        )));
    };
    let Some(v) = p.value else {
        return Some(Outcome::NotChecked(format!(
            "G10 {l} {}: the P word is not a number, not checked against {range}",
            p.raw
        )));
    };
    let outside = v.fract() != 0.0 || v < f64::from(min) || v > f64::from(max);
    outside.then(|| {
        Outcome::Finding(format!(
            "G10 {l} {}: the coordinate system is not {range}",
            p.raw
        ))
    })
}
