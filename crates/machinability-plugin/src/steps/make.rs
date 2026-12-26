//! Makes the steps of the tab Fix from a rating (CamCraftLabs#1386): one for each rule with a
//! place that stops the part or makes it costly, what the button would do there, and their order.
//! Provenance: our own rules of order; the findings and the fixes are the machinability crate's.

use super::{Step, Steps, Way, places, whys};
use crate::fixmore;
use crate::list::{FIXABLE, Model, Rule};
use crate::panel::mm;
use crate::text::{t, tf, tn};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::fix::{Pick, targets};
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
    /// The design is one body: the round and the hole fixes take no other.
    pub one_body: bool,
}

fn must(s: Severity) -> bool {
    matches!(s, Severity::Unsafe | Severity::WillFail)
}

/// `text` as a sentence: with a full stop when it has no end mark.
fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?', '。', '！', '？']) {
        text.to_string()
    } else {
        format!("{text}{}", full_stop())
    }
}

/// The steps of the rating `r`, whose list is `model`.
pub fn steps(r: &Rating, model: &Model) -> Steps {
    let findings = &r.analysis.report.findings;
    let count = |of: &dyn Fn(Severity) -> bool| findings.iter().filter(|f| of(f.severity)).count();
    let list: Vec<(Step, f64)> = model
        .rules
        .iter()
        .filter_map(|rule| step(r, rule, model.radius).map(|s| (s, rule.points)))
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

fn step(r: &Rating, rule: &Rule, radius: f64) -> Option<Step> {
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
    let (ways, blocked) = if rule.rule_id == FIXABLE {
        corner_ways(r, rule, radius)
    } else {
        hole_ways(r, rule, &numbers)
    };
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
        blocked,
        by_hand: worst.suggestions.iter().map(|s| sentence(&s.fix)).collect(),
        ways,
    })
}

/// The ways to fix the sharp corners, all with one press: the round of the corners whose walls are
/// wide enough, and the two reliefs. The relief goes first where the finding's advice says so. The
/// second value says why no corner can be rounded.
fn corner_ways(r: &Rating, rule: &Rule, radius: f64) -> (Vec<Way>, Option<String>) {
    let mut ways = Vec::new();
    let mut blocked = None;
    if r.one_body
        && let Ok(all) = targets(r.brep, r.analysis, FIXABLE, &Pick::All)
    {
        let narrow = crate::room::room(r.brep, &all, radius);
        let fits = all.len().saturating_sub(narrow.len());
        if fits > 0 {
            let ids = ("step.round.one", "step.round.other");
            let mut text = vec![tn(ids, fits, &[("radius", &mm(radius))])];
            if !narrow.is_empty() {
                let ids = ("step.stay.one", "step.stay.other");
                text.push(tn(ids, narrow.len(), &[]));
            }
            ways.push(Way {
                entry: "fix-row".into(),
                row: rule.id.clone(),
                text,
            });
        } else {
            let first = narrow.first();
            blocked = first.map(|b| tf("step.blocked", &[("why", &b.why)]));
        }
    }
    let mut first = false;
    for entry in ["fix-relieve-diagonal", "fix-relieve-side"] {
        let of = |o: &&Offer| o.ok && fixmore::entry(o.action) == entry;
        let n = r.offers.iter().filter(of).count();
        let Some(offer) = r.offers.iter().find(of) else {
            continue;
        };
        first |= offer.first;
        let places = tn(("row.places.one", "row.places.other"), n, &[]);
        let what = format!("{}, {places}", offer.title);
        ways.push(Way {
            entry: entry.into(),
            row: rule.id.clone(),
            text: vec![tf("step.button", &[("what", &what)])],
        });
    }
    if first && ways.first().is_some_and(|w| w.entry == "fix-row") {
        ways.rotate_left(1);
    }
    (ways, blocked)
}

/// The ways to fix the first of the findings `numbers` that a button can fix: these buttons take
/// one place for each press. The second value says why no small radius can grow in its slot.
fn hole_ways(r: &Rating, rule: &Rule, numbers: &[usize]) -> (Vec<Way>, Option<String>) {
    let mut why = None;
    let mut fixable = |n: &&usize| {
        if !r.offers.iter().any(|o| o.ok && o.finding == **n + 1) {
            return false;
        }
        let narrow = no_room(r, rule, **n);
        let fits = narrow.is_none();
        why = why.take().or(narrow);
        fits
    };
    let found = numbers.iter().filter(|_| r.one_body).find(&mut fixable);
    let Some(&n) = found else {
        return (Vec::new(), why.map(|w| tf("step.blocked", &[("why", &w)])));
    };
    let ways = r
        .offers
        .iter()
        .filter(|o| o.ok && o.finding == n + 1)
        .map(|o| {
            let what = format!("{}: {}", o.title, o.text);
            let mut text = vec![tf("step.button", &[("what", &what)])];
            if numbers.len() > 1 {
                text.push(t("step.each").into());
            }
            Way {
                entry: fixmore::entry(o.action),
                row: r.ids.get(n).cloned().unwrap_or_default(),
                text,
            }
        })
        .collect();
    (ways, None)
}

/// Why the radius of finding `n` (from 0) cannot grow to the tool, when it is one (growroom.rs).
fn no_room(r: &Rating, rule: &Rule, n: usize) -> Option<String> {
    if rule.rule_id != SMALL_RADIUS {
        return None;
    }
    let s = Settings {
        tool_min_radius: r.analysis.tool_min_radius,
        ..Settings::default()
    };
    let round: Round = machinability::holefix::round(r.brep, r.analysis, n + 1, &s).ok()?;
    crate::growroom::blocked(r.brep, &round)
}
