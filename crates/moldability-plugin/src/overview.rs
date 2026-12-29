//! The tab All (CamCraftLabs#1415): a list with one line for each rule, the steps of the tab Fix first
//! and in their order, then the notes and the tips (the hints of the check), and at the end the score
//! and the rest of the check. A click on a line opens its findings with their faces and fixes where
//! it is; **Show all** opens every line. On top stands what each fix button does, or why it is grey
//! (CamCraftLabs#1498).
//! Provenance: our own wording and layout, after the machinability plugin's.

use crate::fix::Kind;
use crate::hints;
use crate::kept::Kept;
use crate::report::{NONE_ROW, Row};
use crate::steps::make::{Checked, PAIRS, row};
use crate::steps::{Steps, places, whys};
use crate::text::{severity, t, tf, tn};
use findings::{Finding, Severity};
use mold::check::Mark;
use plugin_panel::overview::{BIND, Line, items as line_items};
use plugin_panel::steps::waits_for;
use plugin_panel::{Cell, Item, item_rows};
use serde::{Deserialize, Serialize};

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
            // A step that waits for another offers the fix now only when it has one to make
            // (CamCraftLabs#1512): two bodies refuse an automatic plan, so its ways hold no entry.
            Some(first) => tf(
                if one_click {
                    "overview.after.fix"
                } else {
                    "overview.after"
                },
                &[("k", &(first + 1))],
            ),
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
                // The step's number, so that "After step {k}" of another line names this
                // one (CamCraftLabs#1512).
                cells: [format!("{}. {}", k + 1, step.title), place, bad.into(), fix],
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

/// Whether the button of `kind` in the tab All works, and what it does on every place, or why it is grey.
fn button(s: &Steps, kind: Kind) -> (bool, String) {
    let (label, entry, none, no_step) = match kind {
        Kind::Draft => (
            "button.fix-draft",
            "fix-draft",
            "fix.no_draft",
            "fix.no_draft_step",
        ),
        Kind::Corners => (
            "button.fix-corners",
            "fix-corners",
            "fix.no_corner",
            "fix.no_corner_step",
        ),
    };
    let mut ways = s.list.iter().flat_map(|x| &x.ways);
    let way = ways.find(|w| w.entry.as_deref() == Some(entry));
    let works = way.is_some();
    let what = match way {
        Some(way) => way.text.join(" "),
        None => {
            let of_kind = |x: &&crate::steps::Step| kind.rules().contains(&x.rule_id.as_str());
            match s.list.iter().find(of_kind) {
                Some(step) => step.blocked.clone().unwrap_or_else(|| t(no_step).into()),
                None => t(none).into(),
            }
        }
    };
    let text = tf(
        "fix.area.named",
        &[("button", &crate::text::label(label)), ("what", &what)],
    );
    (works, text)
}

/// The lines about the two fix buttons: those above the list, and those on top of it. Above it stands why
/// a button is grey, else what the first one does (CamCraftLabs#1498).
fn buttons(s: &Steps) -> (Vec<String>, Vec<String>) {
    let all = [Kind::Draft, Kind::Corners].map(|kind| button(s, kind));
    let some_grey = all.iter().any(|(works, _)| !works);
    let (mut above, mut on_top) = (Vec::new(), Vec::new());
    for (works, text) in all {
        if !works || !some_grey && above.is_empty() {
            above.push(text);
        } else {
            on_top.push(text);
        }
    }
    (above, on_top)
}

/// Whether no check filled `k`, or one of a version before the lines of this tab: it has neither the flag
/// nor any line. A panel with lines and no flag is of a version between the two (CamCraftLabs#1498).
fn is_old(k: &Kept) -> bool {
    !k.lines && k.overview.is_empty()
}

/// The lines above the list of the kept panel `k`: a panel that no check of this version filled
/// says to press Check part first; a kept check says what its buttons do or why they are grey,
/// also when the check found nothing at all (CamCraftLabs#1498).
pub fn say(k: &Kept) -> Vec<String> {
    if is_old(k) {
        return vec![t("step.press").into()];
    }
    buttons(&k.steps).0
}

/// The rows of the list of the kept panel `k`.
pub fn items(k: &Kept) -> Vec<Item> {
    let info = |text: &str| Item::new(NONE_ROW, text, 0);
    let mut out = Vec::new();
    // A panel that a version before the lines kept has none: it shows everything.
    let old = is_old(k);
    if !old {
        out.extend(buttons(&k.steps).1.iter().map(|text| info(text)));
    }
    let all = || k.findings.iter().chain(&k.hints);
    // The sentences that name no finding: that there is none.
    let named = |id: &str| old && id != NONE_ROW;
    let first = k.findings.iter();
    out.extend(
        first
            .filter(|(id, _)| id == NONE_ROW || named(id))
            .map(|(id, text)| Item::new(id, text, 0)),
    );
    for (i, e) in k.overview.iter().enumerate() {
        out.extend(line_items(&e.line));
        if k.all || k.chosen == Some(i) {
            let of_line = |id: &str| number(id).is_some_and(|n| e.numbers.contains(&n));
            let opened = all().filter(|(id, _)| of_line(id));
            out.extend(opened.map(|(id, text)| Item::new(id, text, 1)));
        }
    }
    let last = k.hints.iter();
    out.extend(
        last.filter(|(id, _)| id == NONE_ROW || named(id))
            .map(|(id, text)| Item::new(id, text, 0)),
    );
    // A score that says "ready" never stands without what was not checked.
    out.extend(k.steps.open.iter().chain(&k.details).map(|x| info(x)));
    // Each sentence has its own row id: SolidCraft marks every row of the picked one.
    for (n, i) in out.iter_mut().enumerate() {
        if i.id == NONE_ROW {
            i.id = format!("{NONE_ROW}{n}");
        }
    }
    out
}

/// The cells of the list.
pub fn cells(k: &Kept) -> Vec<(String, Cell)> {
    item_rows(BIND, &items(k))
}

/// The lines and the rows of the hints of the check `c`, for its panel `panel`.
pub fn fill(panel: &mut Kept, c: &Checked, hint_rows: &[Row]) -> Result<(), String> {
    panel.overview = entries(c, &panel.steps, hint_rows)?;
    panel.hints = hints::hint_rows(c.shown, hint_rows);
    // The panel keeps the lines of this version, even when a clean check leaves them empty
    // (CamCraftLabs#1498).
    panel.lines = true;
    Ok(())
}
