//! JSON reports for the page: the list of controls, and the findings for one program.
//! Original design; the shape is what `web/app.js` reads (see docs/nclint-web.md).

use camcraft_nclint::{Finding, Impact, RuleSet, Severity, lint};
use serde_json::{Value, json};

/// Where a rule file is public, so that the page can link to a rule's fact.
/// The link names the commit or tag given at build time in `NCLINT_WEB_REF` (set by build.sh),
/// so it shows the rules that are in the build; `main` when it is not set.
fn rules_url() -> String {
    let git_ref = option_env!("NCLINT_WEB_REF")
        .filter(|r| !r.is_empty())
        .unwrap_or("main");
    format!("https://github.com/mkinney/CamCraftLabs/blob/{git_ref}/crates/camcraft-nclint/rules")
}

/// The controls that have a built-in rule set: `[{"id", "title"}]`, in id order.
pub fn controls_json() -> String {
    let list: Vec<Value> = RuleSet::builtin_controls()
        .map(|id| {
            let title = RuleSet::builtin(id).map(|s| s.title).unwrap_or_default();
            json!({ "id": id, "title": title })
        })
        .collect();
    Value::Array(list).to_string()
}

/// Lints `program` with the rule set of `control`. Always valid JSON: `{"ok": true, ...}` with
/// the findings, or `{"ok": false, "error": "..."}` when the control is unknown.
pub fn lint_json(control: &str, program: &str) -> String {
    match RuleSet::builtin(control) {
        Ok(set) => {
            let findings: Vec<Value> = lint(program, &set)
                .iter()
                .map(|f| finding_json(control, f))
                .collect();
            json!({ "ok": true, "control": control, "title": set.title, "findings": findings })
        }
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
    .to_string()
}

fn finding_json(control: &str, f: &Finding) -> Value {
    let suggest: Vec<Value> = f
        .advice
        .suggest
        .iter()
        .map(|s| json!({ "fix": s.fix, "trade_off": s.trade_off, "sure": s.sure }))
        .collect();
    let severity = match f.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    json!({
        "line": f.line,
        "rule": f.rule,
        "severity": severity,
        "message": f.message,
        "doc": f.doc,
        "page": f.page,
        "fact": f.fact,
        "fact_url": format!("{}/{control}.json", rules_url()),
        "block": f.block,
        "measured": f.measured.as_ref().map(|(a, b)| json!([a, b])),
        "impact": f.advice.impact.map(impact_name),
        "why": f.advice.why,
        "suggest": suggest,
        "no_safe_suggestion": f.advice.no_safe_suggestion,
    })
}

fn impact_name(i: Impact) -> &'static str {
    match i {
        Impact::Unsafe => "unsafe",
        Impact::WillFail => "will_fail",
        Impact::Costly => "costly",
        Impact::Note => "note",
    }
}
