//! The score of a part: the points that each rule takes off, and the order of the score table.
//! Provenance: our own scoring (data/machinability/rules.json weights).

use crate::groups::{self, Group};
use crate::rules::Rules;
use findings::Severity;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize)]
pub struct Deduction {
    pub rule_id: String,
    /// The rule's title from rules.json (CamCraftLabs#282: the score table shows it).
    pub title: String,
    /// The worst severity of the rule's findings (the colour dot of the score table).
    pub severity: Severity,
    /// The number of places (findings) of the rule.
    pub count: usize,
    /// The number of problems (groups) of the rule.
    pub problems: usize,
    pub points: f64,
}

/// The title of a rule in rules.json; the id when the table has no such rule.
pub(crate) fn title(r: &Rules, id: &str) -> String {
    r.rules
        .get(id)
        .map_or_else(|| id.to_string(), |rule| rule.title.clone())
}

/// The order of the score table (CamCraftLabs#282): most points off first, then the worst
/// severity, then the rule id, so that equal rows always come in the same order.
pub fn sort_deductions(d: &mut [Deduction]) {
    d.sort_by(|a, b| {
        b.points
            .total_cmp(&a.points)
            .then(a.severity.cmp(&b.severity))
            .then(a.rule_id.cmp(&b.rule_id))
    });
}

/// 100 minus the points of each rule (`groups::rule_points`): the first problem of a rule
/// costs its weight by severity, a further problem of the rule a quarter, a further place of
/// one problem a small share up to a cap; one rule costs at most twice its weight. A group with
/// its own points (a graded rule, MACH-NEAR-TRAVEL) adds those instead, under the same cap. One with
/// 0 points (a short ledge, CamCraftLabs#1686) leaves the points of the rule's other groups as they are.
pub(crate) fn score<'a>(
    r: &Rules,
    groups: impl Iterator<Item = (&'a Group, Option<f64>)>,
) -> (f64, Vec<Deduction>) {
    let w = &r.weights;
    // rule -> (places of each problem, the largest weight, the worst severity, sum of graded points,
    // the problems and the places without points)
    type Rule = (Vec<usize>, f64, Severity, Option<f64>, [usize; 2]);
    let mut by_rule: BTreeMap<&str, Rule> = BTreeMap::new();
    for (g, own) in groups {
        let weight = groups::weight(g.severity, w);
        let e = by_rule.entry(g.rule_id.as_str()).or_insert((
            Vec::new(),
            weight,
            g.severity,
            None,
            [0; 2],
        ));
        if own == Some(0.0) {
            e.4 = [e.4[0] + 1, e.4[1] + g.count];
        } else {
            e.0.push(g.count);
        }
        e.1 = e.1.max(weight);
        e.2 = e.2.min(g.severity);
        if let Some(p) = own.filter(|p| *p > 0.0) {
            e.3 = Some(e.3.unwrap_or(0.0) + p);
        }
    }
    let mut total = 0.0;
    let mut list = Vec::new();
    for (id, (places, weight, severity, graded, free)) in by_rule {
        let points = match graded {
            Some(sum) => sum.min(weight * w.repeat_cap),
            None => groups::rule_points(weight, &places, w),
        };
        total += points;
        list.push(Deduction {
            rule_id: id.into(),
            title: title(r, id),
            severity,
            count: places.iter().sum::<usize>() + free[1],
            problems: places.len() + free[0],
            points,
        });
    }
    ((100.0 - total).max(0.0), list)
}
