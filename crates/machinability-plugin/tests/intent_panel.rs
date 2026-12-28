//! The machining intent in the panel (CamCraftLabs#396): the row under the score that says what
//! a rating used, the design's intent or the plugin settings; the **Edit intent** button and the
//! ribbon's **Intent**, which open the `set-intent` dialog filled with the design's intent; and
//! the web page's list of machines, which must be the plugin's. The same runs through SolidCraft
//! headless in CI (sequence-tests/intent-in-design.json, package-tests/intent-edit-headless.json).

use machinability_plugin::intent::{
    self, EDIT_ENTRY, Intent, KEY, MACHINES, SET_ENTRY, apply_change, change, dialog, edit_values,
    stored,
};
use machinability_plugin::list;
use machinability_plugin::manifest::{RIBBON_LABELS, WORKSPACES, entry_text, manifest};
use machinability_plugin::report::Cell;
use machinability_plugin::text::t;
use machinability_plugin::{Rated, rate};

const NONE: &str =
    "No intent in the design: rated with the plugin settings (Machinability > Edit intent).";
use serde_json::{Value, json};

fn step(part: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The titanium intent of the CI sequence: every field but the stock.
fn hard() -> Intent {
    Intent {
        material: Some("titanium-6al4v".into()),
        machine: Some("3axis".into()),
        finish_ra: Some(0.8),
        tool_min_diameter: Some(12.0),
        stock: None,
        hardened: None,
        square_fit: None,
    }
}

/// `clean` rated as the plugin does: the requirement first, then the intent's row.
fn rated(design: Option<&Intent>, requirement: Option<&str>) -> Rated {
    let (s, used) = intent::settings(&json!({}), design).expect("settings");
    let mut r = rate(&step("clean"), &s, &["Body1".into()], &[]).expect("rate");
    machinability_plugin::requirement::add(&mut r, requirement);
    intent::add(&mut r, used, design);
    r
}

/// The list of the tab All, its rows put together again; none is wider than the panel.
fn shown(r: &Rated) -> String {
    let saved = list::Saved::new(r.model.clone(), "");
    let rows = machinability_plugin::overview::rows(&saved);
    let texts = rows.into_iter().filter_map(|(path, cell)| match cell {
        Cell::Text(t) if path.ends_with("/text") => Some(t),
        _ => None,
    });
    let texts: Vec<String> = texts.collect();
    let fits = |t: &String| t.chars().count() <= machinability_plugin::panel::WIDTH;
    assert!(texts.iter().all(fits), "{texts:#?}");
    texts.join(" ")
}

#[test]
fn the_panel_shows_the_intent_under_the_score_above_the_requirement() {
    let r = rated(Some(&hard()), Some("score>=70"));
    let rating = &r.model.rating;
    assert!(rating[0].starts_with("Failed. Score"), "{rating:?}");
    let joined = rating[1..].join(" ");
    assert!(
        joined.starts_with("Rated with the design's intent: titanium-6al4v"),
        "{joined}"
    );
    let at_intent = joined.find("design's intent").expect("intent");
    let at_req = joined.find("Requirement failed").expect("requirement");
    assert!(at_intent < at_req, "{joined}");
    // The panel's cells carry it too (what a click draws again).
    let shown = shown(&r);
    assert!(shown.contains("Rated with the design's intent"), "{shown}");
}

/// Every field of a full intent is in the panel's rows, for every machine (review of
/// CamCraftLabs#414: two rows cut off the finish, the smallest tool and the stock).
#[test]
fn the_panel_shows_every_field_of_a_full_intent() {
    for (id, title) in MACHINES {
        let title = t(title);
        let i = Intent {
            machine: Some(id.into()),
            stock: Some([90.0, 50.0, 25.0]),
            ..hard()
        };
        let r = rated(Some(&i), Some("score>=70"));
        let rows = &r.model.rating[1..];
        let want = format!(
            "Rated with the design's intent: titanium-6al4v, {title}, finish Ra 0.8 µm, smallest tool 12 mm, stock 90 x 50 x 25 mm. Requirement "
        );
        let joined = rows.join(" ");
        assert!(joined.starts_with(&want), "{id}: {joined}");
        // The list has all of it.
        let shown = shown(&r);
        for row in rows {
            assert!(shown.contains(row), "{id}: {row}: {shown}");
        }
    }
}

/// The guide names the runs the Log tab lists: the ones `runlog::logged` records. `set-intent`
/// is not one of them (review of CamCraftLabs#414).
#[test]
fn the_guide_names_the_runs_the_log_tab_lists() {
    use machinability_plugin::runlog::logged;
    for entry in ["rate", "fix", "fix-row", "fix-all", "fix-finding"] {
        assert!(logged(entry), "{entry}");
    }
    for entry in [SET_ENTRY, KEY, EDIT_ENTRY, "show", "settings", "changed"] {
        assert!(!logged(entry), "{entry}");
    }
    let guide = std::fs::read_to_string(format!(
        "{}/../../docs/machinability-plugin.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("guide");
    assert!(
        guide.contains(
            "**Log** tab lists the last 50 runs of **Check part**, the fixes and their buttons, newest first"
        ),
        "the guide's Log section"
    );
}

#[test]
fn without_an_intent_the_panel_says_the_plugin_settings_were_used() {
    let r = rated(None, None);
    let joined = r.model.rating[1..].join(" ");
    assert!(joined.starts_with(NONE), "{joined}");
    assert!(NONE.contains("Edit intent"));
}

/// **Edit intent** opens `set-intent` with the design's intent; OK without a change writes
/// nothing, so it adds no undo step.
#[test]
fn edit_intent_opens_set_intent_with_the_design_intent() {
    let i = Intent {
        stock: Some([90.0, 50.0, 25.0]),
        ..hard()
    };
    let doc = json!({"requirement": "score>=70", KEY: i.to_json()});
    let v = edit_values(&doc, &json!({"material": "brass-c360"}));
    assert_eq!(
        v,
        json!({"material": "titanium-6al4v", "machine": "3axis", "finish_ra": 0.8,
               "tool_min_diameter": 12.0, "stock_x": 90.0, "stock_y": 50.0, "stock_z": 25.0,
               "hardened": "", "square_fit": "", "remove": ""})
    );
    let (now, write) = apply_change(&doc, &change(&v).expect("change")).expect("apply");
    assert_eq!(now, Some(i));
    assert_eq!(write, None);
    // A field the design leaves out opens empty (keep).
    let part = Intent {
        material: Some("steel-1018".into()),
        ..Default::default()
    };
    let v = dialog(Some(&part), &json!({}));
    assert_eq!(
        (&v["machine"], &v["tool_min_diameter"], &v["stock_x"]),
        (&json!(""), &json!(0.0), &json!(0.0))
    );
}

/// A design without an intent: the saved settings are the first intent, so OK without a change
/// rates as before.
#[test]
fn edit_intent_starts_from_the_plugin_settings() {
    let saved = json!({"material": "steel-1018", "directions": "3+2", "tool_min_radius": 2.5,
                       "stock": "given", "stock_x": 80, "stock_y": 40, "stock_z": 20,
                       "hardened": true});
    let v = edit_values(&json!({"requirement": "score>=70"}), &saved);
    assert_eq!(v["material"], "steel-1018");
    assert_eq!(v["machine"], "3+2");
    assert_eq!(v["tool_min_diameter"], 5.0);
    assert_eq!(v["hardened"], "yes");
    let (now, _) = apply_change(&Value::Null, &change(&v).expect("change")).expect("apply");
    let before = intent::settings(&saved, None).expect("settings").0;
    let after = intent::settings(&saved, now.as_ref()).expect("with").0;
    assert_eq!(
        (
            &after.material,
            &after.directions,
            after.finish_ra,
            after.tool_min_radius,
            after.stock
        ),
        (
            &before.material,
            &before.directions,
            before.finish_ra,
            before.tool_min_radius,
            before.stock
        )
    );
    assert!(after.hardened && before.hardened);
    // No tool directions saved: the top only, as a rating reads them.
    assert_eq!(edit_values(&Value::Null, &json!({}))["machine"], "3axis");
    // Directions that are no intent machine stay the settings': the dialog leaves them empty.
    let other = edit_values(&Value::Null, &json!({"directions": "4axis-a-reclamp"}));
    assert_eq!(other["machine"], "");
}

#[test]
fn edit_intent_on_an_intent_that_does_not_read_offers_to_remove_it() {
    let doc = json!({KEY: {"machine": "lathe"}});
    assert!(stored(&doc).is_err());
    let v = edit_values(&doc, &json!({}));
    assert_eq!(v["remove"], "all");
    assert_eq!(v["material"], "");
    let (now, write) = apply_change(&doc, &change(&v).expect("change")).expect("apply");
    assert_eq!(now, None);
    assert_eq!(write, Some(json!({})));
}

/// `intent-edit` only opens a dialog: from the Inspect tab (**Intent**) and the workspace's
/// ribbon (**Edit intent**). The dialog it opens is `set-intent`'s.
#[test]
fn the_manifest_has_the_edit_button_and_its_entry() {
    let m = manifest("1.2.3").expect("manifest");
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let entry = |n: &str| entries.iter().find(|e| e["name"] == n).cloned();
    let edit = entry(EDIT_ENTRY).expect("intent-edit");
    assert_eq!(edit["effect"], "read");
    assert_eq!(
        edit["slots"],
        json!([{"kind": "ribbon", "name": "Inspect", "label": "Intent"}])
    );
    assert!(entry(SET_ENTRY).is_some());
    assert!(
        RIBBON_LABELS
            .iter()
            .any(|(e, label)| (*e, t(label)) == (EDIT_ENTRY, "Intent"))
    );
    let mut workspace = WORKSPACES[0].groups.iter().flat_map(|(_, e)| *e);
    assert!(workspace.any(|e| *e == EDIT_ENTRY));
    assert_eq!(entry_text(EDIT_ENTRY).map(|(t, _)| t), Some("Edit intent"));
    // Every field the dialog is opened with is a field of set-intent's closed schema.
    let props = &entry(SET_ENTRY).expect("set-intent")["input_schema"]["properties"];
    let v = dialog(Some(&hard()), &json!({}));
    for k in v.as_object().expect("values").keys() {
        assert!(props.get(k).is_some(), "{k}");
    }
    assert_eq!(m["runtime"]["data_format"], 1);
}

/// The web page reads the same intent from a dropped design (web/intent.js), with the same
/// machines and fields.
#[test]
fn the_web_page_reads_the_plugins_machines_and_fields() {
    let page = std::fs::read_to_string(format!(
        "{}/../machinability-web/web/intent.js",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("web/intent.js");
    for (id, _) in MACHINES {
        assert!(page.contains(&format!("\"{id}\":")), "{id}");
    }
    for f in intent::FIELDS {
        assert!(page.contains(f), "{f}");
    }
    assert!(page.contains("plugins/machinability/data.json"));
}
