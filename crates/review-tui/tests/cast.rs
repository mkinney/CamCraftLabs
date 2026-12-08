//! The committed demo cast (CamCraftLabs#31): a well-formed asciinema v2
//! recording of the TUI over the recorded fixture set, showing the queue, the
//! dry run and the exact `Maintainer:` line, down to the 40-digit head sha.
//! Re-record it with `scripts/record-demo.py` (docs/review-tui.md, section 4).

use std::path::Path;

#[test]
fn the_demo_cast_is_a_v2_recording_with_the_sign_line() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("demo/review-tui.cast");
    let text = std::fs::read_to_string(&path).expect("read the cast");
    let mut lines = text.lines();
    let header: serde_json::Value =
        serde_json::from_str(lines.next().expect("a cast starts with its header"))
            .expect("the header is JSON");
    assert_eq!(header["version"], 2, "asciinema v2");
    assert!(header["width"].as_u64().unwrap_or(0) >= 60);
    let mut out = String::new();
    let mut last = f64::MIN;
    let mut events = 0;
    for l in lines {
        if l.trim().is_empty() {
            continue;
        }
        let e: serde_json::Value =
            serde_json::from_str(l).unwrap_or_else(|e| panic!("cast line `{l}`: {e}"));
        let t = e[0].as_f64().expect("the time of an event");
        assert!(t >= last, "the times of a cast do not go back");
        last = t;
        assert_eq!(e[1], "o", "the recorder writes output events only");
        out.push_str(e[2].as_str().expect("the text of an event"));
        events += 1;
    }
    assert!(events > 10, "a recording with a few events is not a demo");
    assert!(out.contains("Queue:"), "the queue is shown");
    assert!(out.contains("DRY RUN"), "the sign is a dry run");
    // The dry-run line, exact: `Maintainer: #<pr> · <40-digit head> · approve · "<words>" · <date>`.
    // The confirmation pane and the exit log both carry it; every occurrence
    // must be the exact line, down to the full head sha (N1: a short sha in a
    // re-recording must not pass).
    let text = strip_ansi(&out);
    let mut found = 0;
    let mut at = 0;
    while let Some(i) = text[at..].find("Maintainer: #") {
        let after = &text[at + i + "Maintainer: #".len()..];
        let (pr, after) = after
            .split_once(" · ")
            .unwrap_or_else(|| panic!("the line carries the pr: {after}"));
        assert!(
            !pr.is_empty() && pr.bytes().all(|b| b.is_ascii_digit()),
            "the pr is a number: {after}"
        );
        let (head, after) = after
            .split_once(" · ")
            .unwrap_or_else(|| panic!("the line carries the head: {after}"));
        assert_eq!(head.len(), 40, "the full head sha is on the line: {after}");
        assert!(
            head.bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "the head is a lower-case sha: {after}"
        );
        assert!(after.starts_with("approve · \""), "the line: {after}");
        found += 1;
        at += i + "Maintainer: #".len();
    }
    assert!(found > 0, "the exact line is printed");
    assert!(last < 180.0, "a demo, not a session: {last}s");
}

/// Removes the ANSI escape sequences of the terminal rendering, so the lines
/// under them can be parsed.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.peek() {
            // CSI: ESC [ parameters ... final byte.
            Some('[') => {
                chars.next();
                for c2 in chars.by_ref() {
                    if ('@'..='~').contains(&c2) {
                        break;
                    }
                }
            }
            // Any other escape: ESC plus one character.
            Some(_) => {
                chars.next();
            }
            None => {}
        }
    }
    out
}
