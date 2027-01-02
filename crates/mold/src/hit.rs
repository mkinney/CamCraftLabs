//! The builder of part-check findings in the shared form (CamCraftLabs#34), from a rule of the
//! mold rule table (data/mold/rules.json) and the numbers of one case (CamCraftLabs#232).
//! Provenance: our own code; the rule texts and sources are in the data.

use crate::catalog::t;
use crate::rules::Rules;
use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use machinability::geom::V;

/// The tool name in every finding.
pub const TOOL: &str = "mold";

/// A finding with the faces and the point that it marks.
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
    /// Text added to the rule's reason (the numbers of this case).
    pub extra: String,
    /// A fix that comes first, before the fixes of the rule table (for example the draft step).
    pub first_fix: Option<Suggestion>,
    pub faces: Vec<usize>,
    pub at: V,
}

pub fn hit(rules: &Rules, s: HitSpec) -> Hit {
    let rule = rules.rules.get(s.rule);
    let (title, why, document, page, sev, mut sugg) = match rule {
        Some(r) => (
            r.title.as_str(),
            r.why.as_str(),
            (!r.source.is_empty()).then(|| r.document()),
            r.page(),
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
        None => (
            t("rule.unknown"),
            "",
            None,
            None,
            Severity::Note,
            Vec::new(),
        ),
    };
    if let Some(f) = s.first_fix {
        sugg.insert(0, f);
    }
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
        tool: TOOL.into(),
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
                document,
                page,
                ncfact: None,
            },
        },
        no_safe_suggestion: sugg.is_empty().then(|| t("rule.no_fix").to_string()),
        suggestions: sugg,
    };
    Hit {
        finding,
        faces: s.faces,
        at: s.at,
    }
}

/// What a picture marks for each of the findings, in their order.
pub(crate) fn marks_of(hits: &[Hit]) -> Vec<crate::check::Mark> {
    hits.iter()
        .map(|h| crate::check::Mark {
            rule_id: h.finding.rule_id.clone(),
            faces: h.faces.clone(),
            at: h.at,
        })
        .collect()
}

/// `F3, F7, F9` for a list of face ids.
pub fn face_list(ids: &[usize]) -> String {
    ids.iter()
        .map(|f| format!("F{f}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn p3(v: V) -> String {
    machinability::rules::p3(v)
}
