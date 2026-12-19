//! The builder of part-check findings in the shared form (CamCraftLabs#34), from a rule of the
//! mold rule table (data/mold/rules.json) and the numbers of one case (CamCraftLabs#232).
//! Provenance: our own code; the rule texts and sources are in the data.

use crate::rules::Rules;
use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};
use machinability::geom::V;

/// The tool name in every finding.
pub const TOOL: &str = "mold";

/// The rules of the table that the part check runs (CamCraftLabs#232). The other rules of the
/// table (CamCraftLabs#231) are data for later checks.
pub const PART_RULES: [&str; 19] = [
    "MOLD-DRAFT",
    "MOLD-DRAFT-TEXTURE",
    "MOLD-UNDERCUT",
    "MOLD-STRIP",
    "MOLD-SIDE-ACTION",
    "MOLD-THREAD",
    "MOLD-WALL",
    "MOLD-WALL-UNIFORM",
    "MOLD-WALL-VAR",
    "MOLD-THICK",
    "MOLD-CORNER",
    "MOLD-RIB",
    "MOLD-RIB-TIP",
    "MOLD-GUSSET",
    "MOLD-BOSS",
    "MOLD-HOLE-EDGE",
    "MOLD-BOSS-GAP",
    "MOLD-HINGE",
    "MOLD-HOLE-FLOOR",
];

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
