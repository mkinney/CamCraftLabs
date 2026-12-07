//! Tests that pin the limits the bot claims: size on the bytes, NUL bytes, the 2000
//! character cut, no parsed mentions, and the per-server request limit.

use serde_json::{Value, json};

use crate::reply::{Reply, clip};
use crate::tests::{app_with, command, content, options, send};
use crate::{MAX_BYTES, tests};

const CDN: &str = "https://cdn.discordapp.com/attachments/1/2/part1.nc";

fn nclint(size: u64) -> Value {
    let mut c = command(
        "nclint",
        options(&[("file", json!("a1")), ("control", json!("haas-ngc-mill"))]),
    );
    c["data"]["resolved"] =
        json!({ "attachments": { "a1": { "url": CDN, "size": size, "filename": "p.nc" } } });
    c
}

#[test]
fn size_is_checked_again_on_the_downloaded_bytes() {
    // The request says 10 bytes; the download is one byte over the limit.
    let (app, calls) = app_with(&vec![b'G'; MAX_BYTES + 1]);
    let t = content(&send(&app, &nclint(10), 0));
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(t.contains("too large"), "{t}");
    assert!(!t.contains("finding"), "{t}");
}

#[test]
fn a_file_with_a_nul_byte_is_refused() {
    let (app, _) = app_with(b"%\nO0001\nG90\0 G54\nM30\n%\n");
    let t = content(&send(&app, &nclint(24), 0));
    assert!(t.contains("not text"), "{t}");
    assert!(!t.contains("finding"), "{t}");
}

#[test]
fn long_answers_are_cut_at_a_line_end_under_2000_characters() {
    let text: String = (0..300).map(|i| format!("line number {i}\n")).collect();
    assert!(text.chars().count() > 3000);
    let out = clip(&text);
    assert!(out.chars().count() <= 2000, "{}", out.chars().count());
    assert!(out.ends_with("(cut: the answer was too long)"), "{out}");
    let body = out.trim_end_matches("\n... (cut: the answer was too long)");
    assert!(
        body.ends_with(|c: char| c.is_ascii_digit()),
        "cut mid-line: {body}"
    );
    // Short text is unchanged.
    assert_eq!(clip("short"), "short");
    // The cut also holds through the reply JSON.
    let v = Reply::new(text).to_json();
    assert!(
        v["data"]["content"]
            .as_str()
            .is_some_and(|c| c.chars().count() <= 2000)
    );
}

#[test]
fn replies_parse_no_mentions() {
    let v = Reply::new("@everyone <@123>").visible(true).to_json();
    assert_eq!(v["data"]["allowed_mentions"]["parse"], json!([]));
    let (app, _) = app_with(b"");
    let r = send(&app, &command("ncfact", options(&[])), 0);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert_eq!(v["data"]["allowed_mentions"]["parse"], json!([]));
}

fn from_user(u: usize) -> Value {
    let mut c = command("formula", options(&[]));
    c["member"]["user"]["id"] = json!(format!("user{u}"));
    c
}

#[test]
fn a_server_gets_60_requests_a_minute_and_the_61st_is_refused() {
    let (app, _) = app_with(b"");
    for u in 0..60 {
        let t = content(&send(&app, &from_user(u), 5));
        assert!(!t.contains("Too many"), "call {u}: {t}");
    }
    let t = content(&send(&app, &from_user(60), 5));
    assert!(t.contains("Too many requests"), "{t}");
    // A different server is not affected, and the window frees the slots.
    let mut other = from_user(61);
    other["guild_id"] = json!("g2");
    assert!(!content(&send(&app, &other, 5)).contains("Too many"));
    assert!(!content(&send(&app, &from_user(62), 66)).contains("Too many"));
}

#[test]
fn a_call_refused_by_the_server_limit_does_not_use_a_user_slot() {
    let (app, _) = app_with(b"");
    for u in 0..60 {
        content(&send(&app, &from_user(u), 5));
    }
    // user "late" is refused 20 times by the server limit ...
    for _ in 0..20 {
        let mut c = from_user(99);
        c["member"]["user"]["id"] = json!("late");
        assert!(content(&send(&app, &c, 5)).contains("Too many"));
    }
    // ... and in another server it still has all its own slots.
    let mut c = from_user(99);
    c["member"]["user"]["id"] = json!("late");
    c["guild_id"] = json!("g3");
    assert!(!content(&send(&app, &c, 6)).contains("Too many"));
    let _ = tests::sign;
}
