//! The "restart SolidCraft to finish the update" note (CamCraftLabs#462): when it shows, and that
//! it fits the panel's status rows.

use machinability_plugin::panel::{self, STATUS_ROWS, WIDTH};
use machinability_plugin::text::t;
use machinability_plugin::update::next;
use serde_json::{Value, json};

fn token(design: &str, revision: u32) -> Value {
    json!({"document_id": design, "revision": format!("r:{revision}")})
}

#[test]
fn a_first_install_is_not_an_update() {
    let (record, due) = next(None, false, "0.2.3", &token("d", 1));
    assert!(!due);
    assert_eq!(record, json!({"version": "0.2.3", "token": null}));
    // Its next run, when the plugin has stored data of its own, is not one either.
    assert!(!next(Some(&record), true, "0.2.3", &token("d", 1)).1);
}

#[test]
fn after_an_update_the_note_stays_until_the_design_token_changes() {
    // 0.2.2 and older kept their ratings and settings but no version.
    let (record, due) = next(None, true, "0.2.3", &token("d", 1));
    assert!(due);
    // Rate again on the unchanged design starts no listener: the banner and the note stay.
    let (again, due) = next(Some(&record), true, "0.2.3", &token("d", 1));
    assert!(due);
    assert_eq!(again, record);
    // An edit starts the listener, which clears the banner: no note, and none after an undo.
    let (edited, due) = next(Some(&again), true, "0.2.3", &token("d", 2));
    assert!(!due);
    assert!(!next(Some(&edited), true, "0.2.3", &token("d", 1)).1);
}

#[test]
fn a_restart_ends_the_note() {
    let (record, _) = next(None, true, "0.2.3", &token("before-restart", 1));
    // SolidCraft gives every opened design a new id.
    assert!(!next(Some(&record), true, "0.2.3", &token("after-restart", 1)).1);
}

#[test]
fn a_later_update_is_one_too() {
    let (record, _) = next(None, false, "0.2.3", &token("d", 1));
    assert!(next(Some(&record), true, "0.2.4", &token("d", 1)).1);
    // Also when the update only follows a run that stored nothing else.
    assert!(next(Some(&record), false, "0.2.4", &token("d", 1)).1);
}

#[test]
fn without_an_open_design_there_is_no_note() {
    for none in [Value::Null, json!({}), json!({"document_id": ""})] {
        let (record, due) = next(None, true, "0.2.3", &none);
        assert!(!due);
        assert!(!next(Some(&record), true, "0.2.3", &none).1);
    }
}

#[test]
fn the_note_says_what_to_do_and_fits_the_status_rows() {
    let note = t("status.updated");
    assert!(note.contains("restart SolidCraft to finish the update"));
    let rows = panel::rows_of(note, STATUS_ROWS);
    assert_eq!(rows.join(" "), note, "cut: {rows:?}");
    assert!(rows.iter().all(|r| r.chars().count() <= WIDTH));
    // The panel shows about three rows without scrolling, the score first: what to do is in the
    // first status row.
    assert_eq!(rows[0], "Plugin updated: restart SolidCraft to finish");
}
