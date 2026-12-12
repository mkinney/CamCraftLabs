//! The replay window (CamCraftLabs#378, audit S4): a request with a good signature is refused
//! when its signed timestamp is more than `MAX_SKEW` from this host's clock.

use std::sync::atomic::Ordering;

use serde_json::json;

use crate::MAX_SKEW;
use crate::tests::{NOW, TS, app_with, command, options, sign, sign_at};

#[test]
fn a_replayed_request_is_refused_when_it_is_old() {
    let (app, calls) = app_with(b"%\nO0001\nG90 G54\nM30\n%\n");
    let mut c = command(
        "nclint",
        options(&[("file", json!("a1")), ("control", json!("haas-ngc-mill"))]),
    );
    c["data"]["resolved"] = json!({ "attachments": { "a1": {
        "url": "https://cdn.discordapp.com/attachments/1/2/p.nc", "size": 24, "filename": "p.nc" } } });
    let text = c.to_string();
    let sig = sign(&text);
    let at = |now: u64| app.handle(Some(&sig), Some(TS), text.as_bytes(), now);
    assert_eq!(at(NOW).status, 200);
    assert_eq!(at(NOW + MAX_SKEW).status, 200, "the last second");
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    // The same bytes and the same good signature, captured and sent again later.
    for later in [MAX_SKEW + 1, 86_400] {
        let r = at(NOW + later);
        assert_eq!(r.status, 401, "{later} s later");
        assert!(r.body.contains("timestamp"), "{}", r.body);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2, "a replay runs no command");
}

#[test]
fn a_timestamp_from_the_future_or_not_a_number_is_refused() {
    let (app, _) = app_with(b"");
    let ping = r#"{"type":1}"#;
    let status = |ts: &str| {
        app.handle(Some(&sign_at(ts, ping)), Some(ts), ping.as_bytes(), NOW)
            .status
    };
    assert_eq!(status(&(NOW + MAX_SKEW).to_string()), 200);
    assert_eq!(status(&(NOW + MAX_SKEW + 1).to_string()), 401);
    for ts in ["", "now", "-1700000000", "1700000000.5", "0"] {
        assert_eq!(status(ts), 401, "{ts:?}");
    }
    assert_eq!(status(&"9".repeat(40)), 401);
}

#[test]
fn the_age_is_checked_before_the_body_is_parsed() {
    let (app, _) = app_with(b"");
    let sig = sign("not json");
    let status = |now| app.handle(Some(&sig), Some(TS), b"not json", now).status;
    assert_eq!(status(NOW), 400, "fresh: the body is parsed");
    assert_eq!(status(NOW + MAX_SKEW + 1), 401, "old: it is not");
}
