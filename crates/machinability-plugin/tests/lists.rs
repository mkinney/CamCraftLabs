//! The whole panel, over both `design.changed` listeners, when another design than the rated one is opened or
//! its workspace entered, and back (CamCraftLabs#1515): no row of the rating in any tab of the other
//! design, and exactly the drawn panel again on the rated one. The listeners only write over cells.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::failure::Plain;
use machinability_plugin::list::{Saved, View};
use machinability_plugin::lists::{self, Keep};
use machinability_plugin::report::{Cell, first, screen};
use machinability_plugin::text::{LANGUAGES, t};
use machinability_plugin::unrated::{failed, said as told, unrated};
use machinability_plugin::{listen, make_it, on, options, rated, steps};
use plugin_panel::{SAY_ALL, SAY_FIX, STATUS, kept_rows::is_of};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Seen = BTreeMap<String, Cell>;
const TABLES: [&str; 3] = ["step", "findings", "make"];

/// The part `name` rated with the dialog `values`, with its Make it page.
fn rate(name: &str, values: &Value) -> Saved {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../data/machinability/{name}.step");
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(values).expect("settings");
    let r = machinability_plugin::rate(&step, &s, &["Body1".into()], &[]).expect("rate");
    let mut saved = Saved::new(r.model, t("status.rated"));
    let (answers, _) = make_it::answers(&json!({})).expect("answers");
    let sheet = make_it::sheet(&step, name, &s, &answers).expect("sheet");
    saved.model.make_it = Some(make_it::tab(&sheet));
    saved
}

fn token(id: &str, revision: &str) -> Value {
    json!({"document_id": id, "revision": revision})
}

fn shape(name: &str) -> Option<rated::Shape> {
    Some(rated::Shape {
        fingerprint: name.into(),
        ..Default::default()
    })
}

/// The panel and the user storage, as component.rs, component/changed.rs and component/lists.rs use them.
struct Panel {
    cells: Seen,
    state: listen::Listen,
    said: Option<Value>,
    on: String,
    say: String,
    step: String,
    kept: Keep,
}

impl Panel {
    /// The rating `s` of the design `a` with the shape "a", drawn while `said` was kept of another design.
    fn drawn(s: &Saved, said: Option<Value>) -> Panel {
        let a = token("a", "1");
        let record = rated::record(&a, Some("a".into()), &s.status);
        let record = rated::with_top(record, steps::top(&s.model), Some("data".into()));
        let ratings = rated::with_rating(None, &a, record);
        let cells = screen(s);
        let kept = lists::keep(&cells, said.as_ref());
        Panel {
            state: listen::record(Some(&ratings), Some("a")),
            on: json!(on::record(s)).to_string(),
            say: listen::say_of(&kept.cells),
            step: listen::step_of(&kept.cells),
            cells: cells.into_iter().collect(),
            kept,
            said,
        }
    }

    /// Both listeners on the design `now` with the shape `is`.
    fn hear(&mut self, now: &Value, is: &str) {
        let checked = listen::check(&self.state, now, || shape(is));
        let (reply, shown) = listen::shown(&self.state, checked, || Some("data".into()));
        let (on, say) = (Some(self.on.as_str()), Some(self.say.as_str()));
        let mut cells = listen::over(&reply, shown.as_ref(), on, say);
        cells.extend(listen::step_over(&reply, Some(&self.step)));
        let [rows, counts] = self.kept.lists.as_ref().expect("kept");
        let kept = (on, Some(rows.as_str()), Some(counts.as_str()));
        cells.extend(lists::heard(&self.state, now, self.said.as_ref(), kept));
        self.cells.extend(cells);
    }

    /// The step into the workspace on the design `now`, which is not the rated one.
    fn enter(&mut self, now: &Value) {
        let [_, counts] = self.kept.lists.as_ref().expect("kept");
        let kept = [&self.on, &self.say, counts].map(|x| Some(x.as_str()));
        let cells = lists::entered(now, self.said.as_ref(), || shape("z"), kept.into());
        self.cells.extend(cells);
    }
}

/// Every cell that the user can see or press: an empty row has none, the first level is no indent, and a
/// button without a flag is off. The step table has no rows to press, so its ids count for nothing.
fn seen(cells: &Seen) -> Seen {
    let row = |p: &str| p.rsplit_once('/').map_or(String::new(), |(r, _)| r.into());
    let empty: BTreeSet<String> = cells
        .iter()
        .filter(|(p, c)| !p.ends_with("/id") && **c == Cell::Text(String::new()))
        .map(|(p, _)| row(p))
        .collect();
    let shows = |(p, c): &(&String, &Cell)| {
        !empty.contains(&row(p))
            && !matches!(c, Cell::Integer(0) | Cell::Flag(false))
            && !(p.starts_with("/step/") && p.ends_with("/id"))
    };
    let own = cells.iter().filter(shows);
    own.map(|(p, c)| (p.clone(), c.clone())).collect()
}

fn page_of(cells: Vec<(String, Cell)>) -> Seen {
    seen(&cells.into_iter().collect())
}

fn table(cells: &Seen, bind: &str) -> Seen {
    let own = cells.iter().filter(|(p, _)| is_of(p, bind));
    own.map(|(p, c)| (p.clone(), c.clone())).collect()
}

/// Fails with the cells that differ.
#[track_caller]
fn same(now: &Seen, want: &Seen, what: &str) {
    let paths: BTreeSet<&String> = now.keys().chain(want.keys()).collect();
    let other = paths.into_iter().filter(|p| now.get(*p) != want.get(*p));
    let other: Vec<_> = other.map(|p| (p, now.get(p), want.get(p))).collect();
    assert!(other.is_empty(), "{what}: (cell, now, wanted) {other:#?}");
}

/// A to B and back, heard and entered, from A as it was rated, as it was under a new token, and edited.
fn there_and_back(s: &Saved, said: Option<Value>, what: &str) {
    let b = token("b", "7");
    let mut panel = Panel::drawn(s, said.clone());
    let before = seen(&panel.cells);
    for bind in TABLES {
        assert!(!table(&before, bind).is_empty(), "{what}: {bind}");
    }
    let first = page_of(first(""));
    let none = t("status.not_rated_yet");
    let page = page_of(unrated(said.as_ref(), &b, || shape("z"), none));
    // **Make it** checks the design first, so it is on; a failed check says nothing of it.
    let but_make_it = |mut cells: Seen| {
        cells.remove("/on/make-it-ask");
        cells
    };
    for (revision, is) in [("1", "a"), ("2", "a"), ("3", "other")] {
        let what = format!("{what}, r{revision}");
        let a = token("a", revision);
        panel.hear(&a, is);
        let old = seen(&panel.cells);
        assert_eq!(old == before, is == "a", "{what}");
        let heard = |panel: &Panel| {
            let now = seen(&panel.cells);
            for bind in &TABLES[1..] {
                assert_eq!(table(&now, bind), table(&first, bind), "{what}: {bind}");
            }
            let words = |bind: &str| -> String {
                let rows = (0..99).filter_map(|k| {
                    let label = format!("/{bind}/{k}/label");
                    let text = format!("/{bind}/{k}/text");
                    match now.get(&label).or_else(|| now.get(&text)) {
                        Some(Cell::Text(t)) => Some(t.replace(' ', "")),
                        _ => None,
                    }
                });
                rows.collect()
            };
            assert_eq!(words("step"), t("step.old").replace(' ', ""), "{what}");
            let other = t("status.other_design").replace(' ', "");
            assert_eq!(words(STATUS), other, "{what}");
            for bind in [SAY_FIX, SAY_ALL] {
                assert_eq!(words(bind), t("step.press").replace(' ', ""), "{what}");
            }
            let on = now.iter().filter(|(_, c)| matches!(c, Cell::Flag(true)));
            let on: Vec<&str> = on.map(|(p, _)| p.as_str()).collect();
            assert_eq!(on, ["/on/make-it-ask"], "{what}");
            now
        };
        panel.hear(&b, "z");
        let other = heard(&panel);
        panel.hear(&a, is);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: heard, and back"),
        );
        panel.enter(&b);
        let entered = but_make_it(seen(&panel.cells));
        assert_eq!(entered, but_make_it(page.clone()), "{what}: entered");
        panel.hear(&a, is);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: entered, and back"),
        );
        // An edit of the other design after the step into the workspace there.
        panel.enter(&b);
        panel.hear(&b, "z");
        // The listener writes the texts of the step alone, so an indent of the rating can stand under them.
        let but_indents = |mut cells: Seen| {
            cells.retain(|p, _| !(p.starts_with("/step/") && p.ends_with("/indent")));
            cells
        };
        let now = but_indents(heard(&panel));
        assert_eq!(now, but_indents(other), "{what}: entered and edited");
        panel.hear(&a, is);
        same(
            &seen(&panel.cells),
            &old,
            &format!("{what}: and back again"),
        );
    }
}

#[test]
fn no_row_of_the_rating_on_another_design_and_the_way_back_is_whole() {
    let steel = json!({"material": "stainless-304", "directions": "6"});
    for values in [json!({}), steel] {
        for part in [
            "fixes/deep_groove",
            "other-ways/gusset_pocket",
            "fixed/sharp_corner",
        ] {
            let mut s = rate(part, &values);
            there_and_back(&s, None, &format!("{part}, {values}"));
            s.view = View {
                all: true,
                ..Default::default()
            };
            let page = s.model.make_it.as_mut().expect("a page");
            page.open = page.lines.iter().rposition(|l| l.why.is_some());
            there_and_back(&s, None, &format!("{part}, {values}, opened"));
        }
    }
}

/// What a press said on B has more rows than the first page: a reason, or the line of **Show jaws**. It
/// stands on B while B is as it was then.
#[test]
fn what_a_press_said_leaves_no_row() {
    let long = "There is no part in this design, and this reason is long. ".repeat(6);
    let plain = Plain {
        problem: long.clone(),
        todo: long.clone(),
    };
    let s = rate("fixed/sharp_corner", &json!({}));
    for (id, then) in [("b", "z"), ("b", "edited since"), ("c", "z")] {
        let (of, then) = (token(id, "1"), shape(then));
        for said in [
            failed(&of, &plain, then.as_ref()),
            told(&of, &long, then.as_ref(), None),
        ] {
            there_and_back(&s, Some(said), id);
        }
    }
}

#[test]
fn in_every_language() {
    std::thread::scope(|scope| {
        for (tag, _) in LANGUAGES {
            scope.spawn(move || {
                with_language(tag, || {
                    there_and_back(&rate("fixes/deep_groove", &json!({})), None, tag);
                });
            });
        }
    });
}

/// Without a rating `changed` draws the whole page, so the second listener leaves the panel as it is; so it
/// does when no design is named.
#[test]
fn without_a_rating_the_second_listener_draws_nothing() {
    let none = listen::Listen::default();
    let kept = (None, None, None);
    assert_eq!(lists::heard(&none, &token("b", "1"), None, kept), []);
    let panel = Panel::drawn(&rate("fixed/sharp_corner", &json!({})), None);
    assert_eq!(lists::heard(&panel.state, &Value::Null, None, kept), []);
}

/// The glue is only in the WebAssembly build, so its source is held here: both listeners are declared, every
/// drawing keeps the tables, and neither listener clears nor shows the panel.
#[test]
fn both_listeners_are_there_and_only_write_over() {
    let m = machinability_plugin::manifest::manifest("1.0.0").expect("manifest");
    let on = json!(["design.changed"]);
    let both = json!([{"entry": "changed", "on": on}, {"entry": "intent", "on": on}]);
    assert_eq!(m["runtime"]["listeners"], both);
    let component = include_str!("../src/component.rs");
    assert!(component.contains("let kept = lists::keep(&cells)?;"));
    assert!(component.contains("\"intent\" => lists::intent(&p)"));
    let glue = include_str!("../src/component/lists.rs");
    for refused in ["clear_data", "show_panel"] {
        assert!(!glue.contains(refused), "{refused}");
    }
}
