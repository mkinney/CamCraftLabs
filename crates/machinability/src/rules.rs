//! The rule table (data/machinability/rules.json) and the builder of findings in the
//! shared form (CamCraftLabs#34). Provenance: our own rule texts; sources are named in the data.

use crate::geom::V;
use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use serde::Deserialize;
use std::collections::BTreeMap;

const RULES_JSON: &str = include_str!("../../../data/machinability/rules.json");

#[derive(Debug, Deserialize)]
pub struct Weights {
    pub will_fail: f64,
    pub costly: f64,
    pub note: f64,
    pub repeat_factor: f64,
    pub repeat_cap: f64,
    pub impossible_score_cap: f64,
}

#[derive(Debug, Deserialize)]
pub struct RuleSuggestion {
    pub fix: String,
    pub trade_off: String,
}

#[derive(Debug, Deserialize)]
pub struct Rule {
    pub severity: Severity,
    pub title: String,
    pub why: String,
    pub source: String,
    pub source_checked: bool,
    pub suggestions: Vec<RuleSuggestion>,
}

#[derive(Debug, Deserialize)]
pub struct Rules {
    pub weights: Weights,
    pub rules: BTreeMap<String, Rule>,
}

pub fn rules() -> Result<Rules, String> {
    serde_json::from_str(RULES_JSON).map_err(|e| format!("machinability rules.json: {e}"))
}

/// A finding with the faces and the point that the picture marks.
#[derive(Debug, Clone)]
pub struct Hit {
    pub finding: Finding,
    pub faces: Vec<usize>,
    pub at: V,
}

pub struct HitSpec<'a> {
    pub rule: &'a str,
    pub severity: Option<Severity>,
    pub what: String,
    pub detail: String,
    /// Measured value and the limit, both with their unit.
    pub measure: Option<(String, String)>,
    /// Text that is added to the rule's reason (the numbers of this case).
    pub extra: String,
    pub faces: Vec<usize>,
    pub at: V,
}

pub fn hit(rules: &Rules, s: HitSpec) -> Hit {
    let rule = rules.rules.get(s.rule);
    let (title, why, source, sev, sugg) = match rule {
        Some(r) => (
            r.title.as_str(),
            r.why.as_str(),
            r.source.as_str(),
            r.severity,
            r.suggestions
                .iter()
                .map(|g| Suggestion {
                    fix: g.fix.clone(),
                    trade_off: g.trade_off.clone(),
                    confidence: Confidence::Sure,
                })
                .collect::<Vec<_>>(),
        ),
        None => ("unknown rule", "", "", Severity::Note, Vec::new()),
    };
    let (measured, limit) = match s.measure {
        Some((m, l)) => (Some(m), Some(l)),
        None => (None, None),
    };
    let text = if s.extra.is_empty() {
        why.to_string()
    } else {
        format!("{why} {}", s.extra)
    };
    let finding = Finding {
        tool: "machinability".into(),
        rule_id: s.rule.into(),
        severity: s.severity.unwrap_or(sev),
        what: format!("{title}: {}", s.what),
        location: Location {
            detail: Some(s.detail),
            ..Location::default()
        },
        why: Why {
            text,
            measured,
            limit,
            source: Source {
                document: (!source.is_empty()).then(|| {
                    if rule.is_some_and(|r| !r.source_checked) {
                        format!("{source} (page not yet checked)")
                    } else {
                        source.to_string()
                    }
                }),
                page: None,
                ncfact: None,
            },
        },
        no_safe_suggestion: sugg
            .is_empty()
            .then(|| "no suggestion in the rule table".to_string()),
        suggestions: sugg,
    };
    Hit {
        finding,
        faces: s.faces,
        at: s.at,
    }
}

pub fn p3(v: V) -> String {
    format!("({:.1}, {:.1}, {:.1})", v[0], v[1], v[2])
}
