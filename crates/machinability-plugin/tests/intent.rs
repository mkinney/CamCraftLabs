//! The design's machining intent (CamCraftLabs#395): what `set-intent` takes and refuses, what
//! it stores (and when it stores nothing, so no undo step), what `intent` reads back, and that
//! both replies fit docs/schemas/machinability-plugin/intent.schema.json. The same entries run
//! through SolidCraft headless in CI (package-tests/, sequence-tests/intent-in-design.json).

mod schema_check;

use machinability_plugin::intent::{
    self, Intent, KEY, apply_change, change, read_reply, set_reply, stored,
};
use serde_json::{Value, json};

fn set(document: &Value, params: Value) -> Result<(Option<Intent>, Option<Value>), String> {
    apply_change(document, &change(&params)?)
}

fn full() -> Value {
    json!({"material": " aluminum-7075 ", "machine": "3+2", "finish_ra": 1.6,
           "tool_min_diameter": 6, "stock_x": 100, "stock_y": 50, "stock_z": 20})
}

#[test]
fn set_intent_stores_every_field_beside_the_requirement() {
    let doc = json!({"requirement": "score>=70"});
    let (now, write) = set(&doc, full()).expect("set");
    let write = write.expect("a new intent is written");
    // The requirement stays; the material is stored by its id.
    assert_eq!(write["requirement"], "score>=70");
    assert_eq!(
        write[KEY],
        json!({"material": "aluminum-7075", "machine": "3+2", "finish_ra": 1.6,
               "tool_min_diameter": 6.0, "stock": [100.0, 50.0, 20.0]})
    );
    assert_eq!(stored(&write).expect("reads"), now);
    let reply = set_reply(now.as_ref(), true);
    schema_check::check("intent.schema.json", &reply);
    schema_check::check("intent.schema.json", &read_reply(&write));
    assert_eq!(read_reply(&write)[KEY], write[KEY]);
}

#[test]
fn the_same_intent_again_writes_nothing() {
    let (_, write) = set(&Value::Null, full()).expect("set");
    let doc = write.expect("written");
    let (now, again) = set(&doc, full()).expect("again");
    assert!(again.is_none(), "an unchanged intent adds no undo step");
    assert_eq!(now, stored(&doc).expect("reads"));
    // Nothing given keeps it too, and the dialog's defaults (empty text, 0) are nothing.
    let dialog = json!({"material": "", "machine": "", "finish_ra": 0, "tool_min_diameter": 0,
                        "stock_x": 0, "stock_y": 0, "stock_z": 0, "remove": ""});
    assert!(set(&doc, dialog).expect("dialog").1.is_none());
    assert!(set(&doc, json!({})).expect("empty").1.is_none());
    // A stored value read back as a float equals the one given as an integer.
    let floats = json!({KEY: {"tool_min_diameter": 6.0}});
    assert!(
        set(&floats, json!({"tool_min_diameter": 6}))
            .expect("same")
            .1
            .is_none()
    );
}

#[test]
fn a_field_given_changes_only_that_field() {
    let (_, doc) = set(&Value::Null, full()).expect("set");
    let doc = doc.expect("written");
    let (now, write) = set(&doc, json!({"material": "stainless-304"})).expect("material");
    let now = now.expect("intent");
    assert_eq!(now.material.as_deref(), Some("stainless-304"));
    assert_eq!(now.machine.as_deref(), Some("3+2"));
    assert_eq!(now.stock, Some([100.0, 50.0, 20.0]));
    assert!(write.is_some());
}

#[test]
fn remove_takes_fields_out_and_all_removes_the_key() {
    let (_, doc) = set(&json!({"requirement": "setups<=2"}), full()).expect("set");
    let doc = doc.expect("written");
    let (now, write) = set(&doc, json!({"remove": "finish_ra, stock"})).expect("remove");
    let now = now.expect("intent");
    assert_eq!(now.finish_ra, None);
    assert_eq!(now.stock, None);
    assert_eq!(now.material.as_deref(), Some("aluminum-7075"));
    assert!(write.is_some());
    let (now, write) = set(&doc, json!({"remove": "ALL"})).expect("all");
    assert_eq!(now, None);
    let write = write.expect("written");
    assert!(write.get(KEY).is_none());
    assert_eq!(write["requirement"], "setups<=2");
    assert_eq!(read_reply(&write), json!({KEY: null}));
    // Nothing to remove: nothing written.
    assert!(
        set(&write, json!({"remove": "all"}))
            .expect("again")
            .1
            .is_none()
    );
}

#[test]
fn every_bad_value_is_refused_before_anything_is_stored() {
    let cases = [
        (json!({"material": "unobtainium"}), "material"),
        (
            json!({"machine": "5axis"}),
            "machine: `5axis` is not one of 3axis, 6, 3+2, 4axis, 4axis-b",
        ),
        (json!({"finish_ra": 0.001}), "finish_ra"),
        (json!({"finish_ra": 100}), "finish_ra"),
        (json!({"finish_ra": -1}), "finish_ra"),
        (json!({"tool_min_diameter": -2}), "tool_min_diameter"),
        (json!({"tool_min_diameter": 250}), "tool_min_diameter"),
        (
            json!({"stock_x": 10, "stock_y": 10}),
            "stock: give stock_x, stock_y and stock_z together",
        ),
        (
            json!({"stock_x": 10, "stock_y": 10, "stock_z": -1}),
            "stock",
        ),
        (
            json!({"remove": "colour"}),
            "remove: `colour` is not an intent field",
        ),
        (
            json!({"material": "stainless-304", "remove": "material"}),
            "material: given and removed",
        ),
        (json!({"material": 7}), "material: give text"),
        (json!({"finish_ra": "fine"}), "finish_ra: give a number"),
    ];
    for (params, want) in cases {
        let e = change(&params).expect_err(&params.to_string());
        assert!(e.starts_with(want), "{params}: {e}");
    }
}

#[test]
fn a_stored_intent_that_does_not_read_is_named_and_can_be_removed() {
    let doc = json!({KEY: {"material": "unobtainium", "colour": "red"}});
    let e = stored(&doc).expect_err("does not read");
    assert!(e.contains("set it again with set-intent"), "{e}");
    let reply = read_reply(&doc);
    assert_eq!(reply[KEY], doc[KEY]);
    assert!(
        reply["error"]
            .as_str()
            .is_some_and(|t| t.contains("does not read"))
    );
    // Changing one field cannot keep the rest; removing all can.
    assert!(set(&doc, json!({"machine": "6"})).is_err());
    let (now, write) = set(&doc, json!({"remove": "all"})).expect("remove all");
    assert_eq!(now, None);
    assert_eq!(write, Some(json!({})));
}

#[test]
fn an_empty_intent_object_is_no_intent() {
    assert_eq!(stored(&json!({KEY: {}})).expect("reads"), None);
    assert_eq!(stored(&Value::Null).expect("reads"), None);
    assert_eq!(read_reply(&Value::Null), json!({KEY: null}));
    schema_check::check("intent.schema.json", &read_reply(&Value::Null));
    schema_check::check("intent.schema.json", &set_reply(None, false));
}

#[test]
fn the_intent_sets_the_rating_settings_over_the_plugins() {
    let i = Intent {
        material: Some("titanium-6al4v".into()),
        machine: Some("4axis".into()),
        finish_ra: Some(0.8),
        tool_min_diameter: Some(4.0),
        stock: Some([60.0, 40.0, 30.0]),
        hardened: Some(true),
        square_fit: Some(true),
    };
    let values = json!({"material": "stainless-304", "directions": "6", "tool_min_radius": 1});
    let (s, used) = intent::settings(&values, Some(&i)).expect("settings");
    assert_eq!(s.material, "titanium-6al4v");
    assert_eq!(
        s.directions,
        machinability::settings::parse_directions("4axis").expect("4axis")
    );
    assert_eq!(s.finish_ra, 0.8);
    assert_eq!(s.tool_min_radius, 2.0);
    assert_eq!(s.stock, Some([60.0, 40.0, 30.0]));
    assert!(s.hardened);
    assert_eq!(used["hardened"], true);
    assert_eq!(s.square_fit, Some(true));
    assert_eq!(used["square_fit"], true);
    for f in intent::FIELDS {
        assert_eq!(used["from"][f], "design", "{f}");
    }
    assert_eq!(used["design"], i.to_json());
    // A bad plugin setting is still refused, with its field.
    let e = intent::settings(&json!({"tool_min_radius": -1}), Some(&i)).expect_err("bad");
    assert!(e.starts_with("tool_min_radius"), "{e}");
}

#[test]
fn the_panel_sentence_names_each_field_the_design_sets() {
    let i = Intent {
        material: Some("aluminum-6061".into()),
        machine: Some("3+2".into()),
        finish_ra: Some(1.6),
        tool_min_diameter: Some(6.0),
        stock: Some([100.0, 50.0, 20.0]),
        hardened: Some(false),
        square_fit: Some(true),
    };
    assert_eq!(
        intent::line(&i),
        "Rated with the design's intent: aluminum-6061, 3+2: the six sides and the 45 degree directions, finish Ra 1.6 µm, smallest tool 6 mm, stock 100 x 50 x 20 mm, not hardened, something square goes into its pockets."
    );
    let hard = Intent {
        material: Some("tool-steel-o1".into()),
        hardened: Some(true),
        ..Default::default()
    };
    assert_eq!(
        intent::line(&hard),
        "Rated with the design's intent: tool-steel-o1, hardened after machining."
    );
    let only = Intent {
        tool_min_diameter: Some(2.5),
        ..Default::default()
    };
    assert_eq!(
        intent::line(&only),
        "Rated with the design's intent: smallest tool 2.5 mm."
    );
}

#[test]
fn every_machine_is_a_direction_choice_of_the_shared_library() {
    for (id, _) in intent::MACHINES {
        machinability::settings::parse_directions(id).expect(id);
        let c = change(&json!({"machine": id.to_uppercase()})).expect(id);
        assert_eq!(c.set.machine.as_deref(), Some(id));
    }
}
