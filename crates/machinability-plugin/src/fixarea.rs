//! The text under the panel's fix buttons for the chosen row (CamCraftLabs#309): what each button
//! would do. A sharp inside corner has two fixes, the round and the corner relief
//! (CamCraftLabs#1285): the one that the advice puts first is said first, and then when to take
//! which. Split from list.rs.
//! Provenance: our own wording and order.

use crate::list::{FIXABLE, Kind, Model, find, kind};
use crate::panel::mm;
use crate::text::{t, tf};

/// What the fixes do on the chosen row, or, for a rule with no automatic fix, the rule's
/// suggested changes from rules.json.
pub fn chosen(m: &Model, row: Option<&str>) -> Vec<String> {
    let r = mm(m.radius);
    let sharp: usize = m
        .rules
        .iter()
        .filter(|x| x.rule_id == FIXABLE)
        .map(|x| x.count)
        .sum();
    let found = row.and_then(|row| find(m, row).map(|(rule, problem)| (rule, problem, row)));
    let Some((rule, problem, row)) = found else {
        return vec![if sharp > 0 {
            tf("fix.area.click", &[("n", &sharp), ("radius", &r)])
        } else if m.rules.is_empty() {
            t("fix.area.nothing").to_string()
        } else {
            t("fix.area.no_automatic").to_string()
        }];
    };
    let fixes = kind(row).and_then(|(_, n)| m.fixes.iter().find(|f| f.finding == n));
    if rule.rule_id == FIXABLE {
        let what = match (kind(row), problem) {
            (Some((Kind::Finding, _)), _) => t("fix.area.this").to_string(),
            // A list saved before the numbers were kept takes the wider `Pick::Like` (fix.rs).
            (Some((Kind::Problem, _)), Some(p)) if p.findings.is_empty() => {
                tf("fix.area.like_old", &[("n", &p.count)])
            }
            (Some((Kind::Problem, _)), Some(p)) => tf("fix.area.like", &[("n", &p.count)]),
            _ => tf("fix.area.all", &[("n", &rule.count)]),
        };
        let round = tf("fix.area.chosen", &[("what", &what), ("radius", &r)]);
        let Some(f) = fixes else {
            return vec![round];
        };
        // The cost is the same for each shape: only the first line says it.
        let stop = machinability::text::full_stop();
        let cost = format!("{}{stop}", machinability::relief::cost());
        let mut said = false;
        let relief = f.lines.iter().map(|l| match l.strip_suffix(cost.as_str()) {
            Some(what) if std::mem::replace(&mut said, true) => format!("- {what}{stop}"),
            _ => format!("- {l}"),
        });
        let mut out = Vec::new();
        if f.first {
            out.push(t("fix.area.square").to_string());
            out.extend(relief);
            out.push(round);
        } else {
            out.push(round);
            out.extend(relief);
        }
        out.push(t("fix.area.which").to_string());
        return out;
    }
    // A hole, a small radius, a round edge or a deep slot (CamCraftLabs#312, #573): the fix
    // buttons act on the row's first finding.
    if let Some(f) = fixes {
        let mut out = vec![tf("fix.area.buttons", &[("n", &f.finding)])];
        out.extend(f.lines.iter().map(|l| format!("- {l}")));
        return out;
    }
    let mut out = vec![tf("fix.area.suggested", &[("rule", &rule.title)])];
    if let Ok(rules) = machinability::rules::rules()
        && let Some(def) = rules.rules.get(&rule.rule_id)
    {
        out.extend(def.suggestions.iter().map(|s| format!("- {}", s.fix)));
    }
    out
}
