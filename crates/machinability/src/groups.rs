//! Repeated findings as one problem (CamCraftLabs#263): findings of one rule with the same
//! severity, measured value, limit and reason are one group, shown once with the list of its
//! places. Every finding stays in the report; a group only names its findings.
//! Provenance: our own code.

use findings::{Finding, Severity};
use serde::Serialize;

/// One problem and the places where it is found.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Group {
    /// The index of the group in `Analysis::groups`; each mark names its group by it.
    pub id: usize,
    pub rule_id: String,
    pub severity: Severity,
    /// The title of the rule (the part of `what` before the first `": "`).
    pub title: String,
    pub measured: Option<String>,
    pub limit: Option<String>,
    /// The reason, the same for every place of the group.
    pub why: String,
    /// The number of places (findings) of this problem.
    pub count: usize,
    /// The findings of the group: indexes in `report.findings` (and in `marks`).
    pub findings: Vec<usize>,
}

/// The title of a finding's rule: its `what` up to the first `": "`.
pub fn title(f: &Finding) -> &str {
    f.what.split_once(": ").map_or(f.what.as_str(), |(t, _)| t)
}

/// The place of one finding of a group: where it is, and what differs from the other places.
pub fn place(f: &Finding) -> String {
    let what = f.what.split_once(": ").map_or("", |(_, w)| w);
    match (f.location.detail.as_deref(), what) {
        (Some(d), "") => d.to_string(),
        (Some(d), w) => format!("{d}: {w}"),
        (None, w) => w.to_string(),
    }
}

fn same(g: &Group, f: &Finding) -> bool {
    g.rule_id == f.rule_id
        && g.severity == f.severity
        && g.measured == f.why.measured
        && g.limit == f.why.limit
        && g.why == f.why.text
}

/// The groups of `findings`, in the order of their first finding, and the group of each finding.
pub fn group(findings: &[Finding]) -> (Vec<Group>, Vec<usize>) {
    let mut groups: Vec<Group> = Vec::new();
    let mut of = Vec::with_capacity(findings.len());
    for (i, f) in findings.iter().enumerate() {
        let id = match groups.iter().position(|g| same(g, f)) {
            Some(id) => id,
            None => {
                groups.push(Group {
                    id: groups.len(),
                    rule_id: f.rule_id.clone(),
                    severity: f.severity,
                    title: title(f).to_string(),
                    measured: f.why.measured.clone(),
                    limit: f.why.limit.clone(),
                    why: f.why.text.clone(),
                    count: 0,
                    findings: Vec::new(),
                });
                groups.len() - 1
            }
        };
        if let Some(g) = groups.get_mut(id) {
            g.count += 1;
            g.findings.push(i);
        }
        of.push(id);
    }
    (groups, of)
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The summary line: "1 problem in 72 places", or "no findings".
pub fn summary(groups: &[Group]) -> String {
    if groups.is_empty() {
        return "no findings".into();
    }
    let places: usize = groups.iter().map(|g| g.count).sum();
    format!(
        "{} in {}",
        plural(groups.len(), "problem", "problems"),
        plural(places, "place", "places")
    )
}

/// The first finding of a group, which carries the reason, sources and fixes of all of them.
fn first<'a>(findings: &'a [Finding], g: &Group) -> Option<&'a Finding> {
    g.findings.first().and_then(|&i| findings.get(i))
}

fn places<'a>(findings: &'a [Finding], g: &'a Group) -> impl Iterator<Item = &'a Finding> {
    g.findings.iter().filter_map(|&i| findings.get(i))
}

/// Plain text: a group of one place as the shared form prints a finding; a larger group once,
/// with its count, and then the list of its places.
pub fn render_text(findings: &[Finding], groups: &[Group]) -> String {
    let mut s = String::new();
    for g in groups {
        let Some(f) = first(findings, g) else {
            continue;
        };
        let one = findings::render_text(f);
        if g.count == 1 {
            s.push_str(&one);
            s.push('\n');
            continue;
        }
        let file = f.location.file.as_deref().unwrap_or("part");
        s.push_str(&format!(
            "{file}: {} [{}] {}: {}\n",
            g.severity.label(),
            g.rule_id,
            g.title,
            plural(g.count, "place", "places")
        ));
        // The body of the shared form (reason, measure, source, fixes) once.
        s.push_str(one.split_once('\n').map_or("", |(_, body)| body));
        s.push_str(&format!("    places ({}):\n", g.count));
        for (k, p) in places(findings, g).enumerate() {
            s.push_str(&format!("      {}. {}\n", k + 1, place(p)));
        }
        s.push('\n');
    }
    s
}

/// Markdown: the summary line, then one list item for each group; the places of a larger group
/// are in a list that is collapsed by default.
pub fn render_markdown(findings: &[Finding], groups: &[Group]) -> String {
    if groups.is_empty() {
        return "No findings.\n".into();
    }
    let mut s = format!("{}.\n\n", capital(&summary(groups)));
    for g in groups {
        let Some(f) = first(findings, g) else {
            continue;
        };
        let one = findings::render_markdown(std::slice::from_ref(f));
        if g.count == 1 {
            s.push_str(&one);
            continue;
        }
        s.push_str(&format!(
            "- **{}** `{}` {}: {}\n",
            g.severity.label(),
            g.rule_id,
            g.title,
            plural(g.count, "place", "places")
        ));
        // Skip the shared form's head and "where" lines; the places follow below.
        for line in one.lines().skip(2) {
            s.push_str(line);
            s.push('\n');
        }
        s.push_str(&format!(
            "  <details><summary>{}</summary>\n\n",
            plural(g.count, "place", "places")
        ));
        for p in places(findings, g) {
            s.push_str(&format!("  - {}\n", place(p)));
        }
        s.push_str("\n  </details>\n");
    }
    s
}

fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next()
        .map(|x| x.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// The points one rule takes off (CamCraftLabs#263, docs/decisions/263-grouped-findings.md):
/// the first problem its full weight, each further problem of the rule (another value)
/// `repeat_factor` of it, each further place of one problem `place_factor` of it up to
/// `place_cap` of it for that problem; the rule's total is at most `repeat_cap` times its weight.
pub fn rule_points(weight: f64, places: &[usize], w: &crate::rules::Weights) -> f64 {
    let mut total = 0.0;
    for (k, &n) in places.iter().enumerate() {
        let first = if k == 0 { 1.0 } else { w.repeat_factor };
        let more = (w.place_factor * n.saturating_sub(1) as f64).min(w.place_cap);
        total += weight * (first + more);
    }
    total.min(weight * w.repeat_cap)
}

/// The severity weight of a finding (will fail and unsafe alike).
pub fn weight(s: Severity, w: &crate::rules::Weights) -> f64 {
    match s {
        Severity::Unsafe | Severity::WillFail => w.will_fail,
        Severity::Costly => w.costly,
        Severity::Note => w.note,
    }
}

#[cfg(test)]
#[path = "groups_tests.rs"]
mod tests;
