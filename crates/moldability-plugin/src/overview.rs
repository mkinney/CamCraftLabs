//! The tab All (CamCraftLabs#1415): a table of four columns with one line for each rule, the steps
//! of the tab Fix first and in their order, then the notes and the tips (the hints of the check),
//! and under it the details of the chosen line: its findings with their faces and fixes, then the
//! score and the rest of the check. **Show all** lists the findings of every line.
//! Provenance: our own wording and layout, after the machinability plugin's.

use crate::hints;
use crate::kept::Kept;
use crate::report::{NONE_ROW, Row};
use crate::steps::make::{Checked, PAIRS, row};
use crate::steps::{Steps, places, whys};
use crate::text::{severity, t, tf, tn};
use findings::{Finding, Severity};
use mold::check::Mark;
use plugin_panel::overview::{Line, rows as line_rows};
use plugin_panel::steps::waits_for;
use plugin_panel::{Cell, WIDTH, list_rows, wrap};
use serde::{Deserialize, Serialize};

/// The table of the details.
pub const DETAILS: &str = "findings";

/// One line of the table and the numbers (from 1) of its findings, or of its hints, which are
/// numbered on from the findings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub line: Line,
    pub numbers: Vec<usize>,
}

/// A plain name of `rule` for someone who is new, else its title.
pub fn title(names: &mold::rules::Rules, rule: &str) -> String {
    whys::title(rule)
        .map(String::from)
        .or_else(|| Some(names.rules.get(rule)?.title.clone()))
        .unwrap_or_else(|| rule.to_string())
}

/// The findings (or hints) of one rule: their numbers from 0, and each face that they mark, once.
struct Group<'a> {
    rule: &'a str,
    found: Vec<(usize, &'a Finding)>,
    faces: Vec<usize>,
}

fn groups<'a>(list: &'a [Finding], marks: &[Mark]) -> Vec<Group<'a>> {
    let mut out: Vec<Group> = Vec::new();
    for (n, f) in list.iter().enumerate() {
        let rule = f.rule_id.as_str();
        let at = out.iter().position(|g| g.rule == rule).unwrap_or_else(|| {
            out.push(Group {
                rule,
                found: Vec::new(),
                faces: Vec::new(),
            });
            out.len() - 1
        });
        let g = &mut out[at];
        g.found.push((n, f));
        let marked = marks.get(n).filter(|m| m.rule_id == rule);
        for face in marked.into_iter().flat_map(|m| &m.faces) {
            if !g.faces.contains(face) {
                g.faces.push(*face);
            }
        }
    }
    out
}

/// The lines of the check `c`, whose steps are `s`; `hint_rows` are the rows of its hints.
pub fn entries(c: &Checked, s: &Steps, hint_rows: &[Row]) -> Result<Vec<Entry>, String> {
    let names = mold::rules::rules()?;
    let part = places::Part::new(c.brep, c.shown.pull);
    let found = groups(&c.shown.report.findings, &c.shown.marks);
    let steps: Vec<&str> = s.list.iter().map(|x| x.rule_id.as_str()).collect();
    let mut out = Vec::new();
    for (k, step) in s.list.iter().enumerate() {
        let one_click = step.ways.first().is_some_and(|w| w.entry.is_some());
        let fix = match waits_for(&steps, k, &PAIRS) {
            Some(first) => tf("overview.after", &[("k", &(first + 1))]),
            None if one_click => t("overview.click").into(),
            None => t("overview.by_hand").into(),
        };
        let bad = if step.to_fix {
            t("overview.must")
        } else {
            severity("costly")
        };
        let of_step = found.iter().filter(|g| g.rule == step.rule_id);
        let numbers: Vec<usize> = of_step
            .flat_map(|g| g.found.iter().map(|(n, _)| *n))
            .collect();
        let place = plain(&step.place, step.count);
        out.push(Entry {
            line: Line {
                id: row(c.rows, &numbers),
                cells: [step.title.clone(), place, bad.into(), fix],
            },
            numbers: numbers.iter().map(|n| n + 1).collect(),
        });
    }
    let line = |g: &Group, rows: &[Row], first: usize, bad: &str| {
        let numbers: Vec<usize> = g.found.iter().map(|(n, _)| *n).collect();
        // A tip never has to be done; one on a load face, say, is more than a note.
        let to_do =
            |f: &Finding| !f.suggestions.is_empty() && (first == 0 || f.severity != Severity::Note);
        let fix = if g.found.iter().any(|(_, f)| to_do(f)) {
            t("overview.by_hand")
        } else {
            t("overview.no_fix")
        };
        let place = plain(&part.place(g.rule, &g.faces), g.found.len());
        Entry {
            line: Line {
                id: row(rows, &numbers),
                cells: [title(&names, g.rule), place, bad.into(), fix.into()],
            },
            numbers: numbers.iter().map(|n| first + n + 1).collect(),
        }
    };
    let notes = found.iter().filter(|g| !steps.contains(&g.rule));
    out.extend(notes.map(|g| line(g, c.rows, 0, severity("note"))));
    let first = c.shown.report.findings.len();
    let tips = groups(&c.shown.hints, &c.shown.hint_marks);
    let tip = |g| line(g, hint_rows, first, t("overview.tip"));
    out.extend(tips.iter().map(tip));
    Ok(out)
}

/// `place`, or the number of places when it only says to look at the tab All.
fn plain(place: &str, count: usize) -> String {
    if place == t("step.place.all") {
        tn(("step.places.one", "step.places.other"), count, &[])
    } else {
        place.to_string()
    }
}

/// The number of the finding or hint that a row id names.
fn number(row: &str) -> Option<usize> {
    row.split('|').next()?.parse().ok()
}

/// The line, as an index, that the row `row` of either table belongs to.
pub fn chosen(entries: &[Entry], row: &str) -> Option<usize> {
    let n = number(row)?;
    entries.iter().position(|e| e.numbers.contains(&n))
}

/// The cells of the table and of the details of the kept panel `k`.
pub fn cells(k: &Kept) -> Vec<(String, Cell)> {
    let mut lines: Vec<Line> = k.overview.iter().map(|e| e.line.clone()).collect();
    if lines.is_empty() && k.findings.iter().all(|(id, _)| id == NONE_ROW) {
        let nothing = [
            t("step.count.none").into(),
            String::new(),
            String::new(),
            String::new(),
        ];
        lines.push(Line {
            id: NONE_ROW.into(),
            cells: nothing,
        });
    }
    let mut out = line_rows(&lines);
    let numbers = k.chosen.and_then(|i| k.overview.get(i)).map(|e| &e.numbers);
    // A panel that a version before the table kept has no lines: it shows everything.
    let every = k.all || k.overview.is_empty();
    let shown = |id: &str| match (every, numbers) {
        (true, _) => true,
        (_, Some(all)) => number(id).is_some_and(|n| all.contains(&n)),
        // Nothing is chosen: only the sentences that name no finding.
        _ => id == NONE_ROW,
    };
    let info = |text: &str| -> Vec<(String, String)> {
        let rows = wrap(text, WIDTH).into_iter();
        rows.map(|row| (NONE_ROW.to_string(), row)).collect()
    };
    let of = |list: &[(String, String)]| -> Vec<(String, String)> {
        list.iter().filter(|(id, _)| shown(id)).cloned().collect()
    };
    let mut rows = of(&k.findings);
    if !every && numbers.is_none() {
        rows.extend(info(t("overview.pick")));
    }
    rows.extend(of(&k.hints));
    // A score that says "ready" never stands without what was not checked.
    let details = k.steps.open.iter().chain(&k.details);
    rows.extend(details.flat_map(|text| info(text)));
    out.extend(list_rows(DETAILS, &rows));
    out
}

/// The lines and the rows of the hints of the check `c`, for its panel `panel`.
pub fn fill(panel: &mut Kept, c: &Checked, hint_rows: &[Row]) -> Result<(), String> {
    panel.overview = entries(c, &panel.steps, hint_rows)?;
    panel.hints = hints::hint_rows(c.shown, hint_rows);
    Ok(())
}
