//! The agent commands (CamCraftLabs#395): the reply of `rate` fits its documented JSON Schema
//! (docs/schemas/machinability-plugin/rate.schema.json), each finding names the calls that fix
//! it, the same part rated under two machining intents gives two ratings, and the manifest, the
//! guide and the release README describe `set-intent` and `intent`. The same entries run through
//! SolidCraft headless in CI (package-tests/intent-none.json, set-intent-*.json,
//! rate-agent-reply.json, sequence-tests/intent-in-design.json).

mod schema_check;

use machinability::holefix::Action;
use machinability_plugin::intent::{self, Intent};
use machinability_plugin::manifest::{ENTRIES, entry_text, manifest};
use machinability_plugin::text::t;
use machinability_plugin::{Rated, agent, update};
use serde_json::{Value, json};

fn step(name: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// `part` rated as the plugin's `rate` does: the settings `values` with the design's `intent`.
fn rate(part: &str, values: Value, design: Option<&Intent>) -> Rated {
    let (s, used) = intent::settings(&values, design).expect("settings");
    let mut r = machinability_plugin::rate(&step(part), &s, &[part.into()], &[]).expect("rate");
    intent::add(&mut r, used, design);
    r
}

#[test]
fn the_rate_reply_fits_its_schema_on_parts_with_and_without_fixes() {
    for part in [
        "clean",
        "sharp_corner",
        "slot_plate",
        "deep_hole",
        "odd_hole",
    ] {
        let r = rate(part, json!({}), None);
        schema_check::check("rate.schema.json", &r.reply);
        assert_eq!(r.reply["reply_format"], agent::REPLY_FORMAT);
    }
    // The native library alone leaves `intent` null, which the schema allows too.
    let r = machinability_plugin::rate(&step("clean"), &Default::default(), &["clean".into()], &[])
        .expect("rate");
    assert!(r.reply["intent"].is_null());
    schema_check::check("rate.schema.json", &r.reply);
    // The note after a plugin update (CamCraftLabs#462) is a documented text field.
    let mut updated = r.reply;
    updated[update::REPLY_KEY] = t("status.updated").into();
    schema_check::check("rate.schema.json", &updated);
    let root = schema_check::schema("rate.schema.json");
    updated[update::REPLY_KEY] = json!(1);
    assert!(!schema_check::errors(&root, &root, &updated, "$").is_empty());
}

/// The checker is not empty: a reply with a missing field, a wrong type or a new format fails.
#[test]
fn a_reply_that_breaks_the_schema_is_caught() {
    let root = schema_check::schema("rate.schema.json");
    let good = rate("sharp_corner", json!({}), None).reply;
    let errs = |v: &Value| schema_check::errors(&root, &root, v, "$");
    assert!(errs(&good).is_empty());
    let mut bad = good.clone();
    bad.as_object_mut().expect("object").remove("score");
    bad["reply_format"] = json!(2);
    bad["findings"][0]["fix_calls"] = json!([{"entry": "fix-all", "params": {}}]);
    bad["intent"]["from"]["material"] = json!("elsewhere");
    let found = errs(&bad);
    for want in [
        "$: no `score`",
        "$.reply_format: 2 is not 1",
        "$.findings[0].fix_calls[0].entry",
        "$.intent.from.material",
    ] {
        assert!(
            found.iter().any(|e| e.starts_with(want)),
            "{want}: {found:?}"
        );
    }
}

#[test]
fn a_sharp_corner_names_the_fix_entry_with_its_number() {
    let r = rate("sharp_corner", json!({}), None);
    let findings = r.reply["findings"].as_array().expect("findings");
    let mut corners = 0;
    for (i, f) in findings.iter().enumerate() {
        let calls = f["fix_calls"].as_array().expect("fix_calls");
        if f["rule_id"] == agent::SHARP_CORNER {
            corners += 1;
            assert_eq!(
                calls[0],
                json!({"entry": "fix", "params": {"finding": i + 1}})
            );
        } else {
            assert!(calls.iter().all(|c| c["entry"] != "fix"), "{f}");
        }
    }
    assert!(
        corners > 0,
        "the sharp_corner part has no sharp corner finding"
    );
}

/// `fix_calls` names only the hole and radius fixes that `fixes` says can be done, with the
/// action ids that `fix-finding` takes (`smaller-drill`, not the `fixes` list's `smaller`).
#[test]
fn a_hole_names_only_the_fixes_that_can_be_done_with_their_action_ids() {
    let mut seen = 0;
    for part in ["deep_hole", "odd_hole", "slot_plate"] {
        let r = rate(part, json!({}), None);
        let fixes = r.reply["fixes"].as_array().expect("fixes");
        for (i, f) in r.reply["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .enumerate()
        {
            let n = i + 1;
            let ok: Vec<&Value> = fixes
                .iter()
                .filter(|o| o["finding"] == n && o["ok"] == true)
                .collect();
            let calls: Vec<&Value> = f["fix_calls"]
                .as_array()
                .expect("fix_calls")
                .iter()
                .filter(|c| c["entry"] == "fix-finding")
                .collect();
            assert_eq!(calls.len(), ok.len(), "{part} finding {n}");
            for c in calls {
                assert_eq!(c["params"]["finding"], n);
                let id = c["params"]["action"].as_str().expect("action");
                assert!(Action::parse(id).is_some(), "{id}");
                seen += 1;
            }
        }
    }
    assert!(
        seen > 0,
        "no test part has a hole or radius fix that can be done"
    );
}

/// #396's "a package test that rates the same part under two intents", natively: the design's
/// intent wins over the plugin's settings, and the reply says where each value came from.
#[test]
fn the_same_part_under_two_intents_gives_two_ratings() {
    let aluminium = Intent {
        material: Some("aluminum-6061".into()),
        machine: Some("6".into()),
        ..Default::default()
    };
    let stainless = Intent {
        material: Some("stainless-304".into()),
        machine: Some("3axis".into()),
        tool_min_diameter: Some(2.0),
        ..Default::default()
    };
    // The plugin's settings say otherwise: the design's intent wins.
    let settings = json!({"material": "brass-c360", "directions": "3+2"});
    let a = rate("three_setups", settings.clone(), Some(&aluminium));
    let b = rate("three_setups", settings, Some(&stainless));
    schema_check::check("rate.schema.json", &a.reply);
    schema_check::check("rate.schema.json", &b.reply);
    assert_eq!(a.reply["material"], "aluminum-6061");
    assert_eq!(b.reply["material"], "stainless-304");
    assert_ne!(a.reply["material_factor"], b.reply["material_factor"]);
    assert_ne!(
        (&a.reply["setups"], &a.reply["finding_count"]),
        (&b.reply["setups"], &b.reply["finding_count"])
    );
    assert_eq!(a.reply["intent"]["machine"], "6");
    assert_eq!(b.reply["intent"]["tool_min_diameter"], 2.0);
    assert_eq!(b.reply["intent"]["from"]["tool_min_diameter"], "design");
    assert_eq!(a.reply["intent"]["from"]["tool_min_diameter"], "settings");
    assert_eq!(a.reply["intent"]["design"], aluminium.to_json());
    // The panel says it was rated with the design's intent.
    let last = b.model.rating.join(" ");
    assert!(
        last.contains("Rated with the design's intent: stainless-304"),
        "{last}"
    );
}

#[test]
fn without_an_intent_the_settings_are_used_and_the_reply_says_so() {
    let r = rate(
        "clean",
        json!({"material": "stainless-304", "tool_min_radius": 1}),
        None,
    );
    let i = &r.reply["intent"];
    assert!(i["design"].is_null());
    assert_eq!(i["material"], "stainless-304");
    assert_eq!(i["machine"], "3axis");
    assert_eq!(i["tool_min_diameter"], 2.0);
    assert_eq!(i["finish_ra"], machinability::finish::STANDARD_UM);
    assert!(i["stock"].is_null());
    for f in intent::FIELDS {
        assert_eq!(i["from"][f], "settings", "{f}");
    }
    // The panel says the plugin settings were used (CamCraftLabs#396).
    assert!(r.model.rating.join(" ").contains(t("intent.none")));
}

fn entry(name: &str) -> Value {
    manifest("1.2.3").expect("manifest")["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .find(|e| e["name"] == name)
        .unwrap_or_else(|| panic!("no entry {name}"))
        .clone()
}

#[test]
fn the_manifest_declares_set_intent_and_intent_for_agents() {
    let set = entry("set-intent");
    assert_eq!(set["effect"], "edit");
    assert_eq!(set["model_group"], false);
    assert!(set.get("slots").is_none());
    let schema = &set["input_schema"];
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["title"], "Set the machining intent");
    let mut fields: Vec<&str> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(
        fields,
        [
            "finish_ra",
            "hardened",
            "machine",
            "material",
            "remove",
            "square_fit",
            "stock_x",
            "stock_y",
            "stock_z",
            "tool_min_diameter"
        ]
    );
    // The field offers the machines as the Settings dialog shows them, not their ids (#1503).
    for (_, title) in intent::MACHINES {
        let text = schema["properties"]["machine"]["description"]
            .as_str()
            .expect("text");
        assert!(text.contains(t(title)), "{title}");
    }
    let read = entry("intent");
    assert_eq!(read["effect"], "read");
    assert_eq!(read["model_group"], false);
    assert_eq!(
        entry_text("intent").map(|(t, _)| t),
        Some("Show the machining intent")
    );
    assert!(ENTRIES.iter().any(|(n, _, _)| *n == "set-intent"));
}

const GUIDE: &str = include_str!("../../../docs/machinability-plugin.md");
const README: &str = include_str!("../../../release/solidcraft-machinability/repo/README.md");

#[test]
fn the_guide_links_the_schemas_and_the_readme_has_an_agents_section() {
    for file in ["rate.schema.json", "intent.schema.json"] {
        assert!(
            GUIDE.contains(&format!("schemas/machinability-plugin/{file}")),
            "the guide does not link {file}"
        );
        // Every schema the guide links is a schema the tests read.
        schema_check::schema(file);
    }
    let agents = README
        .split("\n## ")
        .find(|s| s.starts_with("Agents"))
        .expect("an Agents section in the release README");
    // The issue's flow: set intent, model, rate, apply a fix, rate again.
    let order = [
        "machinability.set-intent",
        "machinability.rate",
        "machinability.fix",
        "machinability.rate",
    ];
    let mut from = 0;
    for step in order {
        let at = agents[from..]
            .find(step)
            .unwrap_or_else(|| panic!("{step} after {from}"));
        from += at + step.len();
    }
    assert!(agents.contains("machinability.intent"));
    assert!(agents.contains("fix_calls"));
    assert!(agents.contains("rate.schema.json"));
}
