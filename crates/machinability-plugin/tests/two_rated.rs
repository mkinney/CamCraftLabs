//! Two designs that were both checked, one after the other, with different findings (CamCraftLabs#1597).
//! SolidCraft keeps a panel for each open design, and only the rating that was drawn last is current: the panel
//! of the other design shows what a design shows that was never checked, and nothing of its own rating.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::list::{Saved, View};
use machinability_plugin::lists::{self, Keep, LISTENER_CELLS};
use machinability_plugin::on::{self, Design, needs_check};
use machinability_plugin::report::{Cell, LAYOUT, screen};
use machinability_plugin::text::{LANGUAGES, t};
use machinability_plugin::{listen, make_it, options, rated, steps};
use plugin_panel::{kept_rows, switch, unchecked};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Seen = BTreeMap<String, Cell>;

/// The part `name` rated, with its Make it page.
fn rate(name: &str) -> Saved {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../data/machinability/{name}.step");
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&json!({})).expect("settings");
    let r = machinability_plugin::rate(&step, &s, &["Body1".into()], &[]).expect("rate");
    let mut saved = Saved::new(r.model, t("status.rated"));
    let (answers, _) = make_it::answers(&json!({})).expect("answers");
    let sheet = make_it::sheet(&step, name, &s, &answers).expect("sheet");
    saved.model.make_it = Some(make_it::tab(&sheet));
    saved
}

fn token(id: &str) -> Value {
    json!({"document_id": id, "revision": "1"})
}

/// The shape of the design `id`.
fn shape(id: &str) -> Option<rated::Shape> {
    Some(rated::Shape {
        fingerprint: id.into(),
        ..Default::default()
    })
}

/// Every cell that the user can see or press. The step table has no rows to press, and the listener writes its
/// texts alone, so its ids and indents count for nothing.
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
            && !(p.starts_with("/step/") && !p.ends_with("/text"))
    };
    let own = cells.iter().filter(shows);
    own.map(|(p, c)| (p.clone(), c.clone())).collect()
}

/// SolidCraft with its open designs, and the plugin's user storage.
#[derive(Default)]
struct App {
    panels: BTreeMap<String, Seen>,
    drawn: Option<String>,
    ratings: Option<Value>,
    state: listen::Listen,
    on: String,
    say: String,
    step: String,
    kept: Option<Keep>,
    /// How many cells the second listener wrote last.
    second: usize,
}

impl App {
    /// **Check part** on the design `id`, as component.rs `rate_run`.
    fn rate(&mut self, id: &str, s: &Saved) {
        let cells = screen(s);
        let note = unchecked::note(self.drawn.as_deref(), id, &LAYOUT, &cells, false);
        self.drawn = Some(note);
        let kept = lists::keep(&cells, None);
        self.say = listen::say_of(&kept.cells);
        self.step = listen::step_of(&kept.cells);
        self.on = json!(on::record(s)).to_string();
        self.kept = Some(kept);
        let record = rated::record(&token(id), Some(id.into()), &s.status);
        let record = rated::with_top(record, steps::top(&s.model), Some("data".into()));
        let all = rated::with_rating(self.ratings.as_ref(), &token(id), record);
        self.state = listen::record(Some(&all), Some(id));
        self.ratings = Some(all);
        self.panels.insert(id.into(), cells.into_iter().collect());
    }

    /// The user opens the design `id`: both listeners, as component/changed.rs and component/lists.rs.
    fn open(&mut self, id: &str) -> Seen {
        let now = token(id);
        let own = unchecked::rows(self.drawn.as_deref(), id, &LAYOUT);
        let checked = listen::check(&self.state, &now, || shape(id));
        let (reply, shown) = listen::shown(&self.state, checked, || Some("data".into()));
        let (on, say) = (Some(self.on.as_str()), Some(self.say.as_str()));
        let mut cells = listen::over(&reply, shown.as_ref(), on, say);
        cells.extend(listen::step_over(&reply, Some(&self.step)));
        let other = listen::design(&reply) == Some(Design::Other);
        if other {
            unchecked::only_within(&mut cells, &LAYOUT, own.clone(), LISTENER_CELLS);
        }
        let kept = self.kept.as_ref().and_then(|k| k.lists.as_ref());
        let rows = kept.map(|[rows, _]| rows.as_str());
        let counts = kept.map(|[_, counts]| counts.as_str());
        let mut tables = lists::heard(&self.state, &now, None, (on, rows, None));
        if other {
            let own = kept_rows::at_least(own, counts, &lists::TABLES[1..]);
            unchecked::under_within(&mut tables, own, LISTENER_CELLS);
            self.second = tables.len();
        }
        cells.extend(tables);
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

/// Checks A, then B, and goes from one to the other twice; then the same with the check of A last.
fn switched_twice(a: &Saved, b: &Saved, what: &str) {
    let mut app = App::default();
    app.rate("a", a);
    app.rate("b", b);
    for (other, own) in [("a", "b"), ("b", "a")] {
        let rated = seen(&app.panels[own]);
        // A design that was never drawn: what every tab says without a check. **Make it** checks first.
        let never = app.open("never");
        let on = never.iter().filter(|(_, c)| **c == Cell::Flag(true));
        let on: Vec<&str> = on.map(|(p, _)| p.as_str()).collect();
        assert_eq!(on, ["/on/make-it-ask"], "{what}");
        for k in 0..2 {
            let what = format!("{what}, {other} beside the checked {own}, time {k}");
            same(&app.open(other), &never, &what);
            same(&app.open(own), &rated, &format!("{what}, and back"));
        }
        app.rate("a", a);
    }
}

const SHARP: &str = "solidcraft/sharp_corner";
const SLOT: &str = "solidcraft/deep_slot";
const CLEAN: &str = "solidcraft/clean";

#[test]
fn the_earlier_check_leaves_nothing_in_its_panel() {
    for (a, b) in [(SHARP, SLOT), (SLOT, CLEAN), ("fixes/deep_groove", CLEAN)] {
        let what = format!("{a}, {b}");
        let (mut a, b) = (rate(a), rate(b));
        switched_twice(&a, &b, &what);
        a.view = View {
            all: true,
            ..Default::default()
        };
        a.status = "A long line of the last action on this design. ".repeat(6);
        switched_twice(&a, &b, &format!("{what}, opened"));
    }
}

#[test]
fn in_every_language() {
    std::thread::scope(|scope| {
        for (tag, _) in LANGUAGES {
            scope.spawn(move || {
                with_language(tag, || switched_twice(&rate(SHARP), &rate(CLEAN), tag));
            });
        }
    });
}

/// A list of any length keeps the second listener within its cells (CamCraftLabs#1600): the short tables are
/// empty, and what stays is the end of the longest one.
#[test]
fn a_very_long_list_leaves_its_end_alone() {
    let (a, b) = (rate(SHARP), rate(CLEAN));
    let mut app = App::default();
    app.rate("a", &a);
    let mut cells = screen(&a);
    let first = plugin_panel::rows_of(&cells, "findings", "text");
    let long = |k| (format!("/findings/{k}/text"), Cell::Text("a row".into()));
    cells.extend((first..1500).map(long));
    let note = unchecked::note(app.drawn.as_deref(), "a", &LAYOUT, &cells, false);
    app.drawn = Some(note);
    app.panels.insert("a".into(), cells.into_iter().collect());
    app.rate("b", &b);
    let never = app.open("never");
    let mut now = app.open("a");
    assert_eq!(app.second, LISTENER_CELLS);
    let row = |p: &str| -> Option<usize> {
        p.strip_prefix("/findings/")?
            .split('/')
            .next()?
            .parse()
            .ok()
    };
    let left: BTreeSet<usize> = now
        .keys()
        .filter_map(|p| row(p))
        .filter(|k| *k >= 100)
        .collect();
    let from = *left.first().expect("the end of the list");
    assert!(left.iter().copied().eq(from..1500), "from {from}");
    now.retain(|p, _| row(p).is_none_or(|k| k < 100));
    same(&now, &never, "the rest");
}

/// A check of B that fails leaves no rating to show: A does not get its own back either.
#[test]
fn nothing_is_left_after_a_failed_check_of_the_other_design() {
    let mut app = App::default();
    app.rate("a", &rate(SHARP));
    app.rate("b", &rate(CLEAN));
    let all = rated::with_rating(app.ratings.as_ref(), &token("b"), Value::Null);
    app.state = listen::record(Some(&all), Some("b"));
    assert!(app.state.current.is_none());
    let never = app.open("never");
    same(&app.open("a"), &never, "a after a failed check of b");
}

/// A press that arrives all the same: only the rating that the panel shows lets it work.
#[test]
fn a_press_without_a_current_check_is_refused() {
    let mut app = App::default();
    assert!(!app.state.is_of(&token("a")));
    app.rate("a", &rate(SHARP));
    assert!(app.state.is_of(&token("a")));
    app.rate("b", &rate(CLEAN));
    // The rating of A is still stored, but its panel says that A was not checked.
    assert!(rated::of_design(app.ratings.as_ref(), &token("a")).is_some());
    assert!(!app.state.is_of(&token("a")) && app.state.is_of(&token("b")));
    assert!(!app.state.is_of(&Value::Null));
    assert_eq!(t("step.press"), "Press Check part first");
    for entry in switch::switched(&LAYOUT) {
        assert_eq!(needs_check(entry), entry != make_it::ASK_ENTRY, "{entry}");
    }
    for entry in ["rate", "settings", "report-save", "log-save", "show-jaws"] {
        assert!(!needs_check(entry), "{entry}");
    }
}

/// The glue is only in the WebAssembly build, so its source is held here: the presses ask before they run, the
/// kept panel is read of the current design alone, and every page goes through the one rule.
#[test]
fn the_glue_asks_and_draws_by_the_rule() {
    let step = include_str!("../src/component/step.rs");
    let resolve = step.split("fn resolve(").nth(1).expect("resolve");
    let asks = resolve
        .find("if no_check(&entry, &params)? {")
        .expect("the gate");
    assert!(
        asks < resolve
            .find("return chosen(entry, params)")
            .expect("the fix")
    );
    let component = include_str!("../src/component.rs");
    let kept = include_str!("../src/component/kept.rs");
    assert!(kept.contains("if step::rated_id(token).is_none() {\n        return Ok(None);"));
    assert!(component.contains("let (entry, p) = step::resolve(entry, p)?;"));
    let changed = include_str!("../src/component/changed.rs");
    assert_eq!(changed.matches("lists::only(").count(), 2);
    let lists = include_str!("../src/component/lists.rs");
    assert!(lists.contains("note(cells)?;\n    let kept = lists::keep("));
    let within = "unchecked::under_within(&mut cells, rows, LISTENER_CELLS);";
    assert!(lists.contains(within) && lists.contains("enter(now, usize::MAX)?;"));
    assert_eq!(lists.matches("at_least(own_rows(now)?, ").count(), 2);
    assert_eq!(changed.matches("LISTENER_CELLS)?").count(), 3);
    let apply = include_str!("../src/component/apply.rs");
    assert!(
        apply.contains(
            "FixFrom::All if options::is_panel_event(params) && !super::step::is_current("
        )
    );
}
