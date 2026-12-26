//! The table of four columns in the tab All (CamCraftLabs#1415): one line for each rule with a
//! finding, the steps of the tab Fix first and in their order, then the notes. A click on a line
//! is a click on the rule's row of the findings list.
//! Provenance: our own wording and layout.

use crate::list::{Model, Rule};
use crate::report::Cell;
use crate::steps::make::{PAIRS, Rating};
use crate::steps::{Steps, has_faces, places};
use crate::text::{severity, t, tf, tn};
use plugin_panel::overview::{Line, rows as line_rows};
use plugin_panel::steps::waits_for;

/// The row id of the line of a part without findings: a sentence, which selects nothing.
const NOTHING: &str = "none999";

/// The lines of the rating `r`, whose list is `m` and whose steps are `s`.
pub fn lines(r: &Rating, m: &Model, s: &Steps) -> Vec<Line> {
    let steps: Vec<&str> = s.list.iter().map(|x| x.rule_id.as_str()).collect();
    let mut out: Vec<Line> = s
        .list
        .iter()
        .enumerate()
        .map(|(k, step)| {
            let fix = match waits_for(&steps, k, &PAIRS) {
                Some(first) => tf("overview.after", &[("k", &(first + 1))]),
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
                    step.title.clone(),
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
    out.extend(notes.map(|rule| note(r, rule)));
    out
}

/// The line of a rule that has only notes.
fn note(r: &Rating, rule: &Rule) -> Line {
    let all = r.analysis.report.findings.iter().enumerate();
    let found: Vec<_> = all.filter(|(_, f)| f.rule_id == rule.rule_id).collect();
    let numbers: Vec<usize> = found.iter().map(|(n, _)| *n).collect();
    let offered = |o: &&machinability::holefix::Offer| {
        o.ok && o.finding > 0 && numbers.contains(&(o.finding - 1))
    };
    let fix = if r.one_body && r.offers.iter().any(|o| offered(&o)) {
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

/// The cells of the table.
pub fn rows(m: &Model) -> Vec<(String, Cell)> {
    if m.rules.is_empty() {
        let mut nothing = Line {
            id: NOTHING.into(),
            ..Line::default()
        };
        nothing.cells[0] = t("step.count.none").into();
        return line_rows(&[nothing]);
    }
    if m.overview.is_empty() {
        return line_rows(&from_list(m));
    }
    line_rows(&m.overview)
}
