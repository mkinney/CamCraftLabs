//! Markdown renderer of the shared finding form (for PR comments).

use crate::{Confidence, Finding};

/// Renders findings as one Markdown list, most serious first.
pub fn render_markdown(findings: &[Finding]) -> String {
    let mut sorted: Vec<&Finding> = findings.iter().collect();
    sorted.sort_by_key(|f| f.severity);
    if sorted.is_empty() {
        return "No findings.\n".to_string();
    }
    let mut s = String::new();
    for f in sorted {
        s.push_str(&format!(
            "- **{}** `{}` {}\n",
            f.severity.label(),
            f.rule_id,
            f.what
        ));
        let l = &f.location;
        let mut at = Vec::new();
        if let Some(x) = &l.file {
            at.push(format!("`{x}`"));
        }
        if let Some(n) = l.line {
            at.push(format!("line {n}"));
        }
        if let Some(x) = &l.detail {
            at.push(x.clone());
        }
        s.push_str(&format!("  - where: {}\n", at.join(", ")));
        if let Some(b) = &l.block {
            s.push_str(&format!("  - block: `{b}`\n"));
        }
        s.push_str(&format!("  - why: {}\n", f.why.text));
        if let (Some(m), Some(x)) = (&f.why.measured, &f.why.limit) {
            s.push_str(&format!("  - measured {m}, limit {x}\n"));
        }
        s.push_str(&format!("  - source: {}\n", f.why.source.show()));
        for x in &f.suggestions {
            let unsure = match x.confidence {
                Confidence::Sure => "",
                Confidence::Unsure => " _(not sure)_",
            };
            s.push_str(&format!(
                "  - suggestion: {}{unsure} (trade-off: {})\n",
                x.fix, x.trade_off
            ));
        }
        if let Some(r) = &f.no_safe_suggestion {
            s.push_str(&format!("  - no safe suggestion: {r}\n"));
        }
    }
    s
}
