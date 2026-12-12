//! Tests: signed requests in, expected replies out. The signing key is made here from a
//! fixed seed; it is not a Discord key.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};

use crate::cmd_support::{Row, Support};
use crate::{App, Fetch, NOT_READY, PublicKey, Response, commands};

pub(crate) const TS: &str = "1700000000";
pub(crate) const NOW: u64 = 1_700_000_000;

pub(crate) struct Stub {
    bytes: Vec<u8>,
    calls: Arc<AtomicUsize>,
}

impl Fetch for Stub {
    fn fetch(&self, _url: &str, _max: usize) -> Result<Vec<u8>, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.bytes.clone())
    }
}

fn signing() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn key() -> PublicKey {
    PublicKey::from_hex(&hex(signing().verifying_key().as_bytes())).expect("key")
}

pub(crate) fn app_with(bytes: &[u8]) -> (App, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let stub = Stub {
        bytes: bytes.to_vec(),
        calls: calls.clone(),
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    (
        App::load(&root, Some(key()), Box::new(stub)).expect("load"),
        calls,
    )
}

pub(crate) fn sign_at(ts: &str, body: &str) -> String {
    hex(&signing().sign(format!("{ts}{body}").as_bytes()).to_bytes())
}

pub(crate) fn sign(body: &str) -> String {
    sign_at(TS, body)
}

/// Sends `body` signed at `now`.
pub(crate) fn send(app: &App, body: &Value, now: u64) -> Response {
    let (text, ts) = (body.to_string(), now.to_string());
    app.handle(Some(&sign_at(&ts, &text)), Some(&ts), text.as_bytes(), now)
}

pub(crate) fn options(pairs: &[(&str, Value)]) -> Vec<Value> {
    pairs
        .iter()
        .map(|(n, v)| json!({ "name": n, "value": v }))
        .collect()
}

pub(crate) fn command(name: &str, opts: Vec<Value>) -> Value {
    json!({ "type": 2, "guild_id": "g1", "member": { "user": { "id": "u1" } },
            "data": { "name": name, "options": opts } })
}

pub(crate) fn content(r: &Response) -> String {
    assert_eq!(r.status, 200, "{}", r.body);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    v["data"]["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn ping_is_answered_when_signed() {
    let (app, _) = app_with(b"");
    let r = send(&app, &json!({ "type": 1 }), 0);
    assert_eq!((r.status, r.body.as_str()), (200, r#"{"type":1}"#));
}

#[test]
fn bad_or_missing_signature_is_refused() {
    let (app, _) = app_with(b"");
    let body = json!({ "type": 1 }).to_string();
    let good = sign(&body);
    let other = json!({ "type": 2 }).to_string();
    let status = |sig: Option<&str>, ts: Option<&str>, body: &str| {
        app.handle(sig, ts, body.as_bytes(), NOW).status
    };
    assert_eq!(status(Some(&good), Some(TS), &body), 200, "the good one");
    assert_eq!(status(None, None, &body), 401);
    assert_eq!(status(Some(&good), None, &body), 401);
    assert_eq!(
        status(Some(&good), Some("1700000001"), &body),
        401,
        "timestamp is signed too"
    );
    assert_eq!(status(Some(&good), Some(TS), &other), 401, "body is signed");
    assert_eq!(status(Some("zz"), Some(TS), &body), 401);
    assert_eq!(status(Some(&"00".repeat(64)), Some(TS), &body), 401);
}

#[test]
fn signed_non_json_is_a_400() {
    let (app, _) = app_with(b"");
    let r = app.handle(Some(&sign("not json")), Some(TS), b"not json", NOW);
    assert_eq!(r.status, 400);
}

#[test]
fn answers_are_ephemeral_unless_asked() {
    let (app, _) = app_with(b"");
    let o = options(&[("control", json!("haas-ngc-mill")), ("code", json!("G1"))]);
    let r = send(&app, &command("ncfact", o.clone()), 0);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert_eq!(v["data"]["flags"], 64);
    let mut o = o;
    o.extend(options(&[("post_to_channel", json!(true))]));
    let r = send(&app, &command("ncfact", o), 0);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert!(v["data"]["flags"].is_null());
}

#[test]
fn ncfact_gives_cited_facts_for_either_spelling() {
    let (app, _) = app_with(b"");
    for code in ["G1", "g01"] {
        let o = options(&[("control", json!("haas-ngc-mill")), ("code", json!(code))]);
        let t = content(&send(&app, &command("ncfact", o), 0));
        assert!(t.contains("in_modal_group"), "{t}");
        assert!(t.contains("PDF page"), "{t}");
        assert!(t.contains("Haas Mill"), "{t}");
        assert!(t.ends_with("check your control's manual."), "{t}");
    }
}

#[test]
fn ncfact_says_when_there_is_no_fact() {
    let (app, _) = app_with(b"");
    let o = options(&[
        ("control", json!("haas-ngc-mill")),
        ("code", json!("G9999")),
    ]);
    assert!(content(&send(&app, &command("ncfact", o), 0)).contains("No verified fact"));
    let o = options(&[("control", json!("no-such")), ("code", json!("G1"))]);
    assert!(content(&send(&app, &command("ncfact", o), 0)).contains("No facts for the control"));
}

fn formula(sub: &str, pairs: &[(&str, Value)]) -> Value {
    command(
        "formula",
        vec![json!({ "type": 1, "name": sub, "options": options(pairs) })],
    )
}

#[test]
fn formula_answers_with_value_and_source() {
    let (app, _) = app_with(b"");
    let t = content(&send(
        &app,
        &formula(
            "scallop-height",
            &[("radius", json!(5.0)), ("stepover", json!(1.0))],
        ),
        0,
    ));
    assert!(t.contains("0.0251 mm"), "{t}");
    assert!(t.contains("Source:") && t.contains("PDF page"), "{t}");
    let t = content(&send(
        &app,
        &formula(
            "rpm",
            &[("surface_speed", json!(100.0)), ("diameter", json!(10.0))],
        ),
        0,
    ));
    assert!(t.contains("3183.0989 rev/min"), "{t}");
    let t = content(&send(
        &app,
        &formula(
            "feed",
            &[
                ("feed_per_tooth", json!(0.05)),
                ("teeth", json!(4)),
                ("rpm", json!(3000.0)),
            ],
        ),
        0,
    ));
    assert!(t.contains("600.0000 mm/min"), "{t}");
    let t = content(&send(
        &app,
        &formula(
            "chip-thinning",
            &[
                ("feed_per_tooth", json!(0.1)),
                ("radial_width", json!(1.0)),
                ("diameter", json!(10.0)),
            ],
        ),
        0,
    ));
    assert!(
        t.contains("mean chip thickness") && t.contains("ratio"),
        "{t}"
    );
}

#[test]
fn formula_refuses_out_of_range_input() {
    let (app, _) = app_with(b"");
    let t = content(&send(
        &app,
        &formula(
            "scallop-height",
            &[("radius", json!(1.0)), ("stepover", json!(5.0))],
        ),
        0,
    ));
    assert!(t.contains("Cannot work that out"), "{t}");
    let t = content(&send(
        &app,
        &formula(
            "feed",
            &[
                ("feed_per_tooth", json!(0.05)),
                ("teeth", json!(2.5)),
                ("rpm", json!(3000.0)),
            ],
        ),
        0,
    ));
    assert!(t.contains("whole number"), "{t}");
}

#[test]
fn support_shows_pending_stage_and_open_help_asks() {
    let (app, _) = app_with(b"");
    let t = content(&send(
        &app,
        &command("support", options(&[("post", json!("haas"))])),
        0,
    ));
    assert!(t.contains("**Haas** post") && t.contains("Pending"), "{t}");
    assert!(t.contains("Stage: post exists."), "{t}");
    assert!(t.contains("Open help asks for this post: "), "{t}");
    assert!(!t.contains("not ready"), "{t}");
    assert!(t.contains("not a safety certificate"), "{t}");
    let o = options(&[("post", json!("Haas")), ("feature", json!("drill"))]);
    assert!(
        content(&send(&app, &command("support", o), 0))
            .contains("- drill: Pending (0 current report(s))")
    );
    let t = content(&send(
        &app,
        &command("support", options(&[("post", json!("Nope"))])),
        0,
    ));
    assert!(t.contains("No post named"), "{t}");
}

fn row(tier: &str, older: bool) -> Row {
    Row {
        post: "P".into(),
        machine: "M".into(),
        feature: "drill".into(),
        tier: tier.into(),
        materials: vec![],
        older,
    }
}

#[test]
fn tier_rule_worse_wins_older_and_pending_set_nothing() {
    let s = |rows| Support {
        posts: vec!["P".into()],
        rows,
        lint: vec![],
    };
    assert_eq!(s(vec![]).tier("P", "drill"), ("Pending", 0));
    assert_eq!(
        s(vec![row("Gold", false), row("Bronze", false)])
            .tier("P", "drill")
            .0,
        "Bronze"
    );
    assert_eq!(
        s(vec![row("Gold", false), row("Borked", true)])
            .tier("P", "drill")
            .0,
        "Gold"
    );
    assert_eq!(
        s(vec![row("Pending", false)]).tier("P", "drill"),
        ("Pending", 1)
    );
    assert_eq!(s(vec![row("Native", false)]).tier("P", "3d").0, "Pending");
}

#[test]
fn not_ready_commands_say_so() {
    let (app, _) = app_with(b"");
    for (name, _) in NOT_READY {
        let t = content(&send(&app, &command(name, vec![]), 0));
        assert!(t.contains("not ready yet"), "{name}: {t}");
    }
    assert!(content(&send(&app, &command("bogus", vec![]), 0)).contains("do not know"));
}

#[test]
fn registered_commands_are_all_handled_and_none_is_unready() {
    let (app, _) = app_with(b"");
    let list = commands();
    for c in list.as_array().expect("array") {
        let name = c["name"].as_str().expect("name");
        assert!(
            !NOT_READY.iter().any(|(n, _)| *n == name),
            "{name} is registered but not ready"
        );
        let t = content(&send(&app, &command(name, vec![]), 0));
        assert!(
            !t.contains("do not know") && !t.contains("not ready"),
            "{name}: {t}"
        );
    }
}

#[test]
fn rate_limit_per_user_then_free_again() {
    let (app, _) = app_with(b"");
    let o = options(&[("control", json!("haas-ngc-mill")), ("code", json!("G1"))]);
    for _ in 0..10 {
        assert!(!content(&send(&app, &command("ncfact", o.clone()), 100)).contains("Too many"));
    }
    assert!(content(&send(&app, &command("ncfact", o.clone()), 101)).contains("Too many"));
    assert!(!content(&send(&app, &command("ncfact", o), 161)).contains("Too many"));
}

#[test]
fn autocomplete_lists_controls() {
    let (app, _) = app_with(b"");
    let req = json!({ "type": 4, "data": { "name": "ncfact",
        "options": [{ "name": "control", "type": 3, "value": "HAAS-ngc", "focused": true }] } });
    let r = send(&app, &req, 0);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert_eq!(v["type"], 8);
    let names: Vec<&str> = v["data"]["choices"]
        .as_array()
        .expect("list")
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert_eq!(names, ["haas-ngc-lathe", "haas-ngc-mill"]);
}
