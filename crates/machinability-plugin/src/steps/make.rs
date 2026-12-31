//! Makes the steps of the tab Fix from a rating (CamCraftLabs#1386): one for each rule with a
//! place that stops the part or makes it costly, and their order. What the button does there is
//! ways.rs's.
//! Provenance: our own rules of order; the findings and the fixes are the machinability crate's.

use super::{Step, Steps, places, whys};
use crate::list::{Model, Rule};
use crate::on::On;
use crate::text::tf;
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::holefix::{Offer, Round, SMALL_RADIUS};
use machinability::text::full_stop;
use machinability::{Analysis, Settings};
use plugin_panel::steps::{Rank, order};

/// The pairs `(first, then)`: widening a slot or a pocket moves its walls, so it can make a
/// neighbouring wall too thin. The wall is set first, and the slot is widened as far as it lets.
/// A larger radius needs a wide enough slot, so the slot is widened before its radius grows.
pub const PAIRS: [(&str, &str); 3] = [
    ("MACH-THIN-WALL", "MACH-DEEP-NARROW"),
    ("MACH-THIN-WALL", "MACH-SLOT-DEPTH"),
    ("MACH-DEEP-NARROW", SMALL_RADIUS),
];

/// What a rating gives the steps.
pub struct Rating<'a> {
    pub analysis: &'a Analysis,
    pub brep: &'a Brep,
    /// The findings' row ids (report::rows).
    pub ids: &'a [String],
    pub offers: &'a [Offer],
    pub settings: &'a Settings,
    /// The radius that the round takes.
    pub radius: f64,
}

fn must(s: Severity) -> bool {
    matches!(s, Severity::Unsafe | Severity::WillFail)
}

/// `text` as a sentence: with a full stop when it has no end mark.
pub(crate) fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?', '。', '！', '？', '।']) {
        text.to_string()
    } else {
        format!("{text}{}", full_stop())
    }
}

/// The steps of the rating `r`, whose list is `model` and whose buttons do what `on` says.
pub fn steps(r: &Rating, model: &Model, on: &On) -> Steps {
    let findings = &r.analysis.report.findings;
    let count = |of: &dyn Fn(Severity) -> bool| findings.iter().filter(|f| of(f.severity)).count();
    let list: Vec<(Step, f64)> = model
        .rules
        .iter()
        .filter_map(|rule| step(r, rule, on).map(|s| (s, rule.points)))
        .collect();
    let ranks: Vec<Rank> = list
        .iter()
        .map(|(s, points)| Rank {
            rule: &s.rule_id,
            to_fix: s.to_fix,
            button: !s.ways.is_empty(),
            points: *points,
        })
        .collect();
    Steps {
        list: order(&ranks, &PAIRS)
            .into_iter()
            .map(|i| list[i].0.clone())
            .collect(),
        must: count(&must),
        consider: count(&|s| s == Severity::Costly),
        notes: count(&|s| s == Severity::Note),
        ..Steps::default()
    }
}

fn step(r: &Rating, rule: &Rule, on: &On) -> Option<Step> {
    // The findings of the rule that are more than a note, with their numbers from 0.
    let found: Vec<(usize, &Finding)> = r
        .analysis
        .report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.rule_id == rule.rule_id && f.severity != Severity::Note)
        .collect();
    // The worst place says why.
    let (_, worst) = found
        .iter()
        .find(|(_, f)| must(f.severity))
        .or(found.first())?;
    let measured = match (&worst.why.measured, &worst.why.limit) {
        (Some(m), Some(l)) => Some(tf("step.measured", &[("measured", m), ("limit", l)])),
        _ => None,
    };
    let numbers: Vec<usize> = found.iter().map(|(n, _)| *n).collect();
    let ways = on.ways(&rule.id).to_vec();
    Some(Step {
        rule_id: rule.rule_id.clone(),
        title: rule.title.clone(),
        to_fix: must(worst.severity),
        count: found.len(),
        row: rule.id.clone(),
        place: places::place(r.brep, r.analysis, &numbers, super::has_faces(&rule.id)),
        measured,
        short: whys::short(&rule.rule_id, &worst.why.text),
        why: worst.why.text.clone(),
        source: worst.why.source.show(),
        blocked: on.why(&rule.id).map(String::from),
        by_hand: worst.suggestions.iter().map(|s| sentence(&s.fix)).collect(),
        ways,
    })
}

/// Why the radius of finding `n` (from 0) cannot grow to the tool, when it is one (growroom.rs).
pub(crate) fn no_room(r: &Rating, rule: &str, n: usize) -> Option<String> {
    if rule != SMALL_RADIUS {
        return None;
    }
    let s = Settings {
        tool_min_radius: r.analysis.tool_min_radius,
        ..Settings::default()
    };
    let round: Round = machinability::holefix::round(r.brep, r.analysis, n + 1, &s).ok()?;
    crate::growroom::blocked(r.brep, &round)
}
