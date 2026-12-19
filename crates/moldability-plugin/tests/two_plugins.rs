// CamCraftLabs#563: with the machinability and the moldability plugins in one dock, each panel
// must carry its own id and title, and neither title may repeat a plugin name, because
// SolidCraft's header is `Plugin · <plugin name> · <panel title>`.
use serde_json::Value;

fn panel(manifest: &Value) -> &Value {
    &manifest["runtime"]["ui"]["panels"][0]
}

fn manifests() -> (Value, Value) {
    (
        machinability_plugin::manifest::manifest("0.0.0").expect("machinability manifest"),
        moldability_plugin::manifest::manifest("0.0.0").expect("moldability manifest"),
    )
}

#[test]
fn each_plugin_declares_one_panel_of_its_own() {
    let (a, b) = manifests();
    for m in [&a, &b] {
        let panels = m["runtime"]["ui"]["panels"].as_array().expect("panels");
        assert_eq!(panels.len(), 1);
    }
    assert_eq!(panel(&a)["id"], machinability_plugin::options::PANEL);
    assert_eq!(panel(&b)["id"], moldability_plugin::options::PANEL);
    assert_ne!(panel(&a)["id"], panel(&b)["id"]);
    assert_ne!(a["id"], b["id"]);
    assert_ne!(a["name"], b["name"]);
}

#[test]
fn the_two_panel_titles_differ_and_repeat_no_plugin_name() {
    let (a, b) = manifests();
    let (ta, tb) = (panel(&a)["title"].clone(), panel(&b)["title"].clone());
    assert_ne!(ta, tb, "two panels, one title");
    for title in [&ta, &tb] {
        for name in [&a["name"], &b["name"]] {
            assert_ne!(title, name, "a panel title repeats a plugin name");
        }
    }
    assert_eq!(
        ta,
        machinability_plugin::text::t(machinability_plugin::report::PANEL_TITLE)
    );
    assert_eq!(
        tb,
        moldability_plugin::text::t(moldability_plugin::report::PANEL_TITLE)
    );
}
