//! Tapped holes in the plugin (CamCraftLabs#616): the confirmation kept in the design document,
//! the panel's sentence of the proposals, and the threads that face names give.

use machinability::tapped::{FROM_FEATURE, FROM_GEOMETRY, TapHole, Tapped};
use machinability::{Analysis, Settings, analyze_file};
use machinability_plugin::manifest::{PART_BUTTONS, TOP_BUTTONS, WORKSPACES, entry_text};
use machinability_plugin::tapped::{
    Change, KEY, apply, change, proposed, proposed_for, proposed_record, sentence, stored,
    thread_in_name, unchanged,
};
use serde_json::json;

fn clean() -> Analysis {
    let path = format!(
        "{}/../../data/machinability/parts/clean.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    analyze_file(&path, &Settings::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn group(thread: &str, from: &str, confirmed: bool, n: usize, text: &str) -> Tapped {
    let hole = TapHole {
        faces: vec![1],
        at: [0.0; 3],
        diameter: 4.2,
        depth: 12.0,
        blind: true,
        thread_depth: 10.0,
        plug: Some(8.0),
        bottoming: Some(10.0),
    };
    Tapped {
        thread: thread.into(),
        from: from.into(),
        confirmed,
        holes: vec![hole; n],
        text: text.into(),
    }
}

#[test]
fn a_click_keeps_every_proposal_in_the_design_beside_its_other_data() {
    let panel = json!({"panel": "machinability", "event": "press"});
    assert_eq!(change(&panel), Ok(Change::Proposed));
    assert_eq!(change(&json!({})), Ok(Change::Proposed));
    let doc = json!({"requirement": "score>=70", "intent": {"material": "steel-1018"}});
    let proposals = vec!["M5 x 0.8".to_string(), "1/4-20".to_string()];
    let (now, write) = apply(&doc, &Change::Proposed, &proposals).expect("apply");
    assert_eq!(now, proposals);
    let written = write.expect("a new document");
    assert_eq!(written[KEY], json!(["M5 x 0.8", "1/4-20"]));
    assert_eq!(written["requirement"], "score>=70");
    assert_eq!(written["intent"]["material"], "steel-1018");
    // The same click again changes nothing: no second undo step.
    let (again, none) = apply(&written, &Change::Proposed, &proposals).expect("apply");
    assert_eq!((again, none), (proposals.clone(), None));
    // Nothing proposed: nothing to store, and the panel says so.
    let (empty, none) = apply(&doc, &Change::Proposed, &[]).expect("apply");
    assert!(empty.is_empty() && none.is_none());
    assert_eq!(
        unchanged(&Change::Proposed, false),
        "No tap drill hole to confirm: the rating shown proposes no thread. Press Check part first."
    );
    // Right after a check there is nothing to press first (CamCraftLabs#1498).
    let checked = unchanged(&Change::Proposed, true);
    assert!(!checked.contains("Check part"), "{checked}");
    assert!(!checked.is_empty());
}

#[test]
fn a_script_names_threads_or_takes_them_out() {
    let doc = json!({KEY: ["M5 x 0.8"]});
    assert_eq!(stored(&doc), Ok(vec!["M5 x 0.8".to_string()]));
    let add = change(&json!({"thread": "M5x0.8, 1/4-20 UNC"})).expect("change");
    let (now, write) = apply(&doc, &add, &[]).expect("apply");
    // M5x0.8 is the stored M5 x 0.8; 1/4-20 UNC is new.
    assert_eq!(now, ["M5 x 0.8", "1/4-20 UNC"]);
    assert!(write.is_some());
    let remove = change(&json!({"remove": "m5 x 0.8"})).expect("change");
    let (now, write) = apply(&doc, &remove, &[]).expect("apply");
    assert!(now.is_empty());
    // The last one out takes the key out of the document.
    assert_eq!(write, Some(json!({})));
    let all = change(&json!({"remove": "ALL"})).expect("change");
    assert_eq!(all, Change::RemoveAll);
    assert!(change(&json!({"thread": "hello"})).is_err());
    assert!(change(&json!({"thread": "M5", "remove": "M6"})).is_err());
    assert!(change(&json!({"thread": 5})).is_err());
    // A stored value that does not read says how to clear it.
    let bad = stored(&json!({KEY: "M5"})).expect_err("not a list");
    assert!(bad.contains("remove \"all\""), "{bad}");
}

#[test]
fn the_panel_lists_the_proposals_by_thread_and_asks_for_the_click() {
    let mut a = clean();
    assert_eq!(sentence(&a), None);
    a.tapped = vec![
        group(
            "M5 x 0.8",
            FROM_GEOMETRY,
            false,
            3,
            "looks like a tap drill for M5 x 0.8 (3 holes)",
        ),
        group(
            "1/4-20",
            FROM_FEATURE,
            true,
            1,
            "1/4-20 (1 hole): named by the hole feature, checked as a thread",
        ),
    ];
    assert_eq!(proposed(&a), ["M5 x 0.8"]);
    let text = sentence(&a).expect("a sentence");
    assert!(
        text.starts_with("Tapped holes: looks like a tap drill for M5 x 0.8 (3 holes); 1/4-20")
            && text.ends_with("Confirm threads checks them as tapped holes."),
        "{text}"
    );
    // Once every proposal is confirmed, the panel no longer asks.
    a.tapped[0].confirmed = true;
    assert!(proposed(&a).is_empty());
    assert!(
        !sentence(&a)
            .expect("a sentence")
            .contains("Confirm threads")
    );
}

#[test]
fn a_click_confirms_only_the_proposals_of_the_design_it_shows() {
    let mut a = clean();
    a.tapped = vec![group("M5 x 0.8", FROM_GEOMETRY, false, 1, "")];
    let record = proposed_record(Some("d1"), &a);
    assert_eq!(proposed_for(Some(&record), Some("d1")), ["M5 x 0.8"]);
    assert!(proposed_for(Some(&record), Some("d2")).is_empty());
    assert!(proposed_for(Some(&record), None).is_empty());
    assert!(proposed_for(None, Some("d1")).is_empty());
}

/// A fix rates the design again and keeps its proposals in place of the old rating's (the fix
/// paths call `keep` after their new rating), so a click after the fix confirms the new list.
#[test]
fn after_a_fix_a_click_confirms_the_fixed_designs_proposals() {
    let mut before = clean();
    before.tapped = vec![group("M5 x 0.8", FROM_GEOMETRY, false, 1, "")];
    // "Larger common drill" made a second hole the tap drill of M6 x 1: the fix's new rating.
    let mut after = clean();
    after.tapped = vec![
        group("M5 x 0.8", FROM_GEOMETRY, false, 1, ""),
        group("M6 x 1", FROM_GEOMETRY, false, 1, ""),
    ];
    let store = proposed_record(Some("d1"), &after);
    let proposals = proposed_for(Some(&store), Some("d1"));
    assert_eq!(proposals, ["M5 x 0.8", "M6 x 1"]);
    let (now, write) = apply(&json!({}), &Change::Proposed, &proposals).expect("apply");
    assert_eq!(now, ["M5 x 0.8", "M6 x 1"]);
    assert_eq!(write.expect("stored")[KEY], json!(["M5 x 0.8", "M6 x 1"]));
    // The record of the old rating would have confirmed only M5 x 0.8.
    let old = proposed_record(Some("d1"), &before);
    assert_eq!(proposed_for(Some(&old), Some("d1")), ["M5 x 0.8"]);
}

/// The buttons for the whole part, in order: Check part and Settings always at the top, the others
/// first in the tab All (CamCraftLabs#1386). **Confirm threads** (#616), which keeps the rating's
/// tap drill proposals in the design, is in the ribbon of the workspace.
#[test]
fn confirm_threads_is_in_the_ribbon_and_not_in_the_panel() {
    let top: Vec<&str> = TOP_BUTTONS.iter().map(|(e, _)| *e).collect();
    assert_eq!(top, ["rate", "settings"]);
    let part: Vec<&str> = PART_BUTTONS.iter().map(|(e, _)| *e).collect();
    assert_eq!(part, ["fix-all", "show-all"]);
    let mut ribbon = WORKSPACES[0].groups.iter().flat_map(|(_, e)| *e);
    assert!(ribbon.any(|e| *e == "tap-confirm"));
    assert_eq!(
        entry_text("tap-confirm").map(|(t, _)| t),
        Some("Confirm threads")
    );
}

#[test]
fn a_face_name_that_reads_as_a_thread_names_the_holes_thread() {
    assert_eq!(thread_in_name("M5x0.8").as_deref(), Some("M5x0.8"));
    assert_eq!(
        thread_in_name("Tapped hole 1/4-20 UNC").as_deref(),
        Some("1/4-20 UNC")
    );
    assert_eq!(thread_in_name("Hole M6x1").as_deref(), Some("M6x1"));
    // Ordinary names and a non-standard thread are no thread.
    for name in ["Face 12", "Cut-Extrude1", "Hole-3", "Bore", "M6x0.8"] {
        assert_eq!(thread_in_name(name), None, "{name}");
    }
}
