//! The real network code against fake servers on 127.0.0.1: the attachment download and the
//! follow-up edit. Nothing leaves this computer.

mod common;

use common::{Answer, Fake};
use discord_bot::Fetch;
use discord_bot::https::{HttpsFetch, HttpsFollowup};
use discord_bot::jobs::Followup;
use serde_json::json;

fn cdn() -> Fake {
    Fake::start(|_, path| match path {
        "/ok" => Answer::ok("hello"),
        "/big" => Answer::ok(vec![b'x'; 300]),
        "/redir" => Answer::redirect("/ok"),
        _ => Answer::status(404),
    })
}

#[test]
fn download_reads_an_allowed_host_and_refuses_the_rest() {
    let fake = cdn();
    let host = fake.host();
    let f = HttpsFetch::local(&[host.as_str()]);
    let url = |p: &str| format!("http://{host}{p}");

    assert_eq!(f.fetch(&url("/ok"), 100), Ok(b"hello".to_vec()));
    let e = f.fetch(&url("/big"), 100).expect_err("too big");
    assert!(e.contains("larger than 100"), "{e}");
    let e = f.fetch(&url("/redir"), 100).expect_err("redirect");
    assert!(e.contains("302"), "a redirect is not followed: {e}");
    let e = f.fetch(&url("/gone"), 100).expect_err("404");
    assert!(e.contains("404"), "{e}");
    assert!(
        !e.contains("127.0.0.1") && !e.contains("/gone"),
        "no URL in an error: {e}"
    );

    let before = fake.requests().len();
    for bad in [
        format!("http://localhost:{}/ok", fake.port),
        format!("http://user@{host}/ok"),
        format!("ftp://{host}/ok"),
    ] {
        let e = f.fetch(&bad, 100).expect_err("host not allowed");
        assert!(e.contains("not allowed"), "{bad}: {e}");
    }
    assert_eq!(
        fake.requests().len(),
        before,
        "no request left for a bad host"
    );
}

#[test]
fn the_real_downloader_is_https_and_discord_only() {
    let f = HttpsFetch::discord();
    for bad in [
        "http://cdn.discordapp.com/a",
        "https://evil.example/a",
        "https://cdn.discordapp.com.evil.example/a",
        "https://cdn.discordapp.com@evil.example/a",
        "https://discord.com/a",
    ] {
        let e = f.fetch(bad, 10).expect_err(bad);
        assert!(e.contains("not allowed"), "{bad}: {e}");
    }
}

#[test]
fn a_closed_port_is_a_clean_error_without_the_url() {
    let port = {
        let fake = cdn();
        fake.port
    };
    let host = format!("127.0.0.1:{port}");
    let e = HttpsFetch::local(&[host.as_str()])
        .fetch(&format!("http://{host}/ok"), 10)
        .expect_err("closed");
    assert!(!e.contains("127.0.0.1"), "{e}");
}

#[test]
fn followup_edits_the_first_answer_and_keeps_the_token_out_of_errors() {
    let fake = Fake::start(|_, path| {
        if path.contains("/missing/") {
            Answer::status(404)
        } else {
            Answer::ok("{}")
        }
    });
    let f = HttpsFollowup::local(&format!("http://{}/api/v10/", fake.host()));
    let body = json!({ "content": "done", "allowed_mentions": { "parse": [] } });
    f.edit_original("1234567890", "tok.en-1_x", &body)
        .expect("sent");
    let log = fake.requests();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].0, "PATCH");
    assert_eq!(
        log[0].1,
        "/api/v10/webhooks/1234567890/tok.en-1_x/messages/@original"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&log[0].2).expect("json"),
        body
    );

    let e = f
        .edit_original("1234567890", "missing", &body)
        .expect_err("404");
    // "missing" is the token here, so the fake answers 404.
    assert!(e.contains("404") && !e.contains("missing"), "{e}");
    for (id, tok) in [("12/3", "t"), ("1", "../x"), ("1", "a?b")] {
        assert!(f.edit_original(id, tok, &body).is_err(), "{id} {tok}");
    }
    assert_eq!(fake.requests().len(), 2, "a bad id sends no request");
}
