//! What the panel said last stays when the listener runs after it (CamCraftLabs#1546), as long as it is so:
//! the line of the jaws follows from the jaws that are in the design now, whichever press kept it and
//! whatever was pressed since. An Undo, a Redo, a deleted jaw, a file that is opened again and a new body
//! each have their test, on a design with a rating and on one without.
//! Provenance: our own tests.

use machinability_plugin::failure::Plain;
use machinability_plugin::jaws_line::{self, JawsLine};
use machinability_plugin::list::{Model, Saved};
use machinability_plugin::report::Cell;
use machinability_plugin::text::t;
use machinability_plugin::{listen, rated, unrated};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const JAWS: &str = "The jaws are drawn.";
const FIXED: &str = "Fixture: fixed jaw";
const MOVABLE: &str = "Fixture: movable jaw";

/// The bodies of a design: (name, volume).
type Bodies = Vec<(&'static str, f64)>;

fn part() -> Bodies {
    vec![("Plate", 100.0)]
}

fn with_jaws() -> Bodies {
    vec![("Plate", 100.0), (FIXED, 7.0), (MOVABLE, 8.0)]
}

fn shape(bodies: &Bodies) -> Option<rated::Shape> {
    let body = |(name, volume): &(&str, f64)| json!({"name": name, "volume_mm3": volume});
    let bodies: Vec<Value> = bodies.iter().map(body).collect();
    rated::shape(&json!({ "bodies": bodies }).to_string())
}

fn jaws(bodies: &Bodies) -> JawsLine {
    let names = [FIXED.to_string(), MOVABLE.to_string()];
    JawsLine::new(JAWS, &names, shape(bodies).as_ref())
}

/// A design with a rating, and what the plugin keeps of it: the panel in the work folder and the ratings
/// in the user storage. Each press does with them what component/ does, and gives a new token.
struct Rated {
    id: &'static str,
    bodies: Bodies,
    revision: u32,
    file: Saved,
    ratings: Value,
}

impl Rated {
    fn new() -> Rated {
        let token = json!({"document_id": "d", "revision": "r:1"});
        let print = shape(&part()).map(|s| s.fingerprint);
        let record = rated::record(&token, print, t("step.rest.blue"));
        let model: Model =
            serde_json::from_value(json!({"rules": [], "radius": 1})).expect("reads");
        Rated {
            id: "d",
            bodies: part(),
            revision: 1,
            file: Saved::new(model, t("step.rest.blue")),
            ratings: rated::with_rating(None, &token, record),
        }
    }

    fn token(&self) -> Value {
        json!({"document_id": self.id, "revision": format!("r:{}", self.revision)})
    }

    /// The design has these bodies now: an edit, an Undo or a Redo.
    fn becomes(&mut self, bodies: Bodies) -> &mut Rated {
        self.bodies = bodies;
        self.revision += 1;
        self
    }

    /// component/step.rs `draw_kept`: notes the status of `saved` and gives the one that it draws.
    fn draw_kept(&mut self, saved: &Saved) -> String {
        self.revision += 1;
        let now = shape(&self.bodies);
        let (status, jaws) = (saved.status.as_str(), saved.jaws.as_ref());
        let noted = rated::with_status(&self.ratings, &self.token(), status, jaws);
        self.ratings = noted.expect("a rated design");
        jaws_line::now(status, jaws, now.as_ref()).to_string()
    }

    /// **Show jaws**: component/show_jaws.rs `say_line`.
    fn show_jaws(&mut self) -> String {
        self.bodies = with_jaws();
        self.file.status = JAWS.into();
        self.file.jaws = Some(jaws(&self.bodies));
        let saved = self.file.clone();
        self.draw_kept(&saved)
    }

    /// **Show all**: draws the panel of the work folder again.
    fn show_all(&mut self) -> String {
        // As the file keeps it.
        let text = serde_json::to_string(&self.file).expect("json");
        let saved = serde_json::from_str(&text).expect("reads");
        self.draw_kept(&saved)
    }

    /// A press that says `text` and does not keep it in the work folder, as **Save the log**.
    fn says(&mut self, text: &str) -> String {
        let mut saved = self.file.clone();
        saved.status = text.into();
        self.draw_kept(&saved)
    }

    /// What the listener writes in the status, from its own small record.
    fn hears(&self) -> String {
        let record = listen::record(Some(&self.ratings), Some("d"));
        let text = serde_json::to_string(&record).expect("json");
        let record = listen::read(Some(&text)).expect("reads");
        let said = listen::check(&record, &self.token(), || shape(&self.bodies)).1;
        said.expect("a status")
    }
}

fn plain() -> &'static str {
    t("status.rated")
}

#[test]
fn the_listener_says_what_the_panel_said_last() {
    let mut d = Rated::new();
    for said in [t("status.selected"), "The log is saved.", t("status.way")] {
        assert_eq!(d.says(said), said);
        assert_eq!(d.hears(), said);
        d.revision += 1;
        assert_eq!(d.hears(), said, "under a newer token");
    }
    // Another design, or one whose rating failed, has no status to change.
    let other = json!({"document_id": "e", "revision": "r:1"});
    assert_eq!(rated::with_status(&d.ratings, &other, JAWS, None), None);
    let failed = rated::with_rating(Some(&d.ratings), &d.token(), Value::Null);
    assert_eq!(rated::with_status(&failed, &d.token(), JAWS, None), None);
}

#[test]
fn an_undo_and_a_redo_of_show_jaws_each_have_their_line() {
    let mut d = Rated::new();
    assert_eq!(d.show_jaws(), JAWS);
    assert_eq!(d.hears(), JAWS);
    for _ in 0..2 {
        assert_eq!(d.becomes(part()).hears(), plain(), "Undo");
        assert_eq!(d.becomes(with_jaws()).hears(), JAWS, "Redo");
    }
}

/// The first order of the review of PR #1565: the second **Show all** brought the line back.
#[test]
fn show_all_after_the_undo_does_not_bring_the_line_back() {
    let mut d = Rated::new();
    d.show_jaws();
    d.becomes(part());
    for press in 1..=3 {
        assert_eq!(d.show_all(), plain(), "press {press}");
        assert_eq!(d.hears(), plain(), "after press {press}");
    }
    // The Redo draws the jaws again, and Show all did not forget their line.
    assert_eq!(d.becomes(with_jaws()).hears(), JAWS);
    assert_eq!(d.show_all(), JAWS);
}

/// The second order of that review: a press between them says something else, and the line of the kept panel
/// was then noted as any other text.
#[test]
fn a_press_between_does_not_make_the_line_stay() {
    let mut d = Rated::new();
    d.show_jaws();
    assert_eq!(d.says("The log is saved."), "The log is saved.");
    assert_eq!(d.hears(), "The log is saved.");
    assert_eq!(d.show_all(), JAWS, "the jaws are drawn");
    assert_eq!(d.hears(), JAWS);
    assert_eq!(d.becomes(part()).hears(), plain(), "Undo");
    assert_eq!(d.show_all(), plain());
}

#[test]
fn a_jaw_that_is_deleted_or_changed_takes_the_line_away() {
    let one = || vec![("Plate", 100.0), (FIXED, 7.0)];
    let cut = || vec![("Plate", 100.0), (FIXED, 7.0), (MOVABLE, 5.0)];
    // A fixture body of the user is no jaw, whatever its name begins with.
    let own = || vec![("Plate", 100.0), ("Fixture: base plate", 9.0)];
    for left in [one(), cut(), own()] {
        let mut d = Rated::new();
        d.show_jaws();
        assert_eq!(d.becomes(left).hears(), plain());
        assert_eq!(d.show_all(), plain());
        assert_eq!(d.hears(), plain());
        assert_eq!(d.becomes(with_jaws()).hears(), JAWS, "Undo of it");
    }
    // Beside the jaws it changes nothing.
    let mut both = with_jaws();
    both.extend(own().pop());
    let mut d = Rated::new();
    d.show_jaws();
    assert_eq!(d.becomes(both).hears(), JAWS);
}

#[test]
fn a_new_body_makes_the_rating_old_and_not_the_line_true() {
    let mut d = Rated::new();
    d.show_jaws();
    let mut more = with_jaws();
    more.push(("Boss", 3.0));
    assert_eq!(d.becomes(more).hears(), t("status.stale"));
    assert_eq!(d.becomes(with_jaws()).hears(), JAWS);
    // A new body in place of the jaws.
    let other = vec![("Plate", 100.0), ("Boss", 3.0)];
    assert_eq!(d.becomes(other).hears(), t("status.stale"));
}

/// SolidCraft gives a design a new id each time it opens it: the jaws are in the file, but no rating is of
/// this design, so nothing that was said on the old one is said again.
#[test]
fn a_file_that_is_opened_again_has_no_line_of_before() {
    let mut d = Rated::new();
    d.show_jaws();
    d.id = "opened again";
    assert_eq!(d.hears(), t("status.other_design"));
    let shown = listen::record(Some(&d.ratings), Some(d.id));
    let (reply, said) = listen::check(&shown, &d.token(), || shape(&d.bodies));
    assert_eq!(reply["state"], "not_rated");
    assert_eq!(said.as_deref(), Some(t("status.not_rated_yet")));
    // Nor what was said on a design without a rating.
    let old = json!({"document_id": "d", "revision": "r:1"});
    let line = jaws(&with_jaws());
    let kept = unrated::said(&old, JAWS, shape(&with_jaws()).as_ref(), Some(&line));
    let never = || -> Option<rated::Shape> { panic!("the shape of another design is not read") };
    let cells = unrated::unrated(Some(&kept), &d.token(), never, "none");
    assert_eq!(status(&shown_over(&[&cells])), "none");
}

/// Jaws that SolidCraft could not measure are not known to be there.
#[test]
fn jaws_that_are_not_measured_have_no_line() {
    let names = [FIXED.to_string()];
    let line = JawsLine::new(JAWS, &names, None);
    let there = shape(&with_jaws());
    assert_eq!(jaws_line::now(JAWS, Some(&line), there.as_ref()), plain());
    let line = jaws(&with_jaws());
    assert_eq!(jaws_line::now(JAWS, Some(&line), None), plain());
}

/// The texts that the panel shows after `draws`, each over the one before, as the listener draws.
fn shown_over(draws: &[&[(String, Cell)]]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (path, cell) in draws.iter().copied().flatten() {
        if let Cell::Text(text) = cell
            && !path.ends_with("/id")
        {
            out.insert(path.clone(), text.clone());
        }
    }
    out.retain(|_, text| !text.is_empty());
    out
}

fn status(panel: &BTreeMap<String, String>) -> String {
    let rows = panel
        .iter()
        .filter(|(path, _)| path.starts_with("/status/"));
    rows.map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// On a design without a rating the line of the jaws follows the design too, and no row of the longer text
/// is left when the shorter one is drawn over it.
#[test]
fn without_a_rating_the_line_follows_the_design() {
    let token = json!({"document_id": "d", "revision": "r:1"});
    let there = shape(&with_jaws());
    let long = "The jaws are drawn, and this line is long. ".repeat(5);
    let none = t("status.not_rated_yet");
    for line in [JAWS, long.trim()] {
        let names = [FIXED.to_string(), MOVABLE.to_string()];
        let jaws = JawsLine::new(line, &names, there.as_ref());
        let kept = unrated::said(&token, line, there.as_ref(), Some(&jaws));
        let draw = |now: Bodies| unrated::unrated(Some(&kept), &token, || shape(&now), none);
        let one = vec![("Plate", 100.0), (MOVABLE, 8.0)];
        let mut more = with_jaws();
        more.push(("Boss", 3.0));
        let drawn = draw(with_jaws());
        assert_eq!(status(&shown_over(&[&drawn])), line);
        for changed in [part(), one, more] {
            let gone = draw(changed);
            let panel = shown_over(&[&drawn, &gone]);
            assert_eq!(status(&panel), none);
            let again = shown_over(&[&drawn, &gone, &drawn]);
            assert_eq!(status(&again), line, "Redo");
        }
    }
}

/// The reason of a failed check is about the design that failed: one that gets a body is no longer without
/// one. After an Undo the reason is back, and neither page leaves a row in the other.
#[test]
fn a_reason_goes_when_the_design_gets_a_body() {
    let token = json!({"document_id": "d", "revision": "r:1"});
    let none = t("status.not_rated_yet");
    let first = machinability_plugin::report::first(none);
    for (problem, todo) in [
        ("P.".into(), "T.".into()),
        ("Long. ".repeat(40), "Do. ".repeat(40)),
    ] {
        let plain = Plain { problem, todo };
        let empty = shape(&vec![]);
        assert!(empty.is_some());
        let kept = unrated::failed(&token, &plain, empty.as_ref());
        let draw = |now: Bodies| unrated::unrated(Some(&kept), &token, || shape(&now), none);
        let why = machinability_plugin::failure::rate_cells(&plain);
        let (failed, body) = (draw(vec![]), draw(part()));
        assert_eq!(shown_over(&[&why, &failed]), shown_over(&[&why]));
        assert_eq!(shown_over(&[&why, &body]), shown_over(&[&first]));
        assert_eq!(shown_over(&[&why, &body, &failed]), shown_over(&[&why]));
        // A design that cannot be measured now says nothing against the reason.
        let unknown = unrated::unrated(Some(&kept), &token, || None, none);
        assert_eq!(unknown, failed);
    }
}

/// The runs are wasm glue, so their source is held: every kept panel is drawn by one function, which asks
/// jaws_line.rs what to say now and notes what is kept, not what it drew.
#[test]
fn every_kept_panel_is_drawn_from_the_design_as_it_is_now() {
    let step = include_str!("../src/component/step.rs");
    let body = |source: &'static str, name: &str| -> &'static str {
        let rest = source.split(name).nth(1).expect("the function");
        rest.split("\n}\n").next().expect("its end")
    };
    let drawn = body(step, "fn draw_kept(");
    let now = drawn
        .find("jaws_line::now(&saved.status, saved.jaws.as_ref(), shape.as_ref())")
        .expect("what it says now");
    let noted = drawn.find("note_status(now, saved)?").expect("the note");
    let draw = drawn.find("draw(&drawn)?").expect("the panel");
    assert!(now < noted && noted < draw);
    assert!(body(step, "fn note_status(").contains("with_status(&all, now, text, jaws)"));
    // Show jaws keeps its line with the jaws, notes it on a changed design too, and draws.
    let show_jaws = include_str!("../src/component/show_jaws.rs");
    assert!(show_jaws.contains("JawsLine::new(&line, &names, shape().as_ref())"));
    let say = body(show_jaws, "fn say_line(");
    let mut at = 0;
    for part in [
        "saved.jaws = Some(jaws)",
        "places::unblue",
        "keep(&now, &saved)?",
        "note_status(&now, &saved)?",
        "draw_kept(&now, &saved)",
    ] {
        at += say[at..].find(part).expect(part);
    }
    // A step on a changed design keeps no line of the changed design, nor one of faces it did not select.
    let press = body(step, "fn press(");
    assert!(press.contains("(t(\"status.rated\").into(), t(\"status.stale\").into())"));
    let kept = press.find("keep(&now, &saved)?").expect("kept");
    assert!(kept < press.find("saved.status = says").expect("only drawn"));
}
