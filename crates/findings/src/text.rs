//! Terminal renderer of the shared finding form.

use crate::{Confidence, Finding, Location};

fn place(l: &Location) -> String {
    let mut s = String::new();
    if let Some(f) = &l.file {
        s.push_str(f);
    }
    if let Some(n) = l.line {
        if !s.is_empty() {
            s.push(':');
        }
        s.push_str(&n.to_string());
    }
    if let Some(d) = &l.detail {
        if !s.is_empty() {
            s.push_str(", ");
        }
        s.push_str(d);
    }
    s
}

/// Renders one finding as plain text, with every field.
pub fn render_text(f: &Finding) -> String {
    let mut s = format!(
        "{}: {} [{}] {}\n",
        place(&f.location),
        f.severity.label(),
        f.rule_id,
        f.what
    );
    if let Some(b) = &f.location.block {
        s.push_str(&format!("    block: {b}\n"));
    }
    s.push_str(&format!("    why: {}\n", f.why.text));
    if let (Some(m), Some(l)) = (&f.why.measured, &f.why.limit) {
        s.push_str(&format!("    measured: {m}; limit: {l}\n"));
    }
    s.push_str(&format!("    source: {}\n", f.why.source.show()));
    for (i, x) in f.suggestions.iter().enumerate() {
        let unsure = match x.confidence {
            Confidence::Sure => "",
            Confidence::Unsure => " (not sure: check it for your job)",
        };
        s.push_str(&format!(
            "    suggestion {}: {}{unsure}\n        trade-off: {}\n",
            i + 1,
            x.fix,
            x.trade_off
        ));
    }
    if let Some(r) = &f.no_safe_suggestion {
        s.push_str(&format!("    no safe suggestion: {r}\n"));
    }
    s
}
