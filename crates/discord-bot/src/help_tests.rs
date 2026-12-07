//! Tests of `/helpwanted`, `/report` and `/ican-help`: signed request in, expected reply out.

use serde_json::{Value, json};

use crate::cmd_help::{ASK_TYPES, form_link};
use crate::cmd_support::FEATURES;
use crate::tests::{app_with, command, content, options, send};
use crate::{NOT_READY, commands};

fn ask(app: &crate::App, name: &str, pairs: &[(&str, Value)]) -> String {
    content(&send(app, &command(name, options(pairs)), 0))
}

fn file(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).expect("read form")
}

#[test]
fn helpwanted_lists_open_asks_with_time_and_filters() {
    let (app, _) = app_with(b"");
    let all = ask(&app, "helpwanted", &[]);
    assert!(all.contains("open help ask(s) match"), "{all}");
    assert!(all.contains("Time: about"), "{all}");
    assert!(all.contains("You can say no"), "{all}");
    assert!(all.contains("Advice, not a guarantee"), "{all}");
    let t = ask(
        &app,
        "helpwanted",
        &[("type", json!("air-cut")), ("control", json!("haas"))],
    );
    assert!(t.contains("`haas-air-cut`"), "{t}");
    assert!(!t.contains("control-check"), "{t}");
    let t = ask(&app, "helpwanted", &[("capability", json!("3-axis"))]);
    assert!(t.contains("(measured-part,"), "{t}");
    assert!(!t.contains("control-check,"), "capability filter: {t}");
}

#[test]
fn helpwanted_refuses_unknown_values_and_says_when_nothing_matches() {
    let (app, _) = app_with(b"");
    let t = ask(&app, "helpwanted", &[("type", json!("sell-me-something"))]);
    assert!(t.contains("Unknown type"), "{t}");
    let t = ask(&app, "helpwanted", &[("capability", json!("warp drive"))]);
    assert!(t.contains("Unknown capability"), "{t}");
    let t = ask(&app, "helpwanted", &[("control", json!("nope"))]);
    assert!(t.contains("No post or control named"), "{t}");
    let t = ask(
        &app,
        "helpwanted",
        &[
            ("type", json!("measured-part")),
            ("control", json!("Fanuc")),
        ],
    );
    assert!(t.contains("No open help ask matches"), "{t}");
}

#[test]
fn helpwanted_cuts_a_long_list_and_counts_the_rest() {
    let (app, _) = app_with(b"");
    let t = ask(&app, "helpwanted", &[]);
    assert!(t.contains("more: add a filter"), "{t}");
    assert!(t.chars().count() <= 2000, "{}", t.chars().count());
}

#[test]
fn replies_are_ephemeral_by_default() {
    let (app, _) = app_with(b"");
    for name in ["helpwanted", "report", "ican-help"] {
        let r = send(&app, &command(name, vec![]), 0);
        let v: Value = serde_json::from_str(&r.body).expect("json");
        assert_eq!(v["data"]["flags"], 64, "{name}");
        assert_eq!(v["data"]["allowed_mentions"]["parse"], json!([]), "{name}");
    }
}

#[test]
fn report_and_ican_help_link_to_the_forms_with_values_filled_in() {
    let (app, _) = app_with(b"");
    let t = ask(
        &app,
        "report",
        &[("post", json!("haas")), ("feature", json!("drill"))],
    );
    assert!(
        t.contains("https://github.com/mkinney/CamCraftLabs/issues/new?template=support-report.yml&post=Haas&feature=drill"),
        "{t}"
    );
    assert!(t.contains("not a safety certificate"), "{t}");
    let t = ask(&app, "ican-help", &[("control", json!("siemens 840d"))]);
    assert!(
        t.contains("template=help-offer.yml&control=Siemens%20840D"),
        "{t}"
    );
    let t = ask(&app, "report", &[("post", json!("a&b=c"))]);
    assert!(t.contains("No post"), "{t}");
    assert!(!t.contains("http"), "{t}");
    let t = ask(&app, "report", &[("feature", json!("warp"))]);
    assert!(t.contains("Unknown feature"), "{t}");
}

#[test]
fn link_values_are_percent_encoded() {
    let u = form_link("https://x.example/r", "t.yml", &[("a", "b&c=d e#f")]);
    assert_eq!(
        u,
        "https://x.example/r/issues/new?template=t.yml&a=b%26c%3Dd%20e%23f"
    );
}

#[test]
fn every_value_a_link_can_fill_in_is_an_option_of_the_form() {
    let (app, _) = app_with(b"");
    let report = file(".github/ISSUE_TEMPLATE/support-report.yml");
    let offer = file(".github/ISSUE_TEMPLATE/help-offer.yml");
    for f in FEATURES {
        assert!(report.contains(&format!("- \"{f}\"")), "feature {f}");
    }
    for p in &app.support.posts {
        assert!(report.contains(&format!("- \"{p}\"")), "report post {p}");
        assert!(offer.contains(&format!("- \"{p}\"")), "offer control {p}");
    }
}

#[test]
fn ask_types_match_the_offer_form_and_the_status_data() {
    let offer = file(".github/ISSUE_TEMPLATE/help-offer.yml");
    for t in ASK_TYPES {
        assert!(offer.contains(&format!("- label: \"{t}\"")), "{t}");
    }
    let (app, _) = app_with(b"");
    assert!(!app.help.asks.is_empty());
    for a in &app.help.asks {
        assert!(ASK_TYPES.contains(&a.kind.as_str()), "{}", a.id);
        assert!(app.support.posts.contains(&a.post), "{}", a.id);
    }
}

#[test]
fn asks_carry_no_link_and_the_ready_commands_leave_the_not_ready_list() {
    let (app, _) = app_with(b"");
    for a in &app.help.asks {
        assert!(!a.who.contains("http"), "{}", a.id);
    }
    for n in ["helpwanted", "report", "ican-help"] {
        assert!(!NOT_READY.iter().any(|(x, _)| *x == n), "{n}");
        assert!(
            commands()
                .to_string()
                .contains(&format!("\"name\":\"{n}\"")),
            "{n}"
        );
    }
}

#[test]
fn autocomplete_offers_capabilities_and_posts() {
    let (app, _) = app_with(b"");
    let body = json!({ "type": 4, "data": { "name": "helpwanted",
        "options": [{ "name": "capability", "value": "3-ax", "focused": true, "type": 3 }] } });
    let r = send(&app, &body, 0);
    assert!(r.body.contains("3-axis"), "{}", r.body);
    let body = json!({ "type": 4, "data": { "name": "ican-help",
        "options": [{ "name": "control", "value": "haa", "focused": true, "type": 3 }] } });
    assert!(send(&app, &body, 0).body.contains("Haas"));
}
