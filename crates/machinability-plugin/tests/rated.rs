//! Is the panel's rating current? (CamCraftLabs#310): a row click or a new design token never
//! makes a rating stale; a change of a body's volume, area or bounding box does. The same entries run
//! through SolidCraft headless in CI (sequence-tests/*.json).

use machinability_plugin::rated::{self, RATED, STALE};
use serde_json::{Value, json};

/// An `inspect.measure` reply of one body, as SolidCraft 0.60.2 gives it.
fn measure(volume: f64) -> Value {
    json!({"bodies": [{"name": "Plate", "volume_mm3": volume, "area_mm2": 22140.0,
        "bbox": {"min": [-60.0, -40.0, 0.0], "max": [60.0, 40.0, 4.0]}}],
        "total": {"volume_mm3": volume}})
}

fn token(n: u32) -> Value {
    json!({"document_id": "d", "revision": format!("r:{n}")})
}

#[test]
fn the_shape_is_each_body_rounded_so_the_same_design_gives_the_same_shape() {
    let a = rated::shape(&measure(34944.0)).unwrap();
    assert_eq!(a, rated::shape(&measure(34944.00000001)).unwrap());
    assert_ne!(a, rated::shape(&measure(34945.450708)).unwrap());
    assert_eq!(a[0]["name"], "Plate");
    assert_eq!(a[0]["volume"], "34944.0000");
    assert_eq!(a[0]["max"], json!(["60.0000", "40.0000", "4.0000"]));
    assert_eq!(rated::shape(&json!({"error": "no design"})), None);
}

#[test]
fn a_rating_is_current_only_for_the_same_shape() {
    let shape = rated::shape(&measure(34944.0));
    let record = rated::record(&token(1), shape.clone(), RATED);
    assert!(rated::is_current(&record, shape.as_ref()));
    let fixed = rated::shape(&measure(34945.45));
    assert!(!rated::is_current(&record, fixed.as_ref()));
    assert!(!rated::is_current(&record, None), "an unmeasured design");
    // A rating stored by plugin 0.1.0 (the token alone, or the after-fix marker) has no shape:
    // press Rate again once.
    assert!(!rated::is_current(&token(1), shape.as_ref()));
    let marker = json!({"after_fix": token(1), "status": "4 corner(s) rounded"});
    assert!(!rated::is_current(&marker, shape.as_ref()));
}

/// The owner's report: Rate, click a row, the token moves on (the row click and the rating are
/// edit calls), and the panel must not call the rating stale.
#[test]
fn a_new_token_with_the_same_shape_is_not_stale() {
    let shape = rated::shape(&measure(34944.0));
    let record = rated::record(&token(1), shape.clone(), RATED);
    // Same token: fresh, and the shape is not even measured.
    let (reply, text) = rated::freshness(&record, &token(1), || panic!("measured"));
    assert_eq!(reply, json!({"rated": true, "stale": false}));
    assert_eq!(text, None);
    // New token, same shape (row click, rate, undo and redo): fresh, its own status back.
    let (reply, text) = rated::freshness(&record, &token(2), || shape.clone());
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some(RATED));
}

#[test]
fn a_change_of_geometry_is_stale() {
    let record = rated::record(&token(1), rated::shape(&measure(34944.0)), RATED);
    let (reply, text) = rated::freshness(&record, &token(2), || rated::shape(&measure(34945.45)));
    assert_eq!(reply["stale"], true);
    assert_eq!(text.as_deref(), Some(STALE));
    // A design SolidCraft cannot measure is not taken for the rated one.
    let (reply, _) = rated::freshness(&record, &token(2), || None);
    assert_eq!(reply["stale"], true);
}

/// After a fix the panel shows the fixed design's rating and the fix's status, stored with the
/// fixed shape and no token: the commit's new token is the same shape, so it stays fresh and the
/// status stays; an Undo goes back to the shape before, which is stale.
#[test]
fn after_a_fix_the_rating_is_the_fixed_design() {
    let fixed = rated::shape(&measure(34945.45));
    let status =
        "1 corner(s) rounded with R1.3: 1 finding(s) gone, 72 left, 0 new. Undo takes it back.";
    let record = rated::record(&Value::Null, fixed.clone(), status);
    let (reply, text) = rated::freshness(&record, &token(3), || fixed.clone());
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some(status));
    let (reply, text) = rated::freshness(&record, &token(4), || rated::shape(&measure(34944.0)));
    assert_eq!(reply["stale"], true);
    assert_eq!(text.as_deref(), Some(STALE));
    // A null token never matches a null stored token.
    let (_, text) = rated::freshness(&record, &Value::Null, || fixed.clone());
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
    assert_eq!(r["status"], rated::STALE_ROW);
    assert!(rated::STALE_ROW.contains("press Rate again"));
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
    let a_shape = rated::shape(&measure(34944.0));
    let b_shape = rated::shape(&measure(1000.0));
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

/// The designs a new rating pushes out are named, so that their panel files are emptied; a
/// rating of a kept design drops none.
#[test]
fn the_dropped_designs_are_named_for_their_panel_files() {
    let mut all = Value::Null;
    for i in 0..rated::KEEP_DESIGNS {
        let t = of(&format!("d{i}"), 1);
        let next = rated::with_rating(Some(&all), &t, rated::record(&t, None, RATED));
        assert!(rated::dropped(Some(&all), &next).is_empty());
        all = next;
    }
    let again = of("d3", 2);
    let next = rated::with_rating(Some(&all), &again, rated::record(&again, None, RATED));
    assert!(rated::dropped(Some(&all), &next).is_empty(), "d3 kept");
    let t = of("new", 1);
    let after = rated::with_rating(Some(&next), &t, rated::record(&t, None, RATED));
    assert_eq!(rated::dropped(Some(&next), &after), ["d0"]);
    assert!(rated::dropped(None, &after).is_empty());
}

/// Switching to a design with no rating, or to another design than the panel shows, says so in
/// a whole sentence; the panel's own design is checked as before.
#[test]
fn another_design_says_so_in_a_sentence() {
    let shape = rated::shape(&measure(34944.0));
    let all = rated::with_rating(
        None,
        &of("a", 1),
        rated::record(&of("a", 1), shape.clone(), RATED),
    );
    let (reply, text) = rated::freshness_of(Some(&all), None, &of("new", 1), || None);
    assert_eq!(reply, json!({"rated": false, "state": "not_rated"}));
    assert_eq!(text.as_deref(), Some(rated::NOT_RATED_YET));
    let (reply, text) = rated::freshness_of(Some(&all), Some("a"), &of("b", 1), || None);
    assert_eq!(reply, json!({"rated": false, "state": "other_design"}));
    assert_eq!(text.as_deref(), Some(rated::OTHER_DESIGN));
    let (reply, text) = rated::freshness_of(Some(&all), Some("a"), &of("a", 1), || None);
    assert_eq!(reply, json!({"rated": true, "stale": false}));
    assert_eq!(text, None);
    let (reply, _) = rated::freshness_of(Some(&all), Some("a"), &of("a", 2), || shape.clone());
    assert_eq!(reply["stale"], false);
    // No design at all: nothing to say.
    let (reply, text) = rated::freshness_of(Some(&all), Some("a"), &Value::Null, || None);
    assert_eq!(reply, json!({"rated": false}));
    assert_eq!(text, None);
    for t in [rated::NOT_RATED_YET, rated::OTHER_DESIGN] {
        assert!(t.ends_with('.') && t.contains("press Rate again"), "{t}");
    }
}

/// A fix stores its rating under the design only (no revision): the commit's token is new, so
/// the shape decides.
#[test]
fn a_fix_rating_is_stored_by_design_only() {
    let t = rated::design_only(&of("a", 3));
    assert_eq!(t, json!({"document_id": "a", "revision": null}));
    let fixed = rated::shape(&measure(34945.45));
    let all = rated::with_rating(None, &t, rated::record(&t, fixed.clone(), "Rounded."));
    let (reply, text) = rated::freshness_of(Some(&all), Some("a"), &of("a", 4), || fixed.clone());
    assert_eq!(reply["stale"], false);
    assert_eq!(text.as_deref(), Some("Rounded."));
    // A null revision never counts as the same token.
    let (_, text) = rated::freshness_of(Some(&all), Some("a"), &t, || None);
    assert_eq!(text.as_deref(), Some(STALE));
}
