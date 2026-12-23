//! CamCraftLabs#971: the panel's summary and the reply say that the default parting plane was
//! raised over a rounded lower edge, and why. A plane that was given, or a part with a sharp
//! lower edge, has no such note. Provenance: our own tests on our own parts.

use moldability_plugin::options::{check_schema, settings};
use moldability_plugin::report::summary_lines;
use moldability_plugin::{Checked, check};
use serde_json::{Value, json};

fn run(part: &str, values: &Value) -> Checked {
    let path = format!("{}/../../data/mold/{part}.step", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = settings(values).expect("settings");
    check(&text, &s, &["Box".to_string()], &[]).expect("check")
}

fn summary(c: &Checked) -> String {
    summary_lines(&c.check, &["Box".to_string()], 1).join(" ")
}

#[test]
fn a_raised_parting_plane_is_explained_in_the_summary_and_the_reply() {
    // -1 is the dialog's "not given".
    let c = run("test-parts/rounded_box", &json!({"parting": -1}));
    let text = summary(&c);
    assert!(text.contains("parting plane at 2 mm"), "{text}");
    assert!(
        text.contains("raised from the part's lowest point at 0.00 mm"),
        "{text}"
    );
    let raised = &c.reply["parting_raised"];
    let mm = |key: &str| raised[key].as_f64().unwrap_or(f64::NAN);
    assert!(mm("from").abs() < 1e-6, "{raised}");
    assert!((mm("to") - 2.0).abs() < 1e-6, "{raised}");
    assert!(!raised["faces"].as_array().expect("faces").is_empty());
}

#[test]
fn a_plane_that_was_not_raised_has_no_note() {
    for (part, values) in [
        ("test-parts/rounded_box", json!({"parting": 2})),
        ("parts/clean", json!({"parting": -1})),
    ] {
        let c = run(part, &values);
        assert!(!summary(&c).contains("raised from"), "{part}");
        assert!(c.reply["parting_raised"].is_null(), "{part}");
    }
}

#[test]
fn the_dialog_names_both_default_heights() {
    let schema = check_schema().expect("schema").to_string();
    assert!(
        schema.contains("-1 = lowest point of the part, or the top of a rounded lower edge"),
        "{schema}"
    );
}
