//! The verdict of a score, in words. Provenance: our own scoring (docs/machinability.md).

use crate::text::{t, tr};

/// The verdict of the score; a bent sheet part adds that it is better made another way
/// (CamCraftLabs#314).
pub(crate) fn verdict(impossible: bool, sheet: bool, score: f64) -> String {
    let v = plain_verdict(impossible, score);
    if sheet {
        tr!("verdict.sheet", verdict = v)
    } else {
        v
    }
}

fn plain_verdict(impossible: bool, score: f64) -> String {
    let id = if impossible {
        "verdict.impossible"
    } else if score >= 90.0 {
        "verdict.easy"
    } else if score >= 70.0 {
        "verdict.moderate"
    } else {
        "verdict.hard"
    };
    t(id).into()
}
