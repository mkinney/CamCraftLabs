//! Is the panel's rating current? (CamCraftLabs#310): a row click or a new design token never
//! makes a rating stale; a change of a body's volume, area, centre of mass or bounding box does. The same entries run
//! through SolidCraft headless in CI (sequence-tests/*.json).

use machinability_plugin::list::model_file;
use machinability_plugin::listen::{self, Listen};
use machinability_plugin::rated;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const RATED: &str = "Rated the design as it is now.";
const STALE: &str = "The design has changed since this rating: press Check part.";
const STALE_ROW: &str =
    "the design has changed since it was rated; press Check part and click the corner";
const NOT_RATED_YET: &str =
    "This design is not rated yet: press Check part at the top of this panel.";
const OTHER_DESIGN: &str = "This panel is not of this design: press Check part.";

/// An `inspect.measure` reply of one body, as SolidCraft 0.60.2 gives it.
fn measure(volume: f64) -> String {
    json!({"body_count": 1, "bodies": [{"name": "Plate", "closed": true, "volume_mm3": volume,
        "area_mm2": 22140.0, "center_of_mass": [0.0, 0.0, 2.0],
        "bbox": {"min": [-60.0, -40.0, 0.0], "max": [60.0, 40.0, 4.0]},
        "faces": 6, "face_types": {"plane": 6}, "notes": [], "material": null}],
        "total": {"volume_mm3": volume}})
    .to_string()
}

fn shape(volume: f64) -> Option<String> {
    rated::fingerprint(&measure(volume))
}

/// The listener's shape closure over a fingerprint: no jaw is drawn (CamCraftLabs#1546).
fn plain(text: Option<String>) -> Option<rated::Shape> {
    text.map(|fingerprint| rated::Shape {
        fingerprint,
        ..Default::default()
    })
}

fn token(n: u32) -> Value {
    json!({"document_id": "d", "revision": format!("r:{n}")})
}

/// The listener's record of design `d` shown with the rating `record`.
fn shown_d(record: Value) -> Listen {
    let all = rated::with_rating(None, &token(0), record);
    listen::record(Some(&all), Some("d"))
}

#[test]
fn the_shape_is_each_body_rounded_so_the_same_design_gives_the_same_shape() {
    let a = shape(34944.0).unwrap();
    assert_eq!(Some(&a), shape(34944.00000001).as_ref());
    assert_ne!(Some(&a), shape(34945.450708).as_ref());
    assert_eq!(
        a,
        "\"Plate\":349440000,221400000,0,0,20000000,-600000,-400000,0,600000,400000,40000,;"
    );
    assert_eq!(rated::fingerprint(r#"{"error": "no design"}"#), None);
    assert_eq!(rated::fingerprint("not json"), None);
    // A body without numbers still has a fingerprint, which no measured body has.
    let bare = rated::fingerprint(r#"{"bodies": [{"name": "Plate", "volume_mm3": null}]}"#);
    assert_eq!(bare.as_deref(), Some("\"Plate\":-,-,;"));
}

#[test]
fn a_rating_is_current_only_for_the_same_shape() {
    let record = rated::record(&token(1), shape(34944.0), RATED);
    assert!(rated::is_current(&record, shape(34944.0).as_deref()));
    assert!(!rated::is_current(&record, shape(34945.45).as_deref()));
    assert!(!rated::is_current(&record, None), "an unmeasured design");
    // A rating stored by plugin 0.1.0 (the token alone, or the after-fix marker) or by 0.2.0
    // (its shape as a JSON tree) has no fingerprint: press Check part once.
    assert!(!rated::is_current(&token(1), shape(34944.0).as_deref()));
    let marker = json!({"after_fix": token(1), "status": "4 corner(s) rounded"});
    assert!(!rated::is_current(&marker, shape(34944.0).as_deref()));
    let old = json!({"token": token(1), "shape": [{"name": "Plate"}], "status": RATED});
    assert!(!rated::is_current(&old, shape(34944.0).as_deref()));
}

/// The owner's report: Rate, click a row, the token moves on (the row click and the rating are
/// edit calls), and the panel must not call the rating stale.
#[test]
fn a_new_token_with_the_same_shape_is_not_stale() {
    let state = shown_d(rated::record(&token(1), shape(34944.0), RATED));
    // Same token: fresh, and the shape is not even measured.
    let (reply, text) = listen::check(&state, &token(1), || panic!("measured"));
    assert_eq!(reply, json!({"rated": true, "stale": false}));
    assert_eq!(text.as_deref(), Some(RATED));
    // New token, same shape (row click, rate, undo and redo): fresh, its own status back.
    let (reply, text) = listen::check(&state, &token(2), || plain(shape(34944.0)));
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some(RATED));
}

#[test]
fn a_change_of_geometry_is_stale() {
    let state = shown_d(rated::record(&token(1), shape(34944.0), RATED));
    let (reply, text) = listen::check(&state, &token(2), || plain(shape(34945.45)));
    assert_eq!(reply["stale"], true);
    assert_eq!(text.as_deref(), Some(STALE));
    // A design SolidCraft cannot measure is not taken for the rated one.
    let (reply, _) = listen::check(&state, &token(2), || None);
    assert_eq!(reply["stale"], true);
}

/// After a fix the panel shows the fixed design's rating and the fix's status, stored with the
/// fixed shape and no token: the commit's new token is the same shape, so it stays fresh and the
/// status stays; an Undo goes back to the shape before, which is stale.
#[test]
fn after_a_fix_the_rating_is_the_fixed_design() {
    let status =
        "1 corner(s) rounded with R1.3: 1 finding(s) gone, 72 left, 0 new. Undo takes it back.";
    let fixed = rated::design_only(&token(2));
    let state = shown_d(rated::record(&fixed, shape(34945.45), status));
    let (reply, text) = listen::check(&state, &token(3), || plain(shape(34945.45)));
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some(status));
    let (reply, text) = listen::check(&state, &token(4), || plain(shape(34944.0)));
    assert_eq!(reply["stale"], true);
    assert_eq!(text.as_deref(), Some(STALE));
    // A null revision never matches a null stored revision.
    let (_, text) = listen::check(&state, &fixed, || plain(shape(34945.45)));
    assert_eq!(text.as_deref(), Some(status));
}

/// A row fix on a stale rating applies nothing and says why in its reply, which the panel shows
/// (the call succeeds, so SolidCraft keeps the panel's status; CamCraftLabs#310).
#[test]
fn a_stale_row_fix_is_a_refusal_with_its_reason() {
    let r = rated::stale_refusal();
    assert_eq!(r["applied"], false);
    assert_eq!(r["corners"], 0);
    assert_eq!(r["stale"], true);
    assert_eq!(r["status"], STALE_ROW);
    assert!(STALE_ROW.contains("press Check part"));
}

#[test]
fn a_fix_button_takes_the_row_of_its_event_else_the_row_clicked_last() {
    let event = json!({"panel": "machinability", "event": "press", "row": "5|0.10,0.11"});
    assert_eq!(
        rated::row(&event, Some("1|0.2".into())).as_deref(),
        Some("5|0.10,0.11")
    );
    let bare = json!({"panel": "machinability", "event": "press"});
    assert_eq!(
        rated::row(&bare, Some("1|0.2".into())).as_deref(),
        Some("1|0.2")
    );
    // A row that names no finding is not taken (review of CamCraftLabs#1418).
    for row in ["none0", "none1000", "checks", "w1", "m3"] {
        let event = json!({"panel": "machinability", "event": "press", "row": row});
        let taken = rated::row(&event, Some("1|0.2".into()));
        assert_eq!(taken.as_deref(), Some("1|0.2"), "{row}");
        assert_eq!(rated::row(&event, None), None, "{row}");
    }
    // A wrong row of a script is not hidden.
    let wrong = rated::row(&json!({"row": "x"}), Some("1|0.2".into()));
    assert_eq!(wrong.as_deref(), Some("x"));
    assert_eq!(rated::row(&json!({"row": ""}), None), None);
    assert_eq!(rated::row(&bare, None), None);
}

fn of(doc: &str, n: u32) -> Value {
    json!({"document_id": doc, "revision": format!("r:{n}")})
}

/// Each open design keeps its own rating (CamCraftLabs#309): rating B does not make A's stale,
/// and the oldest designs are dropped beyond the limit.
#[test]
fn each_design_keeps_its_own_rating() {
    let a_shape = shape(34944.0);
    let b_shape = shape(1000.0);
    let all = rated::with_rating(
        None,
        &of("a", 1),
        rated::record(&of("a", 1), a_shape, RATED),
    );
    let all = rated::with_rating(
        Some(&all),
        &of("b", 1),
        rated::record(&of("b", 1), b_shape, RATED),
    );
    assert!(rated::of_design(Some(&all), &of("a", 7)).is_some());
    assert!(rated::of_design(Some(&all), &of("b", 7)).is_some());
    assert!(rated::of_design(Some(&all), &of("c", 1)).is_none());
    let mut many = all.clone();
    for i in 0..rated::KEEP_DESIGNS {
        let t = of(&format!("d{i}"), 1);
        many = rated::with_rating(Some(&many), &t, rated::record(&t, None, RATED));
    }
    assert!(
        rated::of_design(Some(&many), &of("a", 1)).is_none(),
        "oldest dropped"
    );
    assert_eq!(
        many["order"].as_array().map(Vec::len),
        Some(rated::KEEP_DESIGNS)
    );
    // A failed rating is stored as null: the design then has none.
    let failed = rated::with_rating(Some(&all), &of("a", 2), Value::Null);
    assert!(rated::of_design(Some(&failed), &of("a", 2)).is_none());
}

/// A plugin can delete no file (CamCraftLabs#1632): a new design takes the panel file of the one that it
/// pushes out, so there is one file for each kept design and never one that nothing uses.
#[test]
fn a_new_design_takes_the_panel_file_of_the_one_it_pushes_out() {
    let files = |all: &Value| -> BTreeSet<String> {
        let names = all["files"].as_object().expect("files").values();
        names.map(|v| v.as_str().expect("name").into()).collect()
    };
    let mut all = Value::Null;
    let mut first = BTreeSet::new();
    for i in 0..3 * rated::KEEP_DESIGNS {
        let t = of(&format!("d{i}"), 1);
        // The file is known before the rating is kept, and is the same one after it.
        let before = rated::panel_file(Some(&all), &t);
        all = rated::with_rating(Some(&all), &t, rated::record(&t, None, RATED));
        assert_eq!(rated::panel_file(Some(&all), &t), before);
        assert_eq!(files(&all).len(), (i + 1).min(rated::KEEP_DESIGNS));
        if i + 1 == rated::KEEP_DESIGNS {
            first = files(&all);
        }
    }
    assert_eq!(files(&all), first);
    // Another rating of a kept design leaves every file with its design.
    let again = of("d20", 2);
    let next = rated::with_rating(Some(&all), &again, rated::record(&again, None, RATED));
    assert_eq!(next["files"], all["files"]);
}

/// The ratings of an older version name no files: each design has the one made from its id.
#[test]
fn the_panels_of_an_older_version_keep_their_files() {
    let mut old = rated::with_rating(None, &of("a", 1), Value::Null);
    old.as_object_mut().expect("object").remove("files");
    let name = Some(model_file("a"));
    assert_eq!(rated::panel_file(Some(&old), &of("a", 2)), name);
    let next = rated::with_rating(Some(&old), &of("b", 1), Value::Null);
    assert_eq!(next["files"]["a"], json!(name));
    assert_eq!(rated::panel_file(Some(&old), &Value::Null), None);
}

/// Switching to a design with no rating, or to another design than the panel shows, says so in
/// a whole sentence; the panel's own design is checked as before.
#[test]
fn another_design_says_so_in_a_sentence() {
    let all = rated::with_rating(
        None,
        &of("a", 1),
        rated::record(&of("a", 1), shape(34944.0), RATED),
    );
    let none = listen::record(Some(&all), None);
    let (reply, text) = listen::check(&none, &of("new", 1), || None);
    assert_eq!(reply, json!({"rated": false, "state": "not_rated"}));
    assert_eq!(text.as_deref(), Some(NOT_RATED_YET));
    let a = listen::record(Some(&all), Some("a"));
    let (reply, text) = listen::check(&a, &of("b", 1), || None);
    assert_eq!(reply, json!({"rated": false, "state": "other_design"}));
    assert_eq!(text.as_deref(), Some(OTHER_DESIGN));
    // The panel shows b while a has a rating of its own: a says so.
    let b = listen::record(Some(&all), Some("b"));
    let (reply, _) = listen::check(&b, &of("a", 1), || None);
    assert_eq!(reply, json!({"rated": true, "state": "other_design"}));
    let (reply, text) = listen::check(&a, &of("a", 1), || None);
    assert_eq!(reply, json!({"rated": true, "stale": false}));
    // Back from another design, the panel says its own status again (CamCraftLabs#1546).
    assert_eq!(text.as_deref(), Some(RATED));
    let (reply, _) = listen::check(&a, &of("a", 2), || plain(shape(34944.0)));
    assert_eq!(reply["stale"], false);
    // No design at all: nothing to say.
    let (reply, text) = listen::check(&a, &Value::Null, || None);
    assert_eq!(reply, json!({"rated": false}));
    assert_eq!(text, None);
    // Nothing stored yet (a first run, or a rating kept by 0.2.0): not rated.
    let (reply, text) = listen::check(&Listen::default(), &of("a", 1), || None);
    assert_eq!(reply, json!({"rated": false, "state": "not_rated"}));
    assert_eq!(text.as_deref(), Some(NOT_RATED_YET));
    for t in [NOT_RATED_YET, OTHER_DESIGN] {
        assert!(t.ends_with('.') && t.contains("press Check part"), "{t}");
    }
}

/// A fix stores its rating under the design only (no revision): the commit's token is new, so
/// the shape decides.
#[test]
fn a_fix_rating_is_stored_by_design_only() {
    let t = rated::design_only(&of("a", 3));
    assert_eq!(t, json!({"document_id": "a", "revision": null}));
    let fixed = shape(34945.45);
    let all = rated::with_rating(None, &t, rated::record(&t, fixed.clone(), "Rounded."));
    let state = listen::record(Some(&all), Some("a"));
    let (reply, text) = listen::check(&state, &of("a", 4), || plain(fixed.clone()));
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some("Rounded."));
    // A null revision never counts as the same token.
    let (_, text) = listen::check(&state, &t, || None);
    assert_eq!(text.as_deref(), Some(STALE));
}

/// The listener's record holds only what it needs (CamCraftLabs#384): the shown design, the
/// designs that have a rating (a failed one, stored as null, is none) and the shown rating's
/// revision, fingerprint and status; it reads back from its JSON text.
#[test]
fn the_listener_record_is_small_and_reads_back() {
    let mut all = Value::Null;
    for i in 0..rated::KEEP_DESIGNS {
        let t = of(&format!("design-{i:02}-0123456789abcdef"), 1);
        all = rated::with_rating(Some(&all), &t, rated::record(&t, shape(34944.0), RATED));
    }
    let failed = of("design-07-0123456789abcdef", 2);
    let all = rated::with_rating(Some(&all), &failed, Value::Null);
    let shown = "design-03-0123456789abcdef";
    let state = listen::record(Some(&all), Some(shown));
    assert_eq!(state.shown.as_deref(), Some(shown));
    assert_eq!(state.rated.len(), rated::KEEP_DESIGNS - 1);
    assert!(
        !state
            .rated
            .iter()
            .any(|r| r == "design-07-0123456789abcdef")
    );
    let c = state.current.as_ref().expect("the shown design's rating");
    assert_eq!(c.revision.as_deref(), Some("r:1"));
    assert_eq!(c.fingerprint, shape(34944.0));
    assert_eq!(c.status, RATED);
    let text = serde_json::to_string(&state).expect("json");
    assert_eq!(serde_json::from_str::<Listen>(&text).expect("read"), state);
    // Small next to the ratings it is made of: the listener parses only this.
    assert!(
        text.len() * 2 < all.to_string().len(),
        "{} bytes",
        text.len()
    );
    // The shown design with a failed rating has none.
    assert_eq!(
        listen::record(Some(&all), Some("design-07-0123456789abcdef")).current,
        None
    );
    assert_eq!(listen::record(None, None), Listen::default());
}

/// The stored record reads back as it was written; none is an empty record, and a record that
/// does not read says why (the listener logs it) instead of passing as "not rated" in silence
/// (review of CamCraftLabs#389).
#[test]
fn the_listener_record_reads_or_says_why() {
    let t = of("a", 1);
    let all = rated::with_rating(None, &t, rated::record(&t, shape(34944.0), RATED));
    let state = listen::record(Some(&all), Some("a"));
    let text = serde_json::to_string(&state).expect("json");
    assert_eq!(listen::read(Some(&text)), Ok(state));
    assert_eq!(listen::read(None), Ok(Listen::default()));
    for bad in ["", "not json", r#"{"rated": 3}"#] {
        let why = listen::read(Some(bad)).expect_err(bad);
        assert!(!why.is_empty(), "{bad}");
        let mut logged = Vec::new();
        let state = listen::read_or_log(Some(bad), |l| logged.push(l.to_string()));
        assert_eq!(state, Listen::default());
        assert_eq!(logged.len(), 1, "{bad}");
        assert!(
            logged[0].contains("does not read") && logged[0].contains(&why),
            "{logged:?}"
        );
    }
    // A record that reads, or none, logs nothing.
    let mut logged = 0;
    assert_eq!(
        listen::read_or_log(None, |_| logged += 1),
        Listen::default()
    );
    assert_eq!(
        listen::read_or_log(Some(&text), |_| logged += 1)
            .shown
            .as_deref(),
        Some("a")
    );
    assert_eq!(logged, 0);
}
