//! The list of the tab All (CamCraftLabs#1415): one line for each rule with a finding, the steps of the
//! tab Fix first and in their order, then the notes, and at the end the score and the rest of the
//! rating. A click on a line opens it where it is: what the fix buttons do there (fixarea.rs), then
//! its problems and places (list.rs). SolidCraft gives a table with another one under it only a few
//! rows, so it is one table (CamCraftLabs#1498).
//! Provenance: our own wording and layout.

use crate::clean::INFO_ROW;
use crate::fixarea;
use crate::list::{Model, Problem, Rule, Saved, View, cost_text, find, problem_text};
use crate::report::Cell;
use crate::steps::make::{PAIRS, Rating};
use crate::steps::{Steps, has_faces, places};
use crate::text::{severity, t, tf, tn};
use plugin_panel::overview::{BIND, Line, items as line_items};
use plugin_panel::steps::waits_for;
use plugin_panel::{Item, item_rows};

/// The lines of the rating `r`, whose list is `m` and whose steps are `s`.
pub fn lines(r: &Rating, m: &Model, s: &Steps) -> Vec<Line> {
    let steps: Vec<&str> = s.list.iter().map(|x| x.rule_id.as_str()).collect();
    let mut out: Vec<Line> = s
        .list
        .iter()
        .enumerate()
        .map(|(k, step)| {
            let fix = match waits_for(&steps, k, &PAIRS) {
                // "or fix it now" only when a button can (CamCraftLabs#1512).
                Some(first) => {
                    let now = !step.ways.is_empty();
                    let id = ["overview.after", "overview.after.fix"][usize::from(now)];
                    tf(id, &[("k", &(first + 1))])
                }
                None if step.ways.is_empty() => t("overview.by_hand").into(),
                None => t("overview.click").into(),
            };
            let bad = if step.to_fix {
                t("overview.must")
            } else {
                severity("costly")
            };
            Line {
                id: step.row.clone(),
                cells: [
                    // The step's number, so that "After step {k}" of another line names this
                    // one (CamCraftLabs#1512).
                    format!("{}. {}", k + 1, step.title),
                    place(&step.place, step.count),
                    bad.into(),
                    fix,
                ],
            }
        })
        .collect();
    let notes = m
        .rules
        .iter()
        .filter(|x| !steps.contains(&x.rule_id.as_str()));
    out.extend(notes.map(|rule| note(r, m, rule)));
    out
}

/// The line of a rule that has only notes.
fn note(r: &Rating, m: &Model, rule: &Rule) -> Line {
    let all = r.analysis.report.findings.iter().enumerate();
    let found: Vec<_> = all.filter(|(_, f)| f.rule_id == rule.rule_id).collect();
    let numbers: Vec<usize> = found.iter().map(|(n, _)| *n).collect();
    let ways = m.on.as_ref().map_or(&[][..], |on| on.ways(&rule.id));
    let fix = if !ways.is_empty() {
        t("overview.click")
    } else if found.iter().any(|(_, f)| !f.suggestions.is_empty()) {
        t("overview.by_hand")
    } else {
        t("overview.no_fix")
    };
    let at = places::place(r.brep, r.analysis, &numbers, has_faces(&rule.id));
    Line {
        id: rule.id.clone(),
        cells: [
            rule.title.clone(),
            place(&at, rule.count),
            severity("note").into(),
            fix.into(),
        ],
    }
}

/// `place`, or the number of places when it only says to look elsewhere.
fn place(place: &str, count: usize) -> String {
    if names_a_place(place) {
        place.to_string()
    } else {
        tn(("row.places.one", "row.places.other"), count, &[])
    }
}

/// Whether the place of a step says more than to look at the part or at the tab All.
pub fn names_a_place(place: &str) -> bool {
    place != t("step.place.blue") && place != t("step.place.all")
}

/// The lines of a panel that a version before the overview kept: what its list knows.
fn from_list(m: &Model) -> Vec<Line> {
    let line = |r: &Rule| Line {
        id: r.id.clone(),
        cells: [
            r.title.clone(),
            place(t("step.place.all"), r.count),
            r.problems
                .first()
                .map(|p| p.severity.clone())
                .unwrap_or_default(),
            String::new(),
        ],
    };
    m.rules.iter().map(line).collect()
}

/// The rows that the rule `rule`, with its problems `stays`, has under its line when it is open, with what the buttons do under
/// the chosen row.
fn opened(rule: &Rule, stays: &[&Problem], view: &View, fix: (&str, &[Item])) -> Vec<Item> {
    let mut out = Vec::new();
    let mut row = |id: &str, text: &str, indent: i64| {
        out.push(Item::new(id, text, indent));
        if id == fix.0 {
            out.extend_from_slice(fix.1);
        }
    };
    if let Some(cost) = cost_text(rule) {
        row("", &cost, 1);
    }
    let whole = view.only.as_ref() == Some(&rule.rule_id);
    for p in stays {
        row(&p.id, &problem_text(p), 1);
        if whole || view.open.as_deref() == Some(p.id.as_str()) || p.count == 1 {
            for place in &p.places {
                row(&place.id, &place.text, 2);
            }
        }
    }
    out
}

/// The rows of the list of the panel `saved`.
pub fn items(saved: &Saved) -> Vec<Item> {
    let (m, view) = (&saved.model, &saved.view);
    let mut out = crate::other_sides::items(&m.sides.lines);
    let open = m.steps.iter().flat_map(|s| s.open.iter());
    let mut open: Vec<Item> = open.map(|text| fixarea::info(text, 0)).collect();
    if m.rules.is_empty() {
        out.extend(crate::clean::items(&m.checks, &open, view));
        open.clear();
    }
    let fix = fixarea::items(saved);
    let chosen = saved.chosen.as_deref();
    let chosen = chosen.and_then(|row| find(m, row).map(|(rule, _)| (rule, row)));
    let old = from_list(m);
    let lines = if m.overview.is_empty() {
        &old
    } else {
        &m.overview
    };
    // With a chosen row the lines of the grey button stand under it (CamCraftLabs#1498).
    for line in lines {
        let rule = m.rules.iter().find(|r| r.id == line.id);
        // What goes away when the part is rotated is one line at the top (CamCraftLabs#1642).
        if rule.is_some_and(|r| r.problems.iter().all(|p| m.sides.is_gone(p))) {
            continue;
        }
        out.extend(line_items(line));
        let Some(rule) = rule else {
            continue;
        };
        let here = chosen.filter(|(r, _)| r.id == rule.id).map(|(_, row)| row);
        if here == Some(rule.id.as_str()) {
            out.extend(fix.iter().cloned());
        }
        if here.is_some() || view.all || view.only.as_ref() == Some(&rule.rule_id) {
            let stays = rule.problems.iter().filter(|p| !m.sides.is_gone(p));
            let stays: Vec<&Problem> = stays.collect();
            let fix = (here.unwrap_or_default(), &fix[..]);
            out.extend(opened(rule, &stays, view, fix));
        }
    }
    // With no chosen row, the reason of a grey button stands in the list too, in whole — but after
    // the findings, not before them: the list starts with what the check found, and the short
    // reason above is not repeated at its head (CamCraftLabs#1546, the fourth window test).
    if chosen.is_none() {
        out.extend(fix.clone());
    }
    out.append(&mut open);
    let score = crate::panel::score_lines(&m.rating).into_iter();
    out.extend(score.map(|text| fixarea::info(text, 0)));
    // Each sentence has its own row id: SolidCraft marks every row of the picked one.
    let sentence = fixarea::info("", 0).id;
    for (k, i) in out.iter_mut().enumerate() {
        if i.id == sentence || i.id.is_empty() {
            i.id = format!("{INFO_ROW}{}", fixarea::FIRST_INFO + k);
        }
    }
    out
}

/// The cells of the list.
pub fn rows(saved: &Saved) -> Vec<(String, Cell)> {
    item_rows(BIND, &items(saved))
}
