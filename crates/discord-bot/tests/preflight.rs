//! The checks before the test-server run: the command list fits Discord's registration
//! limits, and `preflight` tells a real endpoint (refuses bad signatures) from a wrong one.
//! Local sockets only; nothing is deployed and Discord is not called.

use std::sync::Arc;

use discord_bot::preflight::{endpoint, registration_problems};
use discord_bot::{App, Fetch, PublicKey, commands, server};
use serde_json::json;

struct Never;
impl Fetch for Never {
    fn fetch(&self, _: &str, _: usize) -> Result<Vec<u8>, String> {
        Err("no downloads in this test".into())
    }
}

#[test]
fn the_registered_commands_fit_discords_limits() {
    assert_eq!(registration_problems(&commands()), Vec::<String>::new());
}

#[test]
fn each_broken_limit_is_named() {
    let long = "x".repeat(101);
    let choices: Vec<_> = (0..26)
        .map(|i| json!({"name": format!("c{i}"), "value": "v"}))
        .collect();
    let bad = json!([
        {"name": "Ncfact", "description": "ok"},
        {"name": "ok", "description": long},
        {"name": "order", "description": "d", "options": [
            {"type": 3, "name": "a", "description": "d", "required": false},
            {"type": 3, "name": "b", "description": "d", "required": true}
        ]},
        {"name": "many", "description": "d", "options": [
            {"type": 3, "name": "pick", "description": "d", "choices": choices}
        ]},
        {"name": "sub", "description": "d", "options": [
            {"type": 1, "name": "inner", "description": "", "options": []}
        ]},
        {"name": "ok", "description": "again"}
    ]);
    let p = registration_problems(&bad).join("\n");
    for want in [
        "/Ncfact: name",
        "/ok: description has 101 characters",
        "/order b: a required option after an optional one",
        "/many pick: 26 choices",
        "/sub inner: description has 0 characters",
        "/ok: registered twice",
    ] {
        assert!(p.contains(want), "missing `{want}` in:\n{p}");
    }
    let opts: Vec<_> = (0..26)
        .map(|i| json!({"type": 3, "name": format!("o{i}"), "description": "d"}))
        .collect();
    let p = registration_problems(&json!([{"name": "wide", "description": "d", "options": opts}]));
    assert_eq!(p, vec!["/wide: 26 options, more than 25".to_string()]);
}

#[test]
fn preflight_passes_the_bot_and_fails_anything_else() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Any valid public key will do: the preflight never holds the private key.
    let sk = ed25519_dalek::SigningKey::from_bytes(&[5u8; 32]);
    let hex: String = sk
        .verifying_key()
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let key = PublicKey::from_hex(&hex).expect("key");
    let app = Arc::new(App::load(&root, Some(key), Box::new(Never)).expect("load"));
    let srv = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let port = srv.server_addr().to_ip().expect("ip").port();
    let t = {
        let (a, s) = (app.clone(), srv.clone());
        std::thread::spawn(move || server::serve(&a, &s))
    };

    let lines = endpoint(&format!("http://127.0.0.1:{port}/interactions")).expect("bot passes");
    assert_eq!(
        lines,
        vec![
            "ok: unsigned ping refused with 401",
            "ok: ping with a wrong signature refused with 401"
        ]
    );
    // The wrong path answers 404: Discord would refuse that URL, and so does the preflight.
    let e = endpoint(&format!("http://127.0.0.1:{port}/wrong")).expect_err("wrong path");
    assert!(e.contains("answered 404, not 401"), "{e}");
    srv.unblock();
    t.join().expect("server thread");

    // A server that accepts everything (no signature check) fails.
    let open = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let oport = open.server_addr().to_ip().expect("ip").port();
    let o = {
        let s = open.clone();
        std::thread::spawn(move || {
            if let Ok(r) = s.recv() {
                let _ = r.respond(tiny_http::Response::from_string(r#"{"type":1}"#));
            }
        })
    };
    let e = endpoint(&format!("http://127.0.0.1:{oport}/interactions")).expect_err("open server");
    assert!(
        e.contains("unsigned ping: the endpoint answered 200, not 401"),
        "{e}"
    );
    o.join().expect("open thread");
    drop(open);

    // Nothing listening: a clean error that does not echo the URL.
    let e = endpoint(&format!("http://127.0.0.1:{oport}/interactions")).expect_err("closed");
    assert!(
        e.contains("cannot be reached") && !e.contains("127.0.0.1"),
        "{e}"
    );
}

#[test]
fn preflight_wants_https_for_a_public_host() {
    let e = endpoint("http://example.invalid/interactions").expect_err("plain http");
    assert!(e.contains("https://"), "{e}");
}
