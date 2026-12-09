//! Tests of `/support` by machine (`vendor`, `model`): signed request in, expected reply out,
//! against the real `data/support` files.

use serde_json::{Value, json};

use crate::reply::{ADVICE, MAX_CHARS};
use crate::tests::{app_with, command, content, options, send};

fn support(pairs: &[(&str, Value)]) -> (crate::App, String) {
    let (app, _) = app_with(b"");
    let t = content(&send(&app, &command("support", options(pairs)), 0));
    (app, t)
}

#[test]
fn a_machine_shows_post_capabilities_tiers_stage_and_asks() {
    let pairs = [
        ("vendor", json!("DN Solutions")),
        ("model", json!("Doosan DNM 5700")),
    ];
    let (app, t) = support(&pairs);
    assert!(
        t.starts_with("**Doosan DNM 5700** (DN Solutions, mill (VMC))\n"),
        "{t}"
    );
    assert!(t.contains("CamCraft post: Doosan DNM\n"), "{t}");
    for (cap, feature) in [("3-axis", "3-axis-contour"), ("rigid tapping", "tap")] {
        let (tier, n) = app.support.tier("Doosan DNM", feature);
        let want = format!(
            "- {cap}: {feature} {tier} (post Doosan DNM: {n} current report(s), any machine)\n"
        );
        assert!(t.contains(&want), "{want} missing in {t}");
    }
    assert!(t.contains("- automatic tool changer: no test yet\n"), "{t}");
    assert!(t.contains("Open help asks for this machine: "), "{t}");
    assert!(t.contains(&app.help.support_lines("Doosan DNM")), "{t}");
    assert!(
        t.contains("not a safety certificate") && t.ends_with(ADVICE),
        "{t}"
    );
    // Ephemeral unless asked, as every answer.
    let r = send(&app, &command("support", options(&pairs)), 0);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert_eq!(v["data"]["flags"], 64);
    let mut o = options(&pairs);
    o.extend(options(&[("post_to_channel", json!(true))]));
    let v: Value = serde_json::from_str(&send(&app, &command("support", o), 0).body).expect("json");
    assert!(v["data"].get("flags").is_none(), "{v}");
}

#[test]
fn the_model_alone_and_the_form_spelling_find_the_machine() {
    let (_, a) = support(&[("model", json!("doosan dnm 5700"))]);
    let (_, b) = support(&[("model", json!("DN Solutions | Doosan DNM 5700"))]);
    assert!(a.starts_with("**Doosan DNM 5700** "), "{a}");
    assert_eq!(a, b);
}

#[test]
fn what_the_file_cannot_show_and_a_machine_without_a_post() {
    let (_, t) = support(&[("model", json!("Doosan DNM 5700 + rotary table"))]);
    assert!(
        t.contains("Not shown by the file (a reporter confirms): rotary axis A"),
        "{t}"
    );
    let (_, t) = support(&[
        ("vendor", json!("Agie")),
        ("model", json!("AGIECUT CLASSIC 2S")),
    ]);
    assert!(
        t.contains("none named by the machine file, so no tier"),
        "{t}"
    );
    assert!(t.contains("- wire taper: wire-taper\n"), "{t}");
    assert!(!t.contains("Stage:"), "{t}");
    assert!(t.ends_with(ADVICE), "{t}");
}

#[test]
fn a_feature_keeps_only_its_capabilities() {
    let (_, t) = support(&[
        ("model", json!("Doosan DNM 5700")),
        ("feature", json!("tap")),
    ]);
    assert!(t.contains("- rigid tapping: tap "), "{t}");
    assert!(
        !t.contains("- 3-axis:") && !t.contains("no test yet"),
        "{t}"
    );
    let (_, t) = support(&[
        ("model", json!("Doosan DNM 5700")),
        ("feature", json!("plasma")),
    ]);
    assert!(t.contains("- none for this feature\n"), "{t}");
}

#[test]
fn the_asks_that_name_a_machine_are_counted_for_it() {
    let (app, _) = app_with(b"");
    let ask = app
        .help
        .asks
        .iter()
        .find(|a| {
            a.machine
                .as_deref()
                .is_some_and(|m| app.machines.find(None, m).is_some())
        })
        .expect("an open ask names a listed machine");
    let model = ask.machine.clone().expect("machine");
    let n = app
        .help
        .asks
        .iter()
        .filter(|a| a.machine.as_deref() == Some(model.as_str()))
        .count();
    let t = content(&send(
        &app,
        &command("support", options(&[("model", json!(model))])),
        0,
    ));
    let want = format!("Open help asks for this machine: {n} (");
    assert!(t.contains(&want), "{want} missing in {t}");
    let line = t
        .lines()
        .find(|l| l.starts_with("Open help asks for this machine"))
        .expect("line");
    assert!(line.contains(&ask.kind), "{line}");
}

#[test]
fn every_tier_line_names_the_post_it_comes_from() {
    // A tier is the post's tier, from reports on any machine of that post (CamCraftLabs#166:
    // "The answer names the post that a tier comes from").
    let (app, _) = app_with(b"");
    let mut checked = 0;
    for (i, m) in (0u64..).zip(app.machines.list.iter().filter(|m| !m.post.is_empty())) {
        let o = options(&[("vendor", json!(m.vendor)), ("model", json!(m.model))]);
        let t = content(&send(&app, &command("support", o), i * 61));
        let tier_lines: Vec<&str> = t
            .lines()
            .filter(|l| l.starts_with("- ") && l.contains("current report(s)"))
            .collect();
        let want = format!("(post {}: ", m.post);
        for l in &tier_lines {
            assert!(l.contains(&want) && l.ends_with(", any machine)"), "{l}");
        }
        checked += tier_lines.len();
    }
    assert!(checked > 0, "no tier line was checked");
}

#[test]
fn a_capability_missing_from_the_capability_list_is_not_called_untested() {
    let (mut app, _) = app_with(b"");
    app.machines.features.retain(|(n, _)| n != "rigid tapping");
    let o = options(&[("model", json!("Doosan DNM 5700"))]);
    let t = content(&send(&app, &command("support", o), 0));
    assert!(
        t.contains("- rigid tapping: not in the capability list, so no tier\n"),
        "{t}"
    );
    assert!(t.contains("- automatic tool changer: no test yet\n"), "{t}");
}

#[test]
fn every_listed_machine_answers_whole_within_the_limit() {
    let (app, _) = app_with(b"");
    // One call a minute apart, so the per-user rate limit never answers instead.
    for (i, m) in (0u64..).zip(&app.machines.list) {
        let o = options(&[("vendor", json!(m.vendor)), ("model", json!(m.model))]);
        let t = content(&send(&app, &command("support", o), i * 61));
        assert!(t.starts_with(&format!("**{}** ", m.model)), "{t}");
        assert!(t.chars().count() <= MAX_CHARS && t.ends_with(ADVICE), "{t}");
    }
}

#[test]
fn bad_or_mixed_machine_options_are_refused_clearly() {
    let cases: [(&[(&str, Value)], &str); 8] = [
        (
            &[
                ("vendor", json!("Nope")),
                ("model", json!("Doosan DNM 5700")),
            ],
            "No vendor named `Nope`",
        ),
        (
            &[
                ("vendor", json!("Tormach")),
                ("model", json!("Doosan DNM 5700")),
            ],
            "No machine named",
        ),
        (&[("model", json!("Nope 1"))], "No machine named `Nope 1`"),
        (
            &[("post", json!("Haas")), ("model", json!("Doosan DNM 5700"))],
            "not both",
        ),
        (
            &[("post", json!("Haas")), ("vendor", json!("Tormach"))],
            "not both",
        ),
        (
            &[
                ("post", json!("Haas")),
                ("vendor", json!("Doosan")),
                ("model", json!("Doosan DNM 5700")),
            ],
            "not both",
        ),
        (&[("vendor", json!("Tormach"))], "Pick a model of `Tormach`"),
        (
            &[
                ("model", json!("Doosan DNM 5700")),
                ("feature", json!("nope")),
            ],
            "Unknown feature",
        ),
    ];
    for (pairs, want) in cases {
        let (_, t) = support(pairs);
        assert!(t.contains(want), "{pairs:?}: {t}");
    }
    let (_, t) = support(&[]);
    assert!(
        t.contains("Pick a machine") && t.contains("or a post"),
        "{t}"
    );
}

fn choices(app: &crate::App, opts: Value) -> Vec<String> {
    let req = json!({ "type": 4, "data": { "name": "support", "options": opts } });
    let v: Value = serde_json::from_str(&send(app, &req, 0).body).expect("json");
    assert_eq!(v["type"], 8);
    v["data"]["choices"]
        .as_array()
        .expect("list")
        .iter()
        .filter_map(|c| c["name"].as_str().map(str::to_string))
        .collect()
}

#[test]
fn the_autocomplete_offers_vendors_then_their_models() {
    let (app, _) = app_with(b"");
    let vendors = choices(
        &app,
        json!([{ "name": "vendor", "type": 3, "value": "torm", "focused": true }]),
    );
    assert_eq!(vendors, ["Tormach"]);
    let models = choices(
        &app,
        json!([{ "name": "vendor", "type": 3, "value": "Tormach" },
               { "name": "model", "type": 3, "value": "", "focused": true }]),
    );
    let want: Vec<String> = app
        .machines
        .list
        .iter()
        .filter(|m| m.vendor == "Tormach")
        .map(|m| m.model.clone())
        .take(25)
        .collect();
    assert!(!want.is_empty() && models == want, "{models:?}");
    let any = choices(
        &app,
        json!([{ "name": "model", "type": 3, "value": "dnm 5700", "focused": true }]),
    );
    assert!(any.iter().any(|m| m == "Doosan DNM 5700"), "{any:?}");
}
