//! Public reply contract; provenance: our schema-1 contract (CamCraftLabs#984).
use moldability_plugin::{check, reply};
use serde_json::{Value, json};

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[test]
fn schema_one_check_retains_machine_readable_fields() {
    assert_eq!(
        reply::SCHEMA,
        1,
        "review this contract and changelog on a schema bump"
    );
    let path = format!(
        "{}/../../data/mold/solidcraft/undercut.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let checked = check(
        &std::fs::read_to_string(path).unwrap(),
        &mold::Settings::default(),
        &["Part".into()],
        &[],
    )
    .unwrap();
    let out = checked.reply;
    assert_eq!(out["schema"], 1);
    for (key, expected) in [
        ("rating", "object"),
        ("findings", "array"),
        ("finding_count", "number"),
    ] {
        assert_eq!(kind(&out[key]), expected, "{key}");
    }
    for key in ["verdict", "score", "text"] {
        assert!(
            out["rating"].as_object().unwrap().contains_key(key),
            "missing {key}"
        );
    }
    assert_eq!(
        out["finding_count"],
        json!(out["findings"].as_array().unwrap().len())
    );
    assert_eq!(out["rating"]["verdict"], "cannot_be_made");
    assert!(out["rating"]["score"].is_null());
    assert!(out["rating"]["text"].is_string());
    assert!(!out["findings"].as_array().unwrap().is_empty());
    for (n, finding) in out["findings"].as_array().unwrap().iter().enumerate() {
        let source = &checked.check.report.findings[n];
        for key in [
            "rule_id", "severity", "what", "where", "at", "faces", "row", "measured", "limit",
            "fix",
        ] {
            assert!(
                finding.as_object().unwrap().contains_key(key),
                "missing {key}"
            );
        }
        for key in ["rule_id", "severity", "what"] {
            assert!(finding[key].is_string(), "{key}");
        }
        for key in ["where", "fix", "row", "measured", "limit"] {
            assert!(
                finding.as_object().unwrap().contains_key(key),
                "missing {key}"
            );
            assert!(finding[key].is_null() || finding[key].is_string(), "{key}");
        }
        assert_eq!(finding["measured"], json!(source.why.measured));
        assert_eq!(finding["limit"], json!(source.why.limit));
        assert_eq!(
            finding["fix"],
            json!(source.suggestions.first().map(|s| &s.fix))
        );
        assert!(
            finding["faces"]
                .as_array()
                .unwrap()
                .iter()
                .all(Value::is_string)
        );
        assert!(
            finding["at"].is_null()
                || finding["at"]
                    .as_array()
                    .is_some_and(|a| a.len() == 3 && a.iter().all(Value::is_number))
        );
        assert!(
            ["unsafe", "will_fail", "costly", "note"]
                .contains(&finding["severity"].as_str().unwrap())
        );
    }
}

#[test]
fn refusal_and_fix_envelopes_have_the_same_version() {
    for input in [
        json!({"checked":false,"error":"x","what_to_do":"y"}),
        json!({"applied":false,"status":"x"}),
        json!({"applied":true,"check":{"schema":1}}),
    ] {
        let mut expected = input.clone();
        expected["schema"] = json!(1);
        assert_eq!(reply::versioned(input), expected);
    }
}

#[test]
fn fix_fields_keep_their_types_and_meanings() {
    let plan = moldability_plugin::fix::Plan {
        kind: moldability_plugin::fix::Kind::Draft,
        commands: vec![],
        targets: vec![1, 3],
        skipped: vec![2],
        radius: None,
        outside: vec![],
        notes: vec![],
    };
    assert_eq!(
        reply::refused("reason"),
        json!({"schema":1,"applied":false,"status":"reason"})
    );
    assert_eq!(
        reply::fixed(&plan, 2, "done", json!({"schema":1})),
        json!({
            "schema":1,"applied":true,"status":"done","findings_fixed":[1,3],
            "findings_skipped":[2],"radius":null,"outside_radii":[],
            "left_of_this_kind":2,"check":{"schema":1}
        })
    );
}

#[test]
fn entry_boundary_versions_checks_and_fixes_including_panel_refusals() {
    for entry in ["check", "check-part", "fix-draft", "fix-corners"] {
        assert_eq!(
            reply::for_entry(entry, json!({"checked":false})),
            json!({"schema":1,"checked":false})
        );
    }
    assert_eq!(
        reply::for_entry("changed", json!({"stale":true})),
        json!({"stale":true})
    );
}
