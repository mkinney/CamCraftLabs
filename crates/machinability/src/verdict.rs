//! The verdict of a score, in words. Provenance: our own scoring (docs/machinability.md).

use crate::outlook::Outlook;
use crate::text::{t, tr};

/// The verdict of the score, or of the `outlook` of a part with a finding that says "cannot be made"
/// (CamCraftLabs#1644); a bent sheet part adds that it is better made another way (CamCraftLabs#314).
pub(crate) fn verdict(outlook: Option<&Outlook>, sheet: bool, score: f64) -> String {
    let v = outlook.map_or_else(|| plain_verdict(score), Outlook::text);
    if sheet {
        tr!("verdict.sheet", verdict = v)
    } else {
        v
    }
}

fn plain_verdict(score: f64) -> String {
    let id = if score >= 90.0 {
        "verdict.easy"
    } else if score >= 70.0 {
        "verdict.moderate"
    } else {
        "verdict.hard"
    };
    t(id).into()
}
