//! What a fix button does on a row of the panel, with the count that it keeps (CamCraftLabs#1498): the
//! round of the corners whose walls are wide enough, the corner reliefs that have room beside each
//! other, and the hole and radius fixes. Each row is asked as its press asks it, with all its corners
//! together, and the tabs Fix and All show the same ways.
//! Provenance: our own rules; what fits is the machinability crate's and room.rs's.

use crate::fixmore;
use crate::list::{FIXABLE, Model, Rule, Saved};
use crate::panel::{WIDTH, mm, wrap};
use crate::relieve;
use crate::steps::Way;
use crate::steps::make::{Rating, no_room};
use crate::text::{t, tf, tn};
use findings::Severity;
use machinability::fix::{Pick, Target, targets};
use machinability::holefix::Offer;
use machinability::relief::{self, Options, Shape};
use machinability::text::full_stop;
use serde::{Deserialize, Serialize};

/// The entry of the round, and those of the two corner reliefs.
pub const ROUND: &str = "fix-row";
pub const DIAGONAL: &str = "fix-relieve-diagonal";
pub const SIDE: &str = "fix-relieve-side";

/// What the buttons do on one row.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RowWays {
    pub row: String,
    /// The first is the one that **Fix chosen** and **Fix this** take.
    pub ways: Vec<Way>,
    /// Why no corner of the row is rounded, or why nothing here has a button, when that is known.
    pub why: Option<String>,
}

/// The most rows that a reason takes above a list: more would leave no room for the list at 1280 x 720.
const REASON_ROWS: usize = 3;

/// The reason `why` for the lines above a list (CamCraftLabs#1498), and whether it is cut short there: a
/// long one about the room at a corner is only "No button rounds a corner here.", and the list has it all.
pub fn brief(why: &str) -> (String, bool) {
    let head = t("step.blocked").split("{why}").next().unwrap_or_default();
    if wrap(why, WIDTH).len() <= REASON_ROWS || head.is_empty() || !why.starts_with(head) {
        return (why.into(), false);
    }
    let head = head.trim_end_matches(|c: char| c.is_whitespace() || c == ':' || c == '：');
    (format!("{head}{}", full_stop()), true)
}

/// The ways of every row that a click can choose, for a design with `bodies` bodies.
pub fn all(r: &Rating, m: &Model, bodies: usize) -> Vec<RowWays> {
    let mut out = Vec::new();
    for rule in &m.rules {
        if rule.rule_id == FIXABLE {
            corner_rows(r, rule, bodies, &mut out);
        } else {
            hole_rows(r, rule, bodies, &mut out);
        }
    }
    out
}

/// Every row that a click can choose, with `why` no button works there.
pub fn none(m: &Model, why: &str) -> Vec<RowWays> {
    let row = |id: &String| RowWays {
        row: id.clone(),
        why: Some(why.into()),
        ..RowWays::default()
    };
    let of = |p: &crate::list::Problem| {
        let places = p.places.iter().map(|x| row(&x.id));
        std::iter::once(row(&p.id))
            .chain(places)
            .collect::<Vec<_>>()
    };
    let rule = |r: &Rule| {
        let problems = r.problems.iter().flat_map(of);
        std::iter::once(row(&r.id))
            .chain(problems)
            .collect::<Vec<_>>()
    };
    m.rules.iter().flat_map(rule).collect()
}

fn one_body(bodies: usize) -> Option<String> {
    (bodies != 1).then(|| tf("fix.area.bodies", &[("n", &bodies)]))
}

fn corner_rows(r: &Rating, rule: &Rule, bodies: usize, out: &mut Vec<RowWays>) {
    let Ok(all) = targets(r.brep, r.analysis, FIXABLE, &Pick::All) else {
        return;
    };
    let whole = corners(r, &rule.id, &all, bodies);
    for p in &rule.problems {
        let of = |numbers: &[usize]| -> Vec<Target> {
            let own = all.iter().filter(|t| numbers.contains(&t.number));
            own.cloned().collect()
        };
        let set = of(&p.findings);
        out.push(if set.len() == all.len() {
            on_row(&whole, &p.id)
        } else {
            corners(r, &p.id, &set, bodies)
        });
        for (place, n) in p.places.iter().zip(&p.findings) {
            out.push(corners(r, &place.id, &of(&[*n]), bodies));
        }
    }
    out.push(whole);
}

/// `from` for the row `row`, which has the same corners.
fn on_row(from: &RowWays, row: &str) -> RowWays {
    let mut out = from.clone();
    out.row = row.into();
    out.ways.iter_mut().for_each(|w| w.row = row.into());
    out
}

/// The round and the two reliefs of the corners `set`, all with one press. The relief goes first
/// where the finding's advice says so.
fn corners(r: &Rating, row: &str, set: &[Target], bodies: usize) -> RowWays {
    let mut out = RowWays {
        row: row.into(),
        why: one_body(bodies),
        ..RowWays::default()
    };
    let way = |entry: &str, text: Vec<String>| Way {
        entry: entry.into(),
        row: row.into(),
        text,
    };
    if out.why.is_none() {
        let narrow = crate::room::room(r.brep, set, r.radius);
        let fits = set.len().saturating_sub(narrow.len());
        if fits > 0 {
            let ids = ("step.round.one", "step.round.other");
            let mut text = vec![tn(ids, fits, &[("radius", &mm(r.radius))])];
            if !narrow.is_empty() {
                let ids = ("step.stay.one", "step.stay.other");
                text.push(tn(ids, narrow.len(), &[]));
            }
            out.ways.push(way(ROUND, text));
        } else {
            let why = narrow.first().map(|b| &b.why);
            out.why = why.map(|w| tf("step.blocked", &[("why", w)]));
        }
    }
    let numbers: Vec<usize> = set.iter().map(|t| t.number).collect();
    let mut square = false;
    for shape in [Shape::Diagonal, Shape::Side] {
        let of =
            |o: &&Offer| o.ok && o.action.relief() == Some(shape) && numbers.contains(&o.finding);
        // An offer is of one corner alone: without one there is no relief for them together.
        let Some(offer) = r.offers.iter().find(of) else {
            continue;
        };
        let done = match set {
            [_] => 1,
            // More corners than one press relieves: planning them all takes a part with hundreds over
            // SolidCraft's limit for one run (the case memory-many_faces). A click on one corner still
            // offers its relief.
            _ if set.len() > relieve::MOST => 0,
            _ => together(r, set, shape),
        };
        if done == 0 {
            continue;
        }
        square |= offer.first;
        let places = tn(("row.places.one", "row.places.other"), done, &[]);
        let what = format!("{}, {places}", offer.title);
        let mut text = vec![tf("step.button", &[("what", &what)])];
        if done < set.len() {
            text.push(tn(
                ("step.left.one", "step.left.other"),
                set.len() - done,
                &[],
            ));
        }
        let entry = if shape == Shape::Diagonal {
            DIAGONAL
        } else {
            SIDE
        };
        out.ways.push(way(entry, text));
    }
    if square && out.ways.first().is_some_and(|w| w.entry == ROUND) {
        out.ways.rotate_left(1);
    }
    out
}

/// How many of the corners `set` one press relieves: two reliefs that are too close to each other
/// are both left, and one call cuts only so many.
fn together(r: &Rating, set: &[Target], shape: Shape) -> usize {
    let plan = relief::plan_targets(r.brep, set, &Options::new(shape), r.settings);
    let Ok(mut plan) = plan else { return 0 };
    relieve::cap(&mut plan);
    plan.reliefs.len()
}

fn hole_rows(r: &Rating, rule: &Rule, bodies: usize, out: &mut Vec<RowWays>) {
    let numbers: Vec<usize> = rule
        .problems
        .iter()
        .flat_map(|p| p.findings.iter().copied())
        .collect();
    let offered = |o: &Offer| numbers.contains(&o.finding);
    if !r.offers.iter().any(offered) {
        return;
    }
    // A note costs nothing: the places that do come first, as in the tab Fix.
    let findings = &r.analysis.report.findings;
    let costs = |n: &&usize| {
        let found = n.checked_sub(1).and_then(|k| findings.get(k));
        found.is_some_and(|f| f.severity != Severity::Note)
    };
    let worth: Vec<usize> = numbers.iter().filter(costs).copied().collect();
    let first = if worth.is_empty() { &numbers } else { &worth };
    out.push(holes(r, rule, &rule.id, first, bodies));
    for p in &rule.problems {
        out.push(holes(r, rule, &p.id, &p.findings, bodies));
        for (place, n) in p.places.iter().zip(&p.findings) {
            out.push(holes(r, rule, &place.id, &[*n], bodies));
        }
    }
}

/// The ways to fix the first of the findings `numbers` (from 1) that a button can fix: these fixes
/// take one place for each press.
fn holes(r: &Rating, rule: &Rule, row: &str, numbers: &[usize], bodies: usize) -> RowWays {
    let mut out = RowWays {
        row: row.into(),
        why: one_body(bodies),
        ..RowWays::default()
    };
    if out.why.is_some() {
        return out;
    }
    let mut why = None;
    let mut fixable = |n: &&usize| {
        if !r.offers.iter().any(|o| o.ok && o.finding == **n) {
            return false;
        }
        let narrow = no_room(r, &rule.rule_id, **n - 1);
        let fits = narrow.is_none();
        why = why.take().or(narrow);
        fits
    };
    let Some(&n) = numbers.iter().filter(|n| **n > 0).find(&mut fixable) else {
        out.why = why.map(|w| tf("step.blocked", &[("why", &w)]));
        return out;
    };
    let of_place = |o: &&Offer| o.ok && o.finding == n;
    let ways = r.offers.iter().filter(of_place).map(|o| {
        let what = format!("{}: {}", o.title, o.text);
        let mut text = vec![tf("step.button", &[("what", &what)])];
        if numbers.len() > 1 {
            text.push(t("step.each").into());
        }
        Way {
            entry: fixmore::entry(o.action),
            row: r.ids.get(n - 1).cloned().unwrap_or_default(),
            text,
        }
    });
    out.ways = ways.collect();
    out
}

/// The row id of the way `k` (from 0) of the chosen row: a click makes **Fix chosen** take it.
pub fn row(k: usize) -> String {
    format!("w{k}")
}

/// The way that a row id names; none for a row of another kind.
pub fn picked(row: &str) -> Option<usize> {
    row.strip_prefix('w')?.parse().ok()
}

/// The way that **Fix chosen** takes in the panel `saved`.
pub fn chosen(saved: &Saved) -> Option<&Way> {
    let ways = saved.model.on.as_ref()?.ways(saved.chosen.as_deref()?);
    ways.get(saved.way).or(ways.first())
}
