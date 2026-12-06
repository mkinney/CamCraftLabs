//! /nclint tests: signed requests with an attachment in, the reply out. The download is a
//! stub that counts its calls.

use std::sync::atomic::Ordering;

use serde_json::{Value, json};

use crate::tests::{app_with, command, content, options, send};

fn nclint_request(url: &str, size: u64, control: &str) -> Value {
    let mut c = command(
        "nclint",
        options(&[("file", json!("a1")), ("control", json!(control))]),
    );
    c["data"]["resolved"] =
        json!({ "attachments": { "a1": { "url": url, "size": size, "filename": "part`1.nc" } } });
    c
}

const CDN: &str = "https://cdn.discordapp.com/attachments/1/2/part1.nc";

#[test]
fn nclint_reports_findings_in_the_shared_form() {
    // Haas NGC rule 01: a whole X value without a decimal point.
    let (app, calls) = app_with(b"%\nO0001\nG90 G54\nG01 X10 Y5. F100.\nM30\n%\n");
    let t = content(&send(&app, &nclint_request(CDN, 40, "haas-ngc-mill"), 0));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(t.contains("HAAS-NGC-MILL-01"), "{t}");
    assert!(
        t.contains("why:") && t.contains("source:") && t.contains("suggestion:"),
        "{t}"
    );
    assert!(t.contains("`part1.nc`") && !t.contains("part`1"), "{t}");
    assert!(t.contains("not kept"), "{t}");
    assert!(t.ends_with("check your control's manual."), "{t}");
}

#[test]
fn nclint_clean_program_is_not_called_safe() {
    let (app, _) = app_with(b"%\nO0001\nG90 G54\nM30\n%\n");
    let t = content(&send(&app, &nclint_request(CDN, 20, "haas-ngc-mill"), 0));
    assert!(
        t.contains("no findings") && t.contains("not a proof"),
        "{t}"
    );
}

#[test]
fn nclint_never_fetches_foreign_hosts_or_big_files() {
    let (app, calls) = app_with(b"G1 X1.\n");
    let t = content(&send(
        &app,
        &nclint_request("https://evil.example/x.nc", 10, "haas-ngc-mill"),
        0,
    ));
    assert!(t.contains("Discord itself hosts"), "{t}");
    let t = content(&send(
        &app,
        &nclint_request(
            "https://cdn.discordapp.com.evil.example/x",
            10,
            "haas-ngc-mill",
        ),
        0,
    ));
    assert!(t.contains("Discord itself hosts"), "{t}");
    let t = content(&send(
        &app,
        &nclint_request(CDN, 10_000_000, "haas-ngc-mill"),
        0,
    ));
    assert!(t.contains("too large"), "{t}");
    let t = content(&send(&app, &nclint_request(CDN, 10, "no-such-control"), 0));
    assert!(t.contains("No lint rules"), "{t}");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "nothing was downloaded");
}

#[test]
fn nclint_refuses_other_cam_output_and_binary_files() {
    let (app, calls) = app_with(b"(Post processor: Fusion 360)\nG1 X10 F100\n");
    let t = content(&send(&app, &nclint_request(CDN, 40, "haas-ngc-mill"), 0));
    assert!(
        t.contains("another CAM product") && t.contains("did not keep it"),
        "{t}"
    );
    assert!(!t.contains("HAAS-NGC"), "{t}");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let (app, _) = app_with(&[0, 159, 146, 150]);
    let t = content(&send(&app, &nclint_request(CDN, 4, "haas-ngc-mill"), 0));
    assert!(t.contains("not text"), "{t}");
}
