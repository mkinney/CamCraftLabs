//! The listener writes the two say lists over the panel (CamCraftLabs#1498): the lines that the panel
//! drew last when the design is the rated one, so that **Fix this** always names the fix that it runs,
//! and "Press Check part first" when it is not, with no row of the old text under it.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability_plugin::list::{self, Saved};
use machinability_plugin::report::{Cell, first, screen};
use machinability_plugin::steps::{self, NEXT, OTHER};
use machinability_plugin::text::t;
use machinability_plugin::{fixarea, listen, on, rated};
use plugin_panel::{WIDTH, wrap};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const GUSSET: &str = "other-ways/gusset_pocket";
const GROOVE: &str = "fixes/deep_groove";
const CHANNEL: &str = "other-ways/u_channel";
const CORNER: &str = "fixed/sharp_corner";

fn rate(name: &str) -> Saved {
    let path = format!(
        "{}/../../data/machinability/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let rated = machinability_plugin::rate(&step, &Settings::default(), &["Body1".into()], &[]);
    Saved::new(rated.expect("rate").model, t("status.rated"))
}

fn press(s: &mut Saved, entry: &str) {
    let steps = s.model.steps.as_mut().expect("steps");
    steps.press(entry).expect(entry);
}

/// A click on the row `row` of the tab All, as component/clicks.rs `show` keeps it.
fn click(s: &mut Saved, row: &str) {
    s.view = list::clicked(&s.model, &s.view, row);
    (s.way, s.chosen) = (0, Some(row.to_string()));
}

fn token(revision: &str) -> Value {
    json!({"document_id": "d1", "revision": revision})
}

/// The panel and the user storage of the plugin, as component.rs uses them.
struct Panel {
    cells: BTreeMap<String, Cell>,
    state: listen::Listen,
    on: Option<String>,
    said: Option<String>,
    step: Option<String>,
}

impl Panel {
    /// The rating `s` of the shape "a", drawn and stored.
    fn rated(s: &Saved) -> Panel {
        let record = rated::record(&token("1"), Some("a".into()), &s.status);
        let record = rated::with_top(record, steps::top(&s.model), Some("data".into()));
        let ratings = rated::with_rating(None, &token("1"), record);
        let mut panel = Panel {
            cells: BTreeMap::new(),
            state: listen::record(Some(&ratings), Some("d1")),
            on: None,
            said: None,
            step: None,
        };
        panel.draw(s);
        panel
    }

    /// component.rs `redraw`.
    fn redraw(&mut self, cells: Vec<(String, Cell)>) {
        self.said = Some(listen::say_of(&cells));
        self.step = Some(listen::step_of(&cells));
        self.cells = cells.into_iter().collect();
    }

    /// component.rs `draw`: every press ends with it.
    fn draw(&mut self, s: &Saved) {
        self.redraw(screen(s));
        self.on = Some(json!(on::record(s)).to_string());
    }

    /// The listener, for the revision `revision` of the design with the shape `shape`.
    fn listen(&mut self, revision: &str, shape: &str) -> Value {
        self.hear(&token(revision), shape)
    }

    /// The listener for the design that `now` names, as component/changed.rs runs it.
    fn hear(&mut self, now: &Value, shape: &str) -> Value {
        let checked = listen::check(&self.state, now, || {
            Some(rated::Shape {
                fingerprint: shape.into(),
                ..Default::default()
            })
        });
        let (reply, shown) = listen::shown(&self.state, checked, || Some("data".into()));
        let (on, said) = (self.on.as_deref(), self.said.as_deref());
        let mut cells = listen::over(&reply, shown.as_ref(), on, said);
        cells.extend(listen::step_over(&reply, self.step.as_deref()));
        self.cells.extend(cells);
        reply
    }

    /// The rows of the table or list `bind` that have a text in `column`.
    fn texts(&self, bind: &str, column: &str) -> Vec<String> {
        let row = |k: usize| match self.cells.get(&format!("/{bind}/{k}/{column}"))? {
            Cell::Text(text) => Some(text.clone()),
            _ => None,
        };
        let all = (0..).map_while(row);
        all.filter(|text| !text.is_empty()).collect()
    }

    /// The rows of the list `bind` that have a text.
    fn rows(&self, bind: &str) -> Vec<String> {
        self.texts(bind, "label")
    }

    fn text(&self, bind: &str) -> String {
        self.rows(bind).join(" ")
    }

    /// Both say lists have the lines of `s`, and **Fix this** names the way that it runs.
    fn says(&self, s: &Saved, when: &str) {
        let wrapped = |texts: Vec<String>| -> Vec<String> {
            texts.iter().flat_map(|x| wrap(x, WIDTH)).collect()
        };
        let fix = wrapped(vec![steps::say(&s.model)]);
        assert_eq!(self.rows("say-fix"), fix, "{when}");
        assert_eq!(self.rows("say-all"), wrapped(fixarea::say(s)), "{when}");
        let way = s.model.steps.as_ref().and_then(|x| x.way());
        let named = self.text("say-fix").starts_with("Fix this: ");
        assert_eq!(named, way.is_some(), "{when}: {}", self.text("say-fix"));
    }

    /// "Press Check part first" and nothing under it.
    fn asks_for_a_check(&self, when: &str) {
        for bind in ["say-fix", "say-all"] {
            assert_eq!(self.text(bind), t("step.press"), "{when}: {bind}");
        }
    }
}

/// The panel after a press that made `s` of `before`, through each way that the listener runs then:
/// the press's own new token, an edit and its undo, and a step out of the workspace and back.
fn stays(before: &Saved, s: &Saved, when: &str) {
    let mut panel = Panel::rated(before);
    panel.says(before, when);
    panel.draw(s);
    assert_eq!(panel.listen("2", "a")["stale"], false);
    panel.says(s, &format!("{when}, a new token"));
    assert_eq!(panel.listen("3", "b")["stale"], true);
    panel.asks_for_a_check(&format!("{when}, an edit"));
    assert_eq!(panel.listen("4", "a")["stale"], false);
    panel.says(s, &format!("{when}, the undo"));
    // The workspace runs the same entry as the user comes back: with the token of the rating, where
    // no status is written, and with the token of the press.
    for revision in ["1", "2"] {
        assert_eq!(panel.listen(revision, "a")["stale"], false);
        panel.says(s, &format!("{when}, back in the workspace"));
    }
}

/// The part `name` after a press of `entry`: the line of **Fix this** before and after.
fn after_press(name: &str, entry: &str) -> (Saved, String, String) {
    let before = rate(name);
    let mut s = before.clone();
    press(&mut s, entry);
    stays(&before, &s, &format!("{name}, {entry}"));
    let (old, new) = (steps::say(&before.model), steps::say(&s.model));
    assert_ne!(old, new, "{name}: the press changes the line");
    (s, old, new)
}

fn entry(s: &Saved) -> Option<&str> {
    let way = s.model.steps.as_ref().and_then(|x| x.way());
    way.map(|w| w.entry.as_str())
}

#[test]
fn other_way_keeps_its_line_after_the_listener() {
    let (s, old, new) = after_press(GUSSET, OTHER);
    assert!(old.starts_with("Fix this: rounds 4 corners"), "{old}");
    assert!(new.starts_with("Fix this: Relieve the corners"), "{new}");
    assert_eq!(entry(&s), Some("fix-relieve-diagonal"));
}

#[test]
fn next_to_a_step_without_a_button_keeps_its_line() {
    let (s, old, _) = after_press(GROOVE, NEXT);
    assert!(old.starts_with("Fix this: Widen"), "{old}");
    assert_eq!(entry(&s), None);
}

#[test]
fn next_to_a_step_with_a_button_keeps_its_line() {
    let (s, old, new) = after_press(CHANNEL, NEXT);
    assert!(!old.starts_with("Fix this: "), "{old}");
    assert!(new.starts_with("Fix this: Grow the radius"), "{new}");
    assert_eq!(entry(&s), Some("fix-grow-radius"));
}

/// A click on each rule of the tab All, also the one of the review with more rows than the rating: an
/// edit after it leaves none of them under "Press Check part first".
#[test]
fn a_click_on_a_row_keeps_its_lines_after_the_listener() {
    let mut longer = 0;
    for name in [GUSSET, GROOVE, CHANNEL, CORNER] {
        let before = rate(name);
        assert!(!before.model.rules.is_empty(), "{name}");
        for rule in &before.model.rules {
            let mut s = before.clone();
            click(&mut s, &rule.id);
            assert!(fixarea::say(&s)[0].starts_with("Fix chosen: "));
            stays(&before, &s, &format!("{name}, {}", rule.rule_id));
            let rows = |s: &Saved| -> usize {
                let lines = fixarea::say(s);
                lines.iter().map(|x| wrap(x, WIDTH).len()).sum()
            };
            longer += usize::from(rows(&s) > rows(&before));
        }
    }
    assert!(longer > 0, "a click with more rows than the rating");
}

/// Another design is open (CamCraftLabs#1546): no row of the old step stays, and **Fix this** is grey. Back
/// on the rated design all of it stands as it was drawn, also when its token is still that of the rating.
#[test]
fn another_design_says_to_check_again() {
    let other = json!({"document_id": "d2", "revision": "1"});
    for name in [CORNER, GUSSET, GROOVE] {
        let mut panel = Panel::rated(&rate(name));
        let all = |p: &Panel| {
            [
                p.texts("step", "text"),
                p.texts("summary", "label"),
                p.rows("status"),
            ]
        };
        let drawn = all(&panel);
        assert!(drawn[0].len() > 3, "{name}: {drawn:?}");
        for revision in ["1", "2"] {
            panel.hear(&other, "z");
            panel.asks_for_a_check("another design");
            assert_eq!(
                panel.texts("step", "text").join(" "),
                t("step.old"),
                "{name}"
            );
            assert_eq!(panel.text("status"), t("status.other_design"), "{name}");
            assert_eq!(panel.cells.get("/on/fix"), Some(&Cell::Flag(false)));
            panel.listen(revision, "a");
            assert_eq!(all(&panel), drawn, "{name}, revision {revision}");
        }
    }
}

/// A version before the lines left none: the lists of the rated design stay as they are.
#[test]
fn an_older_panel_leaves_the_lists() {
    let s = rate(CORNER);
    for said in [None, Some("no list".to_string())] {
        let mut panel = Panel::rated(&s);
        panel.said = said;
        let before = [panel.rows("say-fix"), panel.rows("say-all")];
        panel.listen("2", "a");
        assert_eq!([panel.rows("say-fix"), panel.rows("say-all")], before);
        panel.listen("3", "b");
        for bind in ["say-fix", "say-all"] {
            assert_eq!(panel.rows(bind)[0], wrap(t("step.press"), WIDTH)[0]);
        }
    }
}

/// The first page has lines too: they take the place of those of a rating before it.
#[test]
fn the_first_page_keeps_its_own_lines() {
    let mut panel = Panel::rated(&rate(CORNER));
    panel.redraw(first("none"));
    let rows = wrap(t("step.press"), WIDTH);
    let kept: [Vec<String>; 2] =
        serde_json::from_str(panel.said.as_deref().expect("kept")).expect("lists");
    assert_eq!(kept, [rows.clone(), rows]);
}

/// The glue is only in the WebAssembly build, so its source is held here: the panel is cleared for a
/// drawing in `redraw` only, which keeps the lines of what it draws, so no caller can forget it. Only
/// the step into the workspace (changed.rs) clears without keeping: that entry may not write storage.
#[test]
fn only_one_place_draws_the_whole_panel() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{e}"));
    let component = read(&src.join("component.rs"));
    assert_eq!(component.matches("clear_data(").count(), 1);
    let body = component.split("\nfn redraw(").nth(1).expect("redraw");
    let body = body.split("\n}\n").next().expect("its end");
    for part in [
        // The drawn cells, with the rows that a page of another design can add (CamCraftLabs#1515).
        "let kept = lists::keep(&cells)?;",
        "crate::listen::say_of(&kept)",
        "ui::clear_data(PANEL)",
        "ui::set_data(PANEL, &to_wit(cells))",
        "user_storage::set(crate::listen::SAY, &said)",
        "user_storage::set(crate::listen::STEP, &step)",
    ] {
        assert!(body.contains(part), "{part}: {body}");
    }
    assert_eq!(component.matches("listen::SAY,").count(), 1);
    for file in std::fs::read_dir(src.join("component")).expect("the glue") {
        let path = file.expect("a file").path();
        let source = read(&path);
        if path.ends_with("changed.rs") {
            assert!(source.contains("user_storage::get(crate::listen::SAY)"));
            assert!(source.contains("crate::listen::over("));
            continue;
        }
        assert!(!source.contains("clear_data("), "{}", path.display());
        assert!(!source.contains("listen::SAY,"), "{}", path.display());
    }
}
