//! The score and verdict of a mold check (CamCraftLabs#567): a refusal when a finding says the
//! part cannot be made as designed, else 100 less the points of the costly rules.
//! Provenance: our own method; the weights are in data/mold/score.json.

use crate::catalog::{t, tr};
use findings::{Finding, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weights {
    pub note: String,
    pub source: String,
    /// Points of the first costly finding of a rule.
    pub costly: f64,
    /// The share of `costly` for each further finding of the same rule.
    pub repeat_factor: f64,
    /// One rule costs at most this many times `costly`.
    pub repeat_cap: f64,
}

pub fn weights() -> Result<Weights, String> {
    serde_json::from_str(crate::SCORE_JSON).map_err(|e| tr!("score.bad_file", error = e))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Nothing but notes.
    Ready,
    /// Can be made, but findings add cost.
    Costly,
    /// At least one finding stops the part being made as designed.
    CannotBeMade,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rating {
    pub verdict: Verdict,
    /// 0 to 100; None when the verdict is `cannot_be_made`.
    pub score: Option<u32>,
    /// One sentence with the score and the verdict.
    pub text: String,
}

pub fn rate(findings: &[Finding], w: &Weights) -> Rating {
    if findings
        .iter()
        .any(|f| matches!(f.severity, Severity::Unsafe | Severity::WillFail))
    {
        return Rating {
            verdict: Verdict::CannotBeMade,
            score: None,
            text: t("score.none").into(),
        };
    }
    let mut costly: BTreeMap<&str, usize> = BTreeMap::new();
    for f in findings.iter().filter(|f| f.severity == Severity::Costly) {
        *costly.entry(f.rule_id.as_str()).or_insert(0) += 1;
    }
    let points: f64 = costly
        .values()
        .map(|&n| {
            let times = 1.0 + w.repeat_factor * n.saturating_sub(1) as f64;
            w.costly * times.min(w.repeat_cap)
        })
        .sum();
    let score = (100.0 - points).clamp(0.0, 100.0).round() as u32;
    let (verdict, text) = if costly.is_empty() {
        (Verdict::Ready, "score.ready")
    } else {
        (Verdict::Costly, "score.costly")
    };
    Rating {
        verdict,
        score: Some(score),
        text: tr!(text, score = score),
    }
}
