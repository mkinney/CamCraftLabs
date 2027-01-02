//! The panel of a check while another design is open and the workspace stays open, and back on the checked
//! design (CamCraftLabs#1515): the listener can only write over the rows of the panel, so each test writes
//! over a drawn panel and looks at every table, list and button of it.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::text::with_language;
use machinability_plugin::rated::fingerprint;
use moldability_plugin::choices::{materials, row_name};
use moldability_plugin::kept::{Kept, first_cells, unchecked_cells};
use moldability_plugin::mold_rows::{kept as mold_of, over as mold_over};
use moldability_plugin::report::{later_status_over, shown_over};
use moldability_plugin::stale::{FIRST_ROWS, Last, Page, Shown, heard};
use moldability_plugin::text::{LANGUAGES, t};
use moldability_plugin::{mold_tab, options, steps};
use plugin_panel::{Cell, WIDTH, row_count, wrap};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::convert::Infallible;

/// What the panel shows: each cell by its table or list, its row and its column.
#[derive(Debug, Clone, Default, PartialEq)]
struct Screen(BTreeMap<String, BTreeMap<String, BTreeMap<String, Cell>>>);

impl Screen {
    fn of(cells: Vec<(String, Cell)>) -> Screen {
        let mut out = Screen::default();
        out.write(cells);
        out
    }

    fn write(&mut self, cells: Vec<(String, Cell)>) {
        for (path, cell) in cells {
            let mut parts = path.split('/').skip(1).map(String::from);
            let mut next = || parts.next().unwrap_or_default();
            let (bind, row, column) = (next(), format!("{:0>4}", next()), next());
            let table = self.0.entry(bind).or_default();
            table.entry(row).or_default().insert(column, cell);
        }
    }

    /// The rows of `bind` that show a text; for the buttons, those that are on.
    fn rows(&self, bind: &str) -> Vec<BTreeMap<String, Cell>> {
        let shows = |row: &&BTreeMap<String, Cell>| {
            row.iter().any(|(column, cell)| match cell {
                Cell::Text(t) => column != "id" && !t.is_empty(),
                Cell::Flag(on) => *on,
                _ => false,
            })
        };
        let rows = self.0.get(bind).into_iter().flat_map(BTreeMap::values);
        rows.filter(shows).cloned().collect()
    }

    /// The texts of `bind` in one, without spaces: Japanese has none where a row ends.
    fn words(&self, bind: &str) -> String {
        let text = |row: BTreeMap<String, Cell>| {
            row.into_iter().find_map(|(column, cell)| match cell {
                Cell::Text(t) if column != "id" => Some(plain(&t)),
                _ => None,
            })
        };
        self.rows(bind).into_iter().filter_map(text).collect()
    }

    /// Every table and list of the panel, and the buttons that are on.
    fn whole(&self) -> Vec<(&str, Vec<BTreeMap<String, Cell>>)> {
        self.0.keys().map(|b| (b.as_str(), self.rows(b))).collect()
    }
}

fn plain(text: &str) -> String {
    text.replace(' ', "")
}

fn tags() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"])
}

fn casting() -> Value {
    json!({"material": "aluminium-a356", "process": "gravity-permanent", "pull": "-z"})
}

/// The panel of a check of `part` with the dialog `values`, in the language of the run.
fn panel(part: &str, values: &Value) -> Kept {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../data/mold/solidcraft/{part}.step");
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(values).expect("settings");
    let checked = moldability_plugin::check(&step, &s, &["Body1".to_string()], &[]);
    let mut p = checked.expect("check").panel;
    p.complete(values.clone(), &s, 1, None);
    p
}

fn token(id: &str, revision: u32) -> Value {
    json!({"document_id": id, "revision": format!("r{revision}")})
}

fn shape(volume: f64) -> Option<String> {
    fingerprint(&json!({"bodies": [{"name": "Body1", "volume_mm3": volume}]}).to_string())
}

/// A checked panel as SolidCraft keeps it: the record and the rows of the tab Mold.
struct Checked {
    last: Last,
    mold: String,
    screen: Screen,
}

impl Checked {
    fn new(p: &Kept) -> Checked {
        let last = p.record(&token("a", 1), shape(100.0)).expect("record");
        Checked {
            last: Last::parse(&last.to_json().to_string()).expect("reads"),
            mold: mold_of(&p.cells()),
            screen: Screen::of(p.cells()),
        }
    }

    /// The listener on the design `now` with the shape `volume` and the stored `values`, as
    /// component/changed.rs draws it while the workspace stays open. Gives its reply.
    fn hear(&mut self, now: &Value, volume: f64, values: &Value) -> Value {
        let stored = || Ok::<_, Infallible>(Some(values.clone()));
        let (reply, page) =
            heard(Some(&self.last), now, false, stored, || shape(volume)).expect("no error");
        let Page::Over(Some(Shown {
            status,
            cells,
            mold,
        })) = page
        else {
            panic!("the whole first page over the panel of a check: {page:?}");
        };
        let shown = shown_over(Some(&self.last.status), Some(&self.last.status));
        self.screen.write(later_status_over(&status, &shown));
        self.screen.write(cells);
        self.screen.write(mold_over(Some(&self.mold), mold));
        reply
    }
}

/// From the checked design to another one and back: there every button is grey, the tab Fix has the
/// settings and no row of the check, and the status says whose the panel is; back, all is as it was.
#[test]
fn another_design_and_back() {
    for tag in tags() {
        with_language(tag, || {
            for (part, values) in [
                ("draft", json!({})),
                ("clean", json!({})),
                ("boss", casting()),
                ("wall", casting()),
            ] {
                let mut c = Checked::new(&panel(part, &values));
                let before = c.screen.clone();
                assert!(!before.rows("on").is_empty(), "{tag}, {part}");
                let reply = c.hear(&token("b", 1), 1.0, &values);
                assert_eq!(reply, json!({"checked": false}));
                let now = &c.screen;
                assert_eq!(now.rows("on"), [], "{tag}, {part}");
                let (_, lines) = steps::first(Some(&values));
                let lines: String = lines.iter().map(|(_, text)| plain(text)).collect();
                assert_eq!(now.words("step"), lines, "{tag}, {part}");
                let other = plain(t("status.other_design"));
                assert_eq!(now.words("status"), other, "{tag}, {part}");
                assert_eq!(now.words("mold"), other, "{tag}, {part}");
                for say in ["say-fix", "say-all", "say-mold"] {
                    assert_eq!(now.words(say), plain(t("step.press")), "{tag}");
                }
                // This listener cannot give these two back: the second one draws them (lists.rs).
                for bind in ["findings", "pour"] {
                    assert_eq!(now.rows(bind), before.rows(bind), "{tag}, {part}: {bind}");
                }
                let reply = c.hear(&token("a", 1), 100.0, &values);
                assert_eq!(reply, json!({"checked": true, "stale": false}));
                assert_eq!(c.screen.whole(), before.whole(), "{tag}, {part}");
            }
        });
    }
}

/// A new design that opens while the workspace stays open, when no check is kept (CamCraftLabs#1563): its panel
/// has the "It checks:" lines at once, with the stored settings, and no button that needs a check is on.
/// [`another_design_and_back`] has the same beside a checked design. That SolidCraft runs the listener for a new
/// design is seen in the window only.
#[test]
fn a_new_design_says_at_once_what_it_checks() {
    let source = include_str!("../src/component/drawn.rs");
    assert!(source.contains("&tab, Some(&noted), values);"));
    for tag in tags() {
        with_language(tag, || {
            for values in [json!({}), casting()] {
                let now = token("new", 1);
                let stored = || Ok::<_, Infallible>(Some(values.clone()));
                let heard = heard(None, &now, false, stored, || shape(1.0)).expect("no error");
                assert_eq!(heard, (json!({"checked": false}), Page::First), "{tag}");
                let tab = mold_tab::top();
                let page = Screen::of(unchecked_cells(None, &now, &tab, Some(""), Some(&values)));
                let (_, lines) = steps::first(Some(&values));
                let lines: String = lines.iter().map(|(_, text)| plain(text)).collect();
                assert!(!lines.is_empty(), "{tag}");
                assert_eq!(page.words("step"), lines, "{tag}");
                assert_eq!(page.rows("on"), [], "{tag}");
            }
        });
    }
}

/// The settings can change while the other design is open, and the checked design can come back edited: no
/// line of the settings is left then either.
#[test]
fn no_line_of_other_settings_is_left() {
    let long = json!({"material": "aluminium-a356", "process": "gravity-permanent", "pull": "xyz",
        "pull_xyz": "-0.70710678118654752,-0.40824829046386302,-0.57735026918962576".repeat(9)});
    for tag in tags() {
        with_language(tag, || {
            let mut c = Checked::new(&panel("clean", &json!({})));
            let before = c.screen.clone();
            c.hear(&token("b", 1), 1.0, &long);
            assert_eq!(c.screen.rows("step").len(), FIRST_ROWS, "{tag}");
            c.hear(&token("b", 2), 1.0, &json!({}));
            let (_, lines) = steps::first(None);
            let lines: String = lines.iter().map(|(_, text)| plain(text)).collect();
            assert_eq!(c.screen.words("step"), lines, "{tag}");
            c.hear(&token("c", 1), 1.0, &long);
            c.hear(&token("a", 2), 90.0, &json!({}));
            assert_eq!(c.screen.words("step"), plain(t("step.old")));
            c.hear(&token("c", 1), 1.0, &long);
            c.hear(&token("a", 3), 100.0, &json!({}));
            assert_eq!(c.screen.whole(), before.whole(), "{tag}");
        });
    }
}

/// The whole first page is only for a panel that is clear or that no check ever filled.
#[test]
fn the_whole_first_page_is_never_drawn_over_a_check() {
    let last = panel("clean", &json!({})).record(&token("a", 1), shape(100.0));
    let hear = |last: Option<&Last>, now: &Value, entered| {
        let none = || Ok::<_, Infallible>(None);
        let heard = heard(last, now, entered, none, || shape(100.0));
        heard.expect("no error")
    };
    let unchecked = json!({"checked": false});
    let first = (unchecked.clone(), Page::First);
    let b = token("b", 1);
    for entered in [false, true] {
        assert_eq!(hear(None, &b, entered), first, "no check, {entered}");
    }
    assert_eq!(hear(last.as_ref(), &b, true), first, "the panel is cleared");
    assert!(matches!(
        hear(last.as_ref(), &b, false).1,
        Page::Over(Some(_))
    ));
    // No design is named: the panel stays as it is.
    let nothing = (unchecked, Page::Over(None));
    assert_eq!(hear(last.as_ref(), &Value::Null, false), nothing);
    // Its own design has its check, also when the user steps into the workspace.
    for entered in [false, true] {
        let (reply, page) = hear(last.as_ref(), &token("a", 1), entered);
        assert_eq!(reply, json!({"checked": true, "stale": false}));
        assert!(matches!(page, Page::Over(Some(_))));
    }
}

/// [`FIRST_ROWS`] holds the settings lines whole, with every choice of the dialog in every language, and
/// the other texts that the listener puts into the tab Fix.
#[test]
fn the_lines_before_a_check_fit_the_rows_that_are_emptied() {
    let rows = |material: &str, process: &str, pull: &str| {
        let xyz = "-0.707107,-0.408248,-0.57735";
        let values =
            json!({"material": material, "process": process, "pull": pull, "pull_xyz": xyz});
        steps::broken(&steps::first(Some(&values)).1).len()
    };
    let mut most = 0;
    for tag in tags() {
        with_language(tag, || {
            let material = materials().expect("the materials").into_iter();
            let long = |id: &String| rows(id, "injection", "+z");
            let material = material.map(|(id, _)| id).max_by_key(long).expect("one");
            let ways = mold::cast::CASTING.iter().copied();
            for process in ways.chain(["injection", "rotational", "rubber"]) {
                assert!(process.len() < 11 || row_name("processes", process).is_some());
                for pull in ["+z", "-z", "+x", "-x", "+y", "-y", "xyz"] {
                    most = most.max(rows(&material, process, pull));
                }
            }
            for key in ["mold.made.about", "step.old"] {
                assert!(row_count(t(key), WIDTH) <= FIRST_ROWS, "{tag}: {key}");
            }
            // The page of a step into the workspace has the same lines, and a return goes over them.
            let page = Screen::of(first_cells(&mold_tab::first(), None));
            assert!(page.rows("step").len() <= FIRST_ROWS, "{tag}");
            assert!(!wrap(t("step.press"), WIDTH).is_empty());
        });
    }
    println!("the most rows: {most}");
    assert!(most <= FIRST_ROWS, "{most}");
}
