//! CamCraftLabs#1597: two designs, both rated, with different findings (one with none), switched
//! twice. The panel holds one check, so after a check of the second design the first shows only the
//! "not checked" state: no button that needs a check is on, every button that can be grey is
//! written off as the layout names them — one shared rule, not a list of buttons — and no text of
//! the other check stays. It is red without the repair.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability_plugin::list::Saved;
use machinability_plugin::make_it::ASK_ENTRY;
use machinability_plugin::rated::Shape;
use machinability_plugin::report::{self, Cell, LAYOUT};
use machinability_plugin::steps;
use machinability_plugin::text::t;
use machinability_plugin::{listen, on, rated};
use plugin_panel::switch;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const CORNER: &str = "fixed/sharp_corner";
const CLEAN: &str = "parts/clean";

fn rate(name: &str) -> Saved {
    let path = format!(
        "{}/../../data/machinability/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let rated = machinability_plugin::rate(&step, &Settings::default(), &["Body1".into()], &[]);
    Saved::new(rated.expect("rate").model, t("status.rated"))
}

fn token(id: &str, revision: &str) -> Value {
    json!({"document_id": id, "revision": revision})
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
    /// Both designs are rated, the corner first and the clean one after it, and the panel holds
    /// the clean one's check: the second check replaced the record of the first (CamCraftLabs#1597).
    fn both_rated() -> Panel {
        let corner = rate(CORNER);
        let clean = rate(CLEAN);
        let mut ratings = None;
        for (id, s) in [("a", &corner), ("b", &clean)] {
            let record = rated::record(&token(id, "1"), Some(id.into()), &s.status);
            let record = rated::with_top(record, steps::top(&s.model), Some("data".into()));
            ratings = Some(rated::with_rating(
                ratings.as_ref(),
                &token(id, "1"),
                record,
            ));
        }
        let mut panel = Panel {
            cells: BTreeMap::new(),
            state: listen::record(ratings.as_ref(), Some("b")),
            on: None,
            said: None,
            step: None,
        };
        panel.draw(&clean);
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
        self.redraw(report::screen(s));
        self.on = Some(json!(on::record(s)).to_string());
    }

    /// The listener for the design that `now` names, as component/changed.rs runs it. Gives its reply.
    fn hear(&mut self, now: &Value, shape: &str) -> Value {
        let checked = listen::check(&self.state, now, || {
            Some(Shape {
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

    /// The rows of the list `bind` that have a text.
    fn rows(&self, bind: &str) -> Vec<String> {
        let row = |k: usize| match self.cells.get(&format!("/{bind}/{k}/label"))? {
            Cell::Text(text) => Some(text.clone()),
            _ => None,
        };
        let all = (0..).map_while(row);
        all.filter(|text| !text.is_empty()).collect()
    }

    fn text(&self, bind: &str) -> String {
        self.rows(bind).join(" ")
    }

    /// The buttons that are on in the panel, by their entries.
    fn on(&self) -> Vec<String> {
        self.cells
            .iter()
            .filter(|(path, cell)| path.starts_with("/on/") && matches!(cell, Cell::Flag(true)))
            .map(|(path, _)| path.trim_start_matches("/on/").to_string())
            .collect()
    }
}

/// "Press Check part first" and nothing under it, in both say lists.
fn asks_for_a_check(panel: &Panel, when: &str) {
    for bind in ["say-fix", "say-all"] {
        assert_eq!(panel.text(bind), t("step.press"), "{when}: {bind}");
    }
}

/// The two designs, both checked with different findings (one with none), switched twice
/// (CamCraftLabs#1597): a design without a current check shows only the "not checked" state, and
/// the checked design comes back whole.
#[test]
fn two_designs_both_rated_switched_twice() {
    let mut panel = Panel::both_rated();
    let clean = rate(CLEAN);
    for here in ["a", "b", "a"] {
        // The shape each design was rated with: its own id (CamCraftLabs#1597).
        let reply = panel.hear(&token(here, "2"), here);
        if here == "a" {
            // A without a current check: the panel shows only the "not checked" state.
            assert_eq!(
                reply,
                json!({"rated": true, "state": "other_design"}),
                "round {here}"
            );
            let on = panel.on();
            assert_eq!(on, [ASK_ENTRY], "a button is on: {on:?}");
            asks_for_a_check(&panel, &format!("round {here}"));
        } else {
            // B has its own check: it comes back whole.
            assert_eq!(
                reply,
                json!({"rated": true, "stale": false}),
                "round {here}"
            );
            for entry in on::entries(&clean) {
                let path = switch::path(entry);
                assert_eq!(
                    panel.cells.get(&path),
                    Some(&Cell::Flag(true)),
                    "{entry} is not on again"
                );
            }
        }
    }
}

/// The page of a design without a check turns every button that can be grey off, as the layout
/// names them: one shared rule (CamCraftLabs#1597), not a list of buttons. Red without the repair:
/// the page then named only **Make it**.
#[test]
fn the_first_page_turns_every_button_off() {
    let cells = report::first(t("panel.first"));
    for entry in switch::switched(&LAYOUT) {
        let path = switch::path(entry);
        let flag = cells
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, c)| c)
            .unwrap_or_else(|| panic!("{entry} has no flag of its own"));
        let expected = if entry == ASK_ENTRY {
            // **Make it** checks the design first, so it works for each one.
            Cell::Flag(true)
        } else {
            Cell::Flag(false)
        };
        assert_eq!(*flag, expected, "{entry}");
    }
}

/// The one shared rule of the presses and the pages (CamCraftLabs#1597): the design has a current
/// check only when the record is of it, rated, and not stale.
#[test]
fn a_current_check_is_one_rule() {
    let panel = Panel::both_rated();
    let own = || {
        Some(Shape {
            fingerprint: "b".into(),
            ..Default::default()
        })
    };
    assert!(listen::current(&panel.state, &token("b", "1"), own));
    assert!(
        !listen::current(&panel.state, &token("a", "1"), own),
        "the record of B is not the check of A"
    );
    assert!(!listen::current(
        &listen::Listen::default(),
        &token("b", "1"),
        own
    ));
    let edited = || {
        Some(Shape {
            fingerprint: "z".into(),
            ..Default::default()
        })
    };
    assert!(
        !listen::current(&panel.state, &token("b", "2"), edited),
        "another shape is no current check"
    );
}
