//! The rule table (data/mold/rules.json) and the builder of findings in the shared form
//! (CamCraftLabs#34). A rule has the form of data/machinability/rules.json, plus the `limits`
//! that the checks use. Provenance: our own rule texts; sources are named in the data.

use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use machinability::geom::V;
use machinability::rules::Rule;
use serde::Deserialize;
use std::collections::BTreeMap;

const RULES_JSON: &str = include_str!("../../../data/mold/rules.json");

/// The tool name in every finding.
pub const TOOL: &str = "mold";

#[derive(Debug, Deserialize)]
pub struct MoldRule {
    #[serde(flatten)]
    pub rule: Rule,
    #[serde(default)]
    pub limits: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
pub struct Rules {
    pub rules: BTreeMap<String, MoldRule>,
}

pub fn rules() -> Result<Rules, String> {
    parse_rules(RULES_JSON)
}

pub fn parse_rules(json: &str) -> Result<Rules, String> {
    serde_json::from_str(json).map_err(|e| format!("mold rules.json: {e}"))
}

impl Rules {
    /// A number of a rule's `limits`; an error names the rule and the key.
    pub fn limit(&self, rule: &str, key: &str) -> Result<f64, String> {
        self.rules
            .get(rule)
            .and_then(|r| r.limits.get(key))
            .copied()
            .ok_or(format!("mold rules.json: {rule} has no limit '{key}'"))
    }
}

/// Problems with the sources of the table, as the machinability source check: every rule
/// names a source; a page list lines up with the books; a checked rule gives every page.
pub fn check_sources(rules: &Rules) -> Vec<String> {
    let mut out = Vec::new();
    for (id, m) in &rules.rules {
        let r = &m.rule;
        if r.source.trim().is_empty() {
            out.push(format!("{id}: no source"));
            continue;
        }
        let books = r.source.split("; ").count();
        if r.pages.iter().any(|p| p.trim().is_empty()) {
            out.push(format!("{id}: empty page"));
        }
        if r.pages.len() != books && (r.source_checked || !r.pages.is_empty()) {
            out.push(format!(
                "{id}: {} page(s) for {books} source(s)",
                r.pages.len()
            ));
        }
        if r.suggestions.is_empty() {
            out.push(format!("{id}: no suggestion"));
        }
        if m.limits.values().any(|v| !v.is_finite() || *v <= 0.0) {
            out.push(format!("{id}: a limit that is not a number above 0"));
        }
    }
    out
}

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
    let rule = rules.rules.get(s.rule).map(|m| &m.rule);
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
        None => ("unknown rule", "", None, None, Severity::Note, Vec::new()),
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
