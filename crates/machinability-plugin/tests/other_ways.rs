//! Another way to make the part (CamCraftLabs#1296) in the plugin: the panel says it before all that is
//! about milling, the reply of `rate` has it, and the dialog takes the machines that are there.
//! Provenance: our own tests and parts.

mod schema_check;

use machinability_plugin::options::{rate_schema, settings};
use machinability_plugin::{panel, rate};
use serde_json::{Value, json};

fn rated(part: &str, params: &Value) -> machinability_plugin::Rated {
    let path = format!(
        "{}/../../data/machinability/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).expect("STEP");
    let s = settings(params).expect("settings");
    rate(&step, &s, &["Body".to_string()], &[]).expect("rated")
}

#[test]
fn the_panel_says_it_under_the_score_and_before_the_setups() {
    let r = rated("other-ways/l_bracket", &json!({}));
    let lines = panel::rating_lines(&r.analysis, &["Body".to_string()], 10);
    let all = lines.join(" ");
    let at = |text: &str| {
        all.find(text)
            .unwrap_or_else(|| panic!("{text}: {lines:#?}"))
    };
    assert!(lines[0].starts_with("Score "), "{lines:#?}");
    assert!(all.contains("Another way to make it: This is a bent strip."));
    assert!(at("Another way") < at("2.0 x 30.0 x 96.5 mm"));
    assert!(at("2.0 x 30.0 x 96.5 mm") < at("becomes chips"));
    assert!(at("becomes chips") < at("setup"), "{lines:#?}");
    let wide = |l: &&String| l.chars().count() > panel::WIDTH;
    assert_eq!(lines[1..].iter().find(wide), None);
    let page = machinability_plugin::page::html(&r);
    assert!(page.contains("Another way to make it"), "{page}");
}

#[test]
fn the_reply_has_it_and_is_empty_when_milling_is_right() {
    let ways = &rated("other-ways/l_bracket", &json!({"own": "Vise"})).reply["other_ways"];
    assert_eq!(
        (&ways[0]["id"], &ways[0]["have"]),
        (&json!("bend"), &json!(true))
    );
    assert_eq!(ways[0]["size"], json!([2.0, 30.0, 96.54]));
    assert_eq!(
        (&ways[1]["id"], &ways[1]["have"]),
        (&json!("waste"), &Value::Null)
    );
    assert_eq!(
        rated("parts/clean", &json!({})).reply["other_ways"],
        json!([])
    );
}

#[test]
fn the_reply_with_it_keeps_to_the_schema() {
    for params in [json!({}), json!({"own": "saw", "prototype": true})] {
        let reply = rated("other-ways/l_bracket", &params).reply;
        assert!(reply["other_ways"].as_array().is_some_and(|w| w.len() > 1));
        schema_check::check("rate.schema.json", &reply);
    }
}

#[test]
fn the_dialog_takes_the_machines_and_a_first_try() {
    let s = settings(&json!({"own": "Lathe, vise", "prototype": true})).expect("settings");
    assert_eq!((s.own.join(" "), s.prototype), ("lathe vise".into(), true));
    let none = settings(&json!({"own": "", "prototype": false})).expect("settings");
    assert!(none.own.is_empty() && !none.prototype);
    let bad = [
        (json!({"own": "anvil"}), "own"),
        (json!({"prototype": "yes"}), "prototype"),
    ];
    for (params, field) in bad {
        let e = settings(&params).expect_err("refused");
        assert!(e.starts_with(field), "{e}");
    }
    let schema = rate_schema().expect("schema");
    let help = &schema["properties"]["own"]["description"];
    let help = help.as_str().expect("help");
    for word in machinability::other_ways::OWN {
        assert!(help.contains(word), "{word}: {help}");
    }
}
