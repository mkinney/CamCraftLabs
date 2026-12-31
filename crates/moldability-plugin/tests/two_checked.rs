//! Two designs that were both checked, one after the other, with different findings (CamCraftLabs#1597).
//! SolidCraft keeps a panel for each open design, and the plugin one check, the last: the panel of the other
//! design shows what a design shows that was never checked, and nothing of its own earlier check.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::rated::fingerprint;
use moldability_plugin::kept::{Failed, Kept, first_cells, unchecked_cells};
use moldability_plugin::layout::LAYOUT;
use moldability_plugin::lists::{self, Keep, LISTENER_CELLS};
use moldability_plugin::stale::{Page, heard, needs_check, refused};
use moldability_plugin::text::{LANGUAGES, t};
use moldability_plugin::{mold_rows, mold_tab, options, report};
use plugin_panel::{Cell, kept_rows, switch, unchecked};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;

type Seen = BTreeMap<String, Cell>;

fn checked(part: &str, values: &Value) -> Kept {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../data/mold/solidcraft/{part}.step");
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(values).expect("settings");
    let c = moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]);
    let mut p = c.expect("check").panel;
    p.complete(values.clone(), &s, 1, None);
    p
}

fn token(id: &str) -> Value {
    json!({"document_id": id, "revision": "r1"})
}

/// The shape of the design `id`.
fn shape(id: &str) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": id, "volume_mm3": 100.0}]}).to_string())
}

/// Every cell that the user can see or press.
fn seen(cells: &Seen) -> Seen {
    let row = |p: &str| p.rsplit_once('/').map_or(String::new(), |(r, _)| r.into());
    let empty: BTreeSet<String> = cells
        .iter()
        .filter(|(p, c)| !p.ends_with("/id") && **c == Cell::Text(String::new()))
        .map(|(p, _)| row(p))
        .collect();
    let shows = |(p, c): &(&String, &Cell)| {
        !empty.contains(&row(p)) && !matches!(c, Cell::Integer(0) | Cell::Flag(false))
    };
    let own = cells.iter().filter(shows);
    own.map(|(p, c)| (p.clone(), c.clone())).collect()
}

/// SolidCraft with its open designs, and the plugin's user storage.
#[derive(Default)]
struct App {
    panels: BTreeMap<String, Seen>,
    drawn: Option<String>,
    kept: Option<Keep>,
    failed: Option<Failed>,
    noted: String,
    values: Value,
    /// How many cells the second listener wrote last.
    second: usize,
}

impl App {
    /// component/drawn.rs `draw`.
    fn draw(&mut self, id: &str, cells: Vec<(String, Cell)>, status: &str) {
        let note = unchecked::note(self.drawn.as_deref(), id, &LAYOUT, &cells, false);
        self.drawn = Some(note);
        self.noted = status.into();
        self.panels.insert(id.into(), cells.into_iter().collect());
    }

    /// **Check part** on the design `id`.
    fn check(&mut self, id: &str, p: &Kept) {
        let cells = p.cells();
        self.draw(id, cells.clone(), &p.status);
        let last = p.record(&token(id), shape(id));
        let tab = mold_tab::first();
        self.kept = Some(lists::keep(&cells, last, &tab, self.failed.as_ref()));
    }

    /// A check of the design `id` that fails: component.rs `tell_panel`.
    fn fail(&mut self, id: &str) {
        let why = "There is no part in this design. ".repeat(6);
        let page = first_cells(&mold_tab::first(), None);
        let failed = Failed::new(&token(id), (&why, &why), None, &page);
        self.draw(id, failed.cells(), t("status.not_checked"));
        (self.kept, self.failed) = (None, Some(failed));
    }

    /// The user enters the workspace on the design `id` without a check of its own: its panel is cleared.
    fn enter(&mut self, id: &str) -> Seen {
        let (now, tab) = (token(id), mold_tab::first());
        let last = self.kept.as_ref().and_then(|k| k.last.as_ref());
        let values = || Ok::<_, Infallible>(None);
        let page = heard(last, &now, true, values, || shape(id)).expect("no error");
        assert_eq!(page.1, Page::First);
        let cells = unchecked_cells(self.failed.as_ref(), &now, &tab, None, Some(&self.values));
        self.panels.insert(id.into(), cells.into_iter().collect());
        seen(&self.panels[id])
    }

    /// The user opens the design `id`: both listeners, as component/changed.rs and component/lists.rs.
    fn open(&mut self, id: &str) -> Seen {
        let now = token(id);
        let last = self.kept.as_ref().and_then(|k| k.last.as_ref());
        let rows = unchecked::rows(self.drawn.as_deref(), id, &LAYOUT);
        let values = || Ok::<_, Infallible>(Some(self.values.clone()));
        let page = heard(last, &now, false, values, || shape(id));
        let mut cells;
        match page.expect("no error").1 {
            Page::First => {
                let (tab, failed) = (mold_tab::top(), self.failed.as_ref());
                let noted = Some(self.noted.as_str());
                cells = unchecked_cells(failed, &now, &tab, noted, Some(&self.values));
                let mut own = rows.clone();
                own.retain(|(bind, ..)| !lists::LISTS.contains(bind));
                unchecked::under(&mut cells, own);
                if rows.iter().any(|(.., n)| *n > 0) {
                    let page = lists::left(failed, &now, &rows);
                    self.second = page.len();
                    cells.extend(page);
                }
            }
            Page::Over(shown) => {
                let shown = shown.expect("a page");
                let kept = self.kept.as_ref().expect("a check");
                let status = last.map(|l| l.status.as_str());
                let texts = report::shown_over(Some(&self.noted), status);
                cells = report::later_status_over(&shown.status, &texts);
                cells.extend(shown.cells);
                if moldability_plugin::stale::unchecked(last, &now) {
                    cells.retain(|(p, _)| !p.starts_with("/on/"));
                    unchecked::under(&mut cells, rows.clone());
                } else {
                    cells.extend(mold_rows::over(Some(&kept.mold), shown.mold));
                }
                let [list, counts] = kept
                    .lists
                    .as_ref()
                    .map_or([None, None], |l| l.each_ref().map(|x| Some(x.as_str())));
                if last.is_some_and(|l| l.is_of_design(&now)) {
                    cells.extend(lists::back(list));
                } else {
                    let mut page = lists::page(None);
                    let rows = kept_rows::at_least(rows, counts, &lists::LISTS);
                    let says = Some(t("status.other_design"));
                    page.extend(mold_rows::over(Some(&kept.mold), says));
                    unchecked::only_within(&mut page, &LAYOUT, rows, LISTENER_CELLS);
                    self.second = page.len();
                    cells.extend(page);
                }
            }
        }
        let panel = self.panels.entry(id.into()).or_default();
        panel.extend(cells);
        seen(panel)
    }
}

#[track_caller]
fn same(now: &Seen, want: &Seen, what: &str) {
    let paths: BTreeSet<&String> = now.keys().chain(want.keys()).collect();
    let other = paths.into_iter().filter(|p| now.get(*p) != want.get(*p));
    let other: Vec<_> = other.map(|p| (p, now.get(p), want.get(p))).collect();
    assert!(other.is_empty(), "{what}: (cell, now, wanted) {other:#?}");
}

/// `now` without the end of the list in the tab All, and its rows: they stay when the second listener has no cells
/// left (CamCraftLabs#1600), below more empty rows than a screen shows.
fn without_end(mut now: Seen) -> (Seen, std::ops::Range<usize>) {
    let row = |p: &str| {
        let (k, _) = p.strip_prefix("/findings/")?.split_once('/')?;
        k.parse::<usize>().ok().filter(|k| *k >= 100)
    };
    let rows: BTreeSet<usize> = now.keys().filter_map(|p| row(p)).collect();
    let first = *rows.first().expect("the end of the list");
    let stays = first..first + rows.len();
    assert!(rows.into_iter().eq(stays.clone()), "one piece, at the end");
    now.retain(|p, _| row(p).is_none());
    (now, stays)
}

fn casting() -> Value {
    json!({"material": "aluminium-a356", "process": "gravity-permanent", "pull": "-z"})
}

/// Checks A, then B, and goes from one to the other twice; then the same with the check of A last.
fn switched_twice(a: &Kept, b: &Kept, values: &Value, what: &str) {
    let mut app = App {
        values: values.clone(),
        ..App::default()
    };
    app.check("a", a);
    app.check("b", b);
    for (other, own) in [("a", "b"), ("b", "a")] {
        let checked = seen(&app.panels[own]);
        // A design that was never drawn: what every tab says without a check.
        let never = app.open("never");
        assert!(!never.values().any(|c| *c == Cell::Flag(true)), "{what}");
        for k in 0..2 {
            let what = format!("{what}, {other} beside the checked {own}, time {k}");
            same(&app.open(other), &never, &what);
            same(&app.open(own), &checked, &format!("{what}, and back"));
        }
        // The step into the workspace there, a change of that design after it, and the way back.
        let entered = app.enter(other);
        assert!(!entered.values().any(|c| *c == Cell::Flag(true)), "{what}");
        same(
            &app.open(other),
            &never,
            &format!("{what}, {other} entered, then changed"),
        );
        same(
            &app.open(own),
            &checked,
            &format!("{what}, back from {other} entered"),
        );
        app.check("a", a);
    }
}

#[test]
fn the_earlier_check_leaves_nothing_in_its_panel() {
    for (setting, values) in [("injection", json!({})), ("casting", casting())] {
        for (a, b) in [("draft", "clean"), ("draft", "undercut"), ("boss", "clean")] {
            let what = format!("{a}, {b}, {setting}");
            let (mut a, b) = (checked(a, &values), checked(b, &values));
            switched_twice(&a, &b, &values, &what);
            // Every line open: more rows than the listeners keep for the way back can stand in the panel.
            (a.all, a.steps.why) = (true, true);
            a.pour.press(0);
            a.status = "A long line of the last action on this design. ".repeat(6);
            let mut app = App {
                values: values.clone(),
                ..App::default()
            };
            app.check("a", &a);
            app.check("b", &b);
            let never = app.open("never");
            let mut now = app.open("a");
            assert!(app.second <= LISTENER_CELLS, "{what}: {}", app.second);
            if app.second == LISTENER_CELLS {
                assert_eq!(setting, "casting", "{what}");
                now = without_end(now).0;
            }
            same(&now, &never, &format!("{what}, opened"));
        }
    }
}

#[test]
fn in_every_language() {
    let tags = LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"]);
    std::thread::scope(|s| {
        for tag in tags {
            s.spawn(move || {
                with_language(tag, || {
                    let none = json!({});
                    let (a, b) = (checked("draft", &none), checked("clean", &none));
                    switched_twice(&a, &b, &none, tag);
                });
            });
        }
    });
}

/// A list of any length keeps the second listener within its cells (CamCraftLabs#1600): the buttons go off all
/// the same, the short tables are empty, and what stays is the end of the longest one.
#[test]
fn a_very_long_list_leaves_its_end_alone() {
    let values = casting();
    let mut a = checked("draft", &values);
    a.all = true;
    for failed in [false, true] {
        let mut app = App {
            values: values.clone(),
            ..App::default()
        };
        app.check("a", &a);
        let long = |k| (format!("/findings/{k}/text"), Cell::Text("a row".into()));
        let mut cells = a.cells();
        let first = plugin_panel::rows_of(&cells, "findings", "text");
        cells.extend((first..1500).map(long));
        app.draw("a", cells, &a.status);
        if failed {
            app.fail("b");
        } else {
            app.check("b", &checked("boss", &values));
        }
        let never = app.open("never");
        let (now, stays) = without_end(app.open("a"));
        assert_eq!((app.second, stays.end), (LISTENER_CELLS, 1500));
        same(&now, &never, "the rest");
    }
}

/// A check of B that fails keeps no check at all: the page before a first check stands on A then.
#[test]
fn nothing_is_left_after_a_failed_check_of_the_other_design() {
    let none = json!({});
    let mut app = App::default();
    app.check("a", &checked("draft", &none));
    app.fail("b");
    let failed = seen(&app.panels["b"]);
    let never = app.open("never");
    for _ in 0..2 {
        same(&app.open("a"), &never, "a after a failed check of b");
        same(&app.open("b"), &failed, "the reason stands on b");
    }
}

/// A press that arrives all the same: only the check of just this design lets it work.
#[test]
fn a_press_without_a_current_check_is_refused() {
    let p = checked("clean", &json!({}));
    let last = p.record(&token("b"), shape("b")).expect("a record");
    let line = |id: &str, is: &str| refused(Some(&last), &token(id), shape(is).as_deref());
    assert_eq!(line("b", "b"), None);
    assert_eq!(line("a", "a").as_deref(), Some("Press Check part first"));
    // The same shape in another design, such as a copy of the file: its panel says "not checked" too.
    assert_eq!(line("a", "b").as_deref(), Some("Press Check part first"));
    assert_eq!(line("b", "edited").as_deref(), Some(t("status.stale")));
    let never = refused(None, &token("a"), shape("a").as_deref());
    assert_eq!(never.as_deref(), Some(t("status.not_checked_yet")));
    // Every button that can be grey asks, and none of the others.
    for entry in switch::switched(&LAYOUT) {
        assert!(needs_check(entry), "{entry}");
    }
    for entry in ["check", "settings", "export-report", "show", "changed"] {
        assert!(!needs_check(entry), "{entry}");
    }
}

/// The glue is only in the WebAssembly build, so its source is held here: the presses ask before they run, and
/// every page of a design without a check goes through the one rule.
#[test]
fn the_glue_asks_and_draws_by_the_rule() {
    let component = include_str!("../src/component.rs");
    let asks = component.find("_ if step::no_check(&entry, &p)? => step::not_checked(),");
    let fixes = component
        .find("\"fix-draft\" => apply::fix(")
        .expect("the fix");
    assert!(asks.expect("the gate") < fixes);
    let drawn = include_str!("../src/component/drawn.rs");
    assert!(drawn.contains("unchecked::only(&mut cells, &LAYOUT, own_rows(now)?);"));
    assert_eq!(drawn.matches("unchecked::under(&mut cells").count(), 2);
    assert!(drawn.contains("note_rows(&cells, false)?;"));
    let changed = include_str!("../src/component/changed.rs");
    assert!(changed.contains("unchecked::under(&mut cells, own_rows(&now)?)"));
    let lists = include_str!("../src/component/lists.rs");
    let within = "unchecked::only_within(&mut page, &LAYOUT, rows, LISTENER_CELLS)";
    assert!(lists.contains(within) && lists.contains("at_least(own_rows(now)?, "));
    assert!(lists.contains("lists::left(failed.as_ref(), now, &rows)"));
}
