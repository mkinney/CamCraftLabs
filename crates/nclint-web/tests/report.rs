//! The JSON report the page reads: every built-in control works, and a seeded faulty program
//! gives the expected findings with their citations (CamCraftLabs#27).

use nclint_web::report::{controls_json, lint_json};
use serde_json::Value;

const EXAMPLE: &str = include_str!("../web/example.nc");

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("valid JSON")
}

#[test]
fn controls_list_has_every_builtin_rule_set() {
    // The expected list is the engine's own built-in rule sets (CamCraftLabs#96), so a new
    // set is covered the day it lands, and the picker cannot drop, reorder or duplicate one.
    let mut expected: Vec<&str> = camcraft_nclint::RuleSet::builtin_controls().collect();
    let list = parse(&controls_json());
    let mut ids: Vec<&str> = list
        .as_array()
        .expect("array")
        .iter()
        .map(|c| c["id"].as_str().expect("id"))
        .collect();
    expected.sort_unstable();
    ids.sort_unstable();
    assert_eq!(
        ids, expected,
        "the picker must list every built-in rule set, once each"
    );
    for c in list.as_array().expect("array") {
        assert!(!c["title"].as_str().expect("title").is_empty());
        assert!(!c["maker"].as_str().expect("maker").is_empty());
    }
}

#[test]
fn controls_are_sorted_by_maker_then_title_case_insensitive() {
    // CamCraftLabs#520: the picker is in the order a person looks for a control, not id order.
    let list = parse(&controls_json());
    let keys: Vec<(String, String, String)> = list
        .as_array()
        .expect("array")
        .iter()
        .map(|c| {
            (
                c["maker"].as_str().expect("maker").to_lowercase(),
                c["title"].as_str().expect("title").to_lowercase(),
                c["id"].as_str().expect("id").to_string(),
            )
        })
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "controls must be sorted by maker, title, id");
    // Each maker is one contiguous run, so the page's <optgroup> for it is one group.
    let mut seen: Vec<&str> = Vec::new();
    for (maker, _, _) in &keys {
        if seen.last() != Some(&maker.as_str()) {
            assert!(!seen.contains(&maker.as_str()), "{maker} is split");
            seen.push(maker);
        }
    }
}

#[test]
fn maker_groups_the_fanuc_spellings_together() {
    use nclint_web::report::maker;
    assert_eq!(maker("FANUC Series 0i-F (machining centre)"), "FANUC");
    assert_eq!(maker("Fanuc Custom Macro B"), "FANUC");
    assert_eq!(maker("GE Fanuc Series 21i/210i-MB"), "FANUC");
    assert_eq!(maker("EMCO WinNC GE Fanuc Series 0-MC"), "EMCO");
    assert_eq!(maker("Haas NGC mill"), "Haas");
    assert_eq!(maker(""), "Other");
}

#[test]
fn the_default_control_is_in_the_list() {
    let list = parse(&controls_json());
    assert!(
        list.as_array()
            .expect("array")
            .iter()
            .any(|c| c["id"] == "fanuc-0if-mc")
    );
}

#[test]
fn seeded_program_shows_the_expected_findings_with_citations() {
    let r = parse(&lint_json("fanuc-0if-mc", EXAMPLE));
    assert_eq!(r["ok"], true);
    let findings = r["findings"].as_array().expect("findings");
    // X55 on line 5 has no decimal point; G73 on line 6 has no Q. Each fault is its own rule,
    // and nothing else is found, so a fixed fault fails this test.
    let got: Vec<(u64, &str)> = findings
        .iter()
        .map(|f| {
            (
                f["line"].as_u64().unwrap_or(0),
                f["rule"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![(5, "FANUC-0IF-MC-01"), (6, "FANUC-0IF-MC-06")],
        "{findings:?}"
    );
    for f in findings {
        assert!(!f["doc"].as_str().expect("doc").is_empty());
        assert!(f["page"].as_u64().expect("page") > 0);
        assert!(
            f["fact_url"]
                .as_str()
                .expect("url")
                .ends_with("fanuc-0if-mc.json")
        );
        assert!(!f["fact"].as_str().expect("fact").is_empty());
        assert!(!f["why"].as_str().expect("why").is_empty());
    }
}

#[test]
fn every_control_lints_without_error() {
    let list = parse(&controls_json());
    for c in list.as_array().expect("array") {
        let id = c["id"].as_str().expect("id");
        let r = parse(&lint_json(id, EXAMPLE));
        assert_eq!(r["ok"], true, "{id}");
    }
}

#[test]
fn unknown_control_is_an_error_not_a_crash() {
    let r = parse(&lint_json("no-such-control", EXAMPLE));
    assert_eq!(r["ok"], false);
    assert!(
        r["error"]
            .as_str()
            .expect("error")
            .contains("no-such-control")
    );
}

#[test]
fn odd_input_does_not_crash() {
    for p in ["", "\0\0", "G1 X", "((((", "%\n%", &"G1 X1.\n".repeat(5000)] {
        let r = parse(&lint_json("haas-ngc-mill", p));
        assert_eq!(r["ok"], true);
    }
}
