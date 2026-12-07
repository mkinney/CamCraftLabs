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
    assert!(all.contains("(about 15 minutes)"), "{all}");
    assert!(!all.contains("Time: about"), "time shown twice: {all}");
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
    let want = format!(
        "{}/issues/new?template=support-report.yml&post=Haas&feature=drill",
        app.help.repo
    );
    assert!(t.contains(&want), "{t}");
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

/// The text of the form field `id`: from its `id:` line to the next field.
fn field(form: &str, id: &str) -> String {
    let start = form
        .find(&format!("\n    id: {id}\n"))
        .unwrap_or_else(|| panic!("no field {id}"));
    let rest = &form[start + 1..];
    let end = rest.find("\n  - type:").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn every_value_a_link_can_fill_in_is_an_option_of_the_form() {
    let (app, _) = app_with(b"");
    let report = file(".github/ISSUE_TEMPLATE/support-report.yml");
    let offer = file(".github/ISSUE_TEMPLATE/help-offer.yml");
    let (post, feature) = (field(&report, "post"), field(&report, "feature"));
    let control = field(&offer, "control");
    for f in FEATURES {
        assert!(feature.contains(&format!("- \"{f}\"")), "feature {f}");
    }
    for p in &app.support.posts {
        assert!(post.contains(&format!("- \"{p}\"")), "report post {p}");
    }
    // The posts and the ncfacts control ids that the bot offers for `control`.
    for c in app.form_controls() {
        assert!(control.contains(&format!("- \"{c}\"")), "offer control {c}");
    }
}

#[test]
fn field_cuts_one_dropdown_only() {
    let report = file(".github/ISSUE_TEMPLATE/support-report.yml");
    let post = field(&report, "post");
    assert!(post.contains("- \"Haas\""));
    assert!(
        !post.contains("id: vendor"),
        "block runs into the next field"
    );
    assert!(!field(&report, "feature").contains("- \"Haas\""));
}

#[test]
fn control_accepts_ncfacts_ids_and_offers_them_in_autocomplete() {
    let (app, _) = app_with(b"");
    let id = app
        .form_controls()
        .into_iter()
        .find(|c| c == "sinumerik-840d");
    assert!(id.is_some(), "{:?}", app.form_controls());
    let t = ask(&app, "ican-help", &[("control", json!("Sinumerik-840D"))]);
    assert!(
        t.contains("template=help-offer.yml&control=sinumerik-840d"),
        "{t}"
    );
    let t = ask(&app, "helpwanted", &[("control", json!("sinumerik-840d"))]);
    assert!(!t.contains("No post or control named"), "{t}");
    let body = json!({ "type": 4, "data": { "name": "helpwanted",
        "options": [{ "name": "control", "value": "sinumerik", "focused": true, "type": 3 }] } });
    assert!(send(&app, &body, 0).body.contains("sinumerik-840d"));
}

fn ask_row(id: &str, who: &str, time: &str, control: Option<&str>) -> crate::cmd_help::Ask {
    crate::cmd_help::Ask {
        id: id.into(),
        post: "Haas".into(),
        kind: "air-cut".into(),
        who: who.into(),
        time: time.into(),
        machine: None,
        control: control.map(str::to_string),
        capability: None,
    }
}

#[test]
fn an_ask_with_a_control_field_matches_that_control() {
    let h = crate::cmd_help::Help {
        asks: vec![ask_row(
            "a1",
            "Run it.",
            "5 minutes",
            Some("sinumerik-840d"),
        )],
        ..Default::default()
    };
    let controls = vec!["Haas".to_string(), "sinumerik-840d".to_string()];
    let opt = |c: &str| vec![json!({ "name": "control", "value": c })];
    let hit = crate::cmd_help::helpwanted(&h, &controls, &opt("sinumerik-840d")).to_json();
    assert!(hit.to_string().contains("`a1`"), "{hit}");
    // Same post, so it matches by post too; a control it does not carry does not match.
    let other = vec!["Haas".to_string(), "fanuc".to_string()];
    let miss = crate::cmd_help::helpwanted(&h, &other, &opt("fanuc")).to_json();
    assert!(
        miss.to_string().contains("No open help ask matches"),
        "{miss}"
    );
}

#[test]
fn the_time_is_shown_once() {
    let h = crate::cmd_help::Help {
        asks: vec![
            ask_row("a1", "Run it (about 15 minutes).", "about 15 minutes", None),
            ask_row("a2", "Run it.", "5 minutes", None),
            // `5 minutes` is a substring of the text, but not its `(<time>)` tail.
            ask_row("a3", "Run it (about 15 minutes).", "5 minutes", None),
        ],
        ..Default::default()
    };
    let t = crate::cmd_help::helpwanted(&h, &["Haas".to_string()], &[])
        .to_json()
        .to_string();
    assert_eq!(t.matches("about 15 minutes").count(), 2, "{t}");
    assert!(t.contains("Run it. Time: 5 minutes."), "{t}");
    assert!(
        t.contains("Run it (about 15 minutes). Time: 5 minutes."),
        "{t}"
    );
}

/// A copy of the data that `Help::load` reads, with the manifest and status text given.
fn help_root(tag: &str, manifest: &str, status: Option<&str>) -> TempRoot {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("help-load-{tag}-{}", std::process::id()));
    let dir = root.join("data/support");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let st = match status {
        Some(s) => s.to_string(),
        None => file("data/support/status.toml"),
    };
    std::fs::write(dir.join("status.toml"), st).expect("write");
    std::fs::copy(
        src.join("data/support/capabilities.toml"),
        dir.join("capabilities.toml"),
    )
    .expect("copy");
    std::fs::write(root.join("Cargo.toml"), manifest).expect("write");
    TempRoot(root)
}

/// A temp directory that is removed when it goes out of scope, also after a failed assert.
struct TempRoot(std::path::PathBuf);

impl std::ops::Deref for TempRoot {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn load_refuses_a_missing_repository_and_an_incomplete_row() {
    use crate::cmd_help::Help;
    let ok = "[workspace.package]\nrepository = \"https://example.org/r\"\n";
    let root = help_root("ok", ok, None);
    assert_eq!(
        Help::load(&root).expect("loads").repo,
        "https://example.org/r"
    );
    let root = help_root("norepo", "[workspace]\n", None);
    let e = Help::load(&root).err().expect("error");
    assert!(e.contains("repository"), "{e}");
    let root = help_root("badask", ok, Some("[[ask]]\nid = \"x\"\n"));
    let e = Help::load(&root).err().expect("error");
    assert!(e.contains("[[ask]]"), "{e}");
    let root = help_root("badstatus", ok, Some("[[status]]\npost = \"Haas\"\n"));
    let e = Help::load(&root).err().expect("error");
    assert!(e.contains("[[status]]"), "{e}");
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
