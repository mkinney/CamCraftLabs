//! The whole panel, over both `design.changed` listeners, when another design than the checked one is opened
//! or its workspace entered, and back (CamCraftLabs#1515): no row of the check in the tabs All and Pour of
//! the other design, and exactly the drawn panel again on the checked one. SolidCraft lets the listeners
//! only write over cells. What `changed` alone draws is in other_design.rs.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::rated::fingerprint;
use moldability_plugin::kept::{Failed, Kept, first_cells, first_lists, unchecked_cells};
use moldability_plugin::lists::{self, Keep};
use moldability_plugin::stale::{Last, Page, heard};
use moldability_plugin::text::LANGUAGES;
use moldability_plugin::{mold_rows, mold_tab, options, report};
use plugin_panel::{Cell, kept_rows};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;

type Seen = BTreeMap<String, Cell>;

fn casting() -> Value {
    json!({"material": "aluminium-a356", "process": "gravity-permanent", "pull": "-z"})
}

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

fn token(id: &str, revision: u32) -> Value {
    json!({"document_id": id, "revision": format!("r{revision}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

/// Every cell that the user can see or press: an empty row has none, the first level is no indent, and a
/// button without a flag is off.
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

fn page_of(cells: Vec<(String, Cell)>) -> Seen {
    seen(&cells.into_iter().collect())
}

fn table(cells: &Seen, bind: &str) -> Seen {
    let own = cells.iter().filter(|(p, _)| kept_rows::is_of(p, bind));
    own.map(|(p, c)| (p.clone(), c.clone())).collect()
}

/// The panel and the user storage, as the component uses them (component/changed.rs, component/lists.rs).
struct Panel {
    cells: Seen,
    values: Value,
    failed: Option<Failed>,
    noted: String,
    kept: Keep,
}

impl Panel {
    /// The check `p` of the design `a`, whose volume is 100.
    fn drawn(p: &Kept, values: &Value, failed: Option<Failed>) -> Panel {
        let cells = p.cells();
        let last = p.record(&token("a", 1), shape(100.0));
        Panel {
            kept: lists::keep(&cells, last, &mold_tab::first(), failed.as_ref()),
            cells: cells.into_iter().collect(),
            values: values.clone(),
            failed,
            noted: p.status.clone(),
        }
    }

    fn last(&self) -> &Last {
        self.kept.last.as_ref().expect("a record")
    }

    fn rows(&self) -> &[String; 2] {
        self.kept.lists.as_ref().expect("kept")
    }

    /// The rows of the status that can show now (component/drawn.rs `status_over`).
    fn status(&self, text: &str) -> Vec<(String, Cell)> {
        let last = self.last();
        let mut shown = report::shown_over(Some(&self.noted), Some(&last.status));
        shown.extend(last.made.as_ref().map(|m| m.status.as_str()));
        report::later_status_over(text, &shown)
    }

    /// The step into the workspace on the design `now`, or the two listeners.
    fn open(&mut self, now: &Value, volume: f64, entered: bool) {
        let values = || Ok::<_, Infallible>(Some(self.values.clone()));
        let heard = heard(Some(self.last()), now, entered, values, || shape(volume));
        let mut cells = Vec::new();
        match heard.expect("no error").1 {
            Page::First => {
                let page = (self.failed.as_ref(), &mold_tab::first(), Some(&self.values));
                let noted = (self.noted.as_str(), self.status("").len());
                let counts = Some(self.rows()[1].as_str());
                cells.extend(lists::entered(self.last(), page, now, noted, counts));
            }
            Page::Over(shown) => {
                let shown = shown.expect("written");
                cells.extend(self.status(&shown.status));
                cells.extend(shown.cells);
                cells.extend(mold_rows::over(Some(&self.kept.mold), shown.mold));
                cells.extend(if self.last().is_of_design(now) {
                    lists::back(Some(&self.rows()[0]))
                } else {
                    lists::page(Some(&self.rows()[1]))
                });
            }
        }
        self.cells.extend(cells);
    }
}

/// Fails with the cells that differ.
#[track_caller]
fn same(now: &Seen, want: &Seen, what: &str) {
    let paths: BTreeSet<&String> = now.keys().chain(want.keys()).collect();
    let other = paths.into_iter().filter(|p| now.get(*p) != want.get(*p));
    let other: Vec<_> = other.map(|p| (p, now.get(p), want.get(p))).collect();
    assert!(other.is_empty(), "{what}: (cell, now, wanted) {other:#?}");
}

/// A to B and back, heard and entered, from each state of A: as it was checked, edited, and the mold made
/// of it.
fn there_and_back(p: &Kept, values: &Value, failed: Option<Failed>, what: &str) {
    let b = token("b", 7);
    let mut panel = Panel::drawn(p, values, failed);
    let before = seen(&panel.cells);
    for bind in ["findings", "pour"] {
        assert!(!table(&before, bind).is_empty(), "{what}: {bind}");
    }
    let first = page_of(first_lists());
    let tab = mold_tab::first();
    let page = unchecked_cells(panel.failed.as_ref(), &b, &tab, None, Some(values));
    let page = page_of(page);
    assert!(!page.values().any(|c| matches!(c, Cell::Flag(_))));
    for (revision, volume, made) in [(1, 100.0, false), (2, 90.0, false), (3, 500.0, true)] {
        let what = format!("{what}, r{revision}");
        if made {
            let last = panel.kept.last.take().expect("a record");
            panel.kept.last = Some(last.with_made(shape(500.0), "The mold is made."));
        }
        let a = token("a", revision);
        panel.open(&a, volume, false);
        let old = seen(&panel.cells);
        assert_eq!(old == before, revision == 1, "{what}");
        for bind in ["findings", "pour"] {
            assert_eq!(table(&old, bind), table(&before, bind), "{what}: {bind}");
        }
        let heard = |panel: &Panel| {
            let now = seen(&panel.cells);
            for bind in ["findings", "pour"] {
                assert_eq!(table(&now, bind), table(&first, bind), "{what}: {bind}");
            }
            assert!(!now.values().any(|c| matches!(c, Cell::Flag(_))), "{what}");
            now
        };
        panel.open(&b, 1.0, false);
        let other = heard(&panel);
        panel.open(&a, volume, false);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: heard, and back"),
        );
        panel.open(&b, 1.0, true);
        same(&seen(&panel.cells), &page, &format!("{what}: entered"));
        panel.open(&a, volume, false);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: entered, and back"),
        );
        // An edit of the other design after the step into the workspace there.
        panel.open(&b, 1.0, true);
        panel.open(&b, 2.0, false);
        assert_eq!(heard(&panel), other, "{what}: entered and edited");
        panel.open(&a, volume, true);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: back by a step in"),
        );
    }
}

#[test]
fn no_row_of_the_check_on_another_design_and_the_way_back_is_whole() {
    let mut opened = 0;
    for (setting, values) in [("injection", json!({})), ("casting", casting())] {
        for part in ["boss", "undercut", "clean"] {
            let mut p = checked(part, &values);
            there_and_back(&p, &values, None, &format!("{part}, {setting}"));
            p.all = true;
            p.pour.press(0);
            p.mold.open = p.mold.lines.iter().rposition(|l| l.why.is_some());
            // One of them can be longer than what is kept (`a_very_long_list_is_not_kept`).
            if Panel::drawn(&p, &values, None).kept.lists.is_some() {
                there_and_back(&p, &values, None, &format!("{part}, {setting}, opened"));
                opened += 1;
            }
        }
    }
    assert!(opened > 1, "{opened}");
}

/// The reason of a failed check of B has more rows than the first page. It stands on B alone.
#[test]
fn the_reason_of_a_failed_check_leaves_no_row() {
    let long = "There is no part in this design, and this reason is long. ".repeat(12);
    let first = first_cells(&mold_tab::first(), None);
    for of in ["b", "c"] {
        for values in [json!({}), casting()] {
            let failed = Failed::new(&token(of, 1), (&long, &long), None, &first);
            there_and_back(&checked("clean", &values), &values, Some(failed), of);
        }
    }
}

#[test]
fn in_every_language() {
    std::thread::scope(|s| {
        for (tag, _) in LANGUAGES {
            s.spawn(move || {
                with_language(tag, || {
                    for values in [json!({}), casting()] {
                        there_and_back(&checked("boss", &values), &values, None, tag);
                    }
                });
            });
        }
    });
}

/// The listener has fuel for so many rows (kept_rows.rs `MOST`): a longer list is not kept, so neither listener
/// writes over it, and the step into the workspace clears the panel as before (component/lists.rs).
#[test]
fn a_very_long_list_is_not_kept() {
    let keep = |lines: usize| {
        let mut p = checked("boss", &json!({}));
        p.details = (0..lines).map(|n| format!("Line {n}.")).collect();
        Panel::drawn(&p, &json!({}), None).kept.lists
    };
    assert!(keep(0).is_some());
    assert_eq!(keep(kept_rows::MOST + 1), None);
}

/// A panel of a version before kept no rows: the listener has none to give back.
#[test]
fn a_record_that_does_not_read_draws_nothing() {
    for kept in [None, Some(""), Some("[1]")] {
        assert_eq!(lists::back(kept), [], "{kept:?}");
    }
}

/// The glue is only in the WebAssembly build, so its source is held here: both listeners are declared, the
/// drawing of a check keeps what they need, and neither clears nor shows the panel.
#[test]
fn both_listeners_are_there_and_only_write_over() {
    let m = moldability_plugin::manifest::manifest("1.0.0").expect("manifest");
    let on = json!(["design.changed"]);
    let both = json!([{"entry": "changed", "on": on}, {"entry": "leave", "on": on}]);
    assert_eq!(m["runtime"]["listeners"], both);
    let component = include_str!("../src/component.rs");
    assert!(
        component.contains("\"leave\" if p.get(\"workspace\").is_none() => lists::changed(&p)")
    );
    let drawn = include_str!("../src/component/drawn.rs");
    assert!(drawn.contains("keep_for(&cells, Last::drawn("));
    let glue = include_str!("../src/component/lists.rs");
    for refused in ["clear_data", "show_panel"] {
        assert!(!glue.contains(refused), "{refused}");
    }
}
