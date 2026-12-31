//! A design with one face that cannot be read is rated, and is never "Ready to make"; the page
//! Make it refuses it by name (CamCraftLabs#1630).
//! Provenance: our own tests on our own test geometry.

#[allow(dead_code)] // the other test files use the rest
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

#[allow(dead_code)] // the other test files use the rest
mod schema_check;

use machinability::Settings;
use machinability::brep::UNREAD;
use machinability_plugin::list::Saved;
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::requirement::{Verdict, judge};
use machinability_plugin::{rate, whole};
use machinability_web::step::read_to_rate;

/// A block whose top lies `lift` mm off its own edges: with 0 it is a good block.
fn block(lift: f64) -> String {
    stepgen::saddle_block([20.0, 24.0, 20.0, 24.0], lift)
}

fn top(text: &str) -> (String, String) {
    let r = rate(text, &Settings::default(), &["Body1".to_string()], &[]).expect("rated");
    let cells = screen(&Saved::new(r.model, ""));
    let texts = cells.iter().filter_map(|(p, c)| match c {
        // A long text stands on several rows.
        Cell::Text(t) if !p.ends_with("/id") => Some((p.as_str(), t.as_str())),
        _ => None,
    });
    let texts: Vec<_> = texts.collect();
    let first = texts.iter().find(|(p, _)| *p == "/summary/0/label");
    let all: Vec<&str> = texts.iter().map(|(_, t)| *t).collect();
    (first.expect("top").1.to_string(), all.join(" "))
}

#[test]
fn the_panel_rates_the_part_and_says_that_the_face_is_not_checked() {
    let (answer, all) = top(&block(3.0));
    assert_eq!(answer, "Not ready: check incomplete");
    assert!(
        all.contains("ace 0 could not be read, so it is not checked"),
        "{all}"
    );
    // The same block with a good top is not held back by this.
    let (_, all) = top(&block(0.0));
    assert!(!all.contains("could not be read"), "{all}");
}

#[test]
fn a_ball_gets_a_rating() {
    for b in stepgen::whole::BOUNDS {
        let (_, all) = top(&stepgen::whole::ball([0.0; 3], 10.0, b));
        assert!(all.contains("lathe"), "{all}");
        assert!(!all.contains("not checked"), "{all}");
    }
}

#[test]
fn what_changes_or_plans_a_part_refuses_it_and_names_the_face() {
    let b = read_to_rate(&block(3.0)).expect("read");
    assert_eq!(b.faces[0].kind, UNREAD);
    let why = "Face 0 could not be read, so this does not work on the part.";
    assert_eq!(whole(&b), Err(why.to_string()));
    let answers = machinability::worksheet::Answers::default();
    let page =
        machinability_plugin::make_it::sheet(&block(3.0), "b", &Settings::default(), &answers);
    assert_eq!(page.err().as_deref(), Some(why));
    assert_eq!(whole(&read_to_rate(&block(0.0)).expect("read")), Ok(()));
}

/// No number of the whole part goes to the panel or to an agent, and no requirement passes on what
/// nobody looked at.
#[test]
fn no_score_and_no_passed_requirement_for_a_part_that_is_not_wholly_known() {
    let bodies = ["Body1".to_string()];
    let r = rate(&block(3.0), &Settings::default(), &bodies, &[]).expect("rated");
    schema_check::check("rate.schema.json", &r.reply);
    assert_eq!(r.reply["reply_format"], 2);
    assert_eq!(r.reply["unread"], serde_json::json!([0]));
    assert!(r.reply["score"].is_null() && r.reply["setups"].is_null());
    let calls = r.reply["findings"].as_array().expect("findings").iter();
    let calls: Vec<_> = calls.map(|f| f["fix_calls"].clone()).collect();
    assert!(
        calls.iter().all(|c| c == &serde_json::json!([])),
        "{calls:?}"
    );
    let (_, all) = top(&block(3.0));
    for word in ["easy", "Score", "setup:"] {
        assert!(!all.contains(word), "{word}: {all}");
    }
    assert!(all.contains("Not fully checked."), "{all}");

    let verdict = |line: &str| judge(line, &r.analysis).verdict;
    for line in [
        "score>=70 setups<=2 no \"cannot be made\"",
        "score>=70",
        "setups<=2",
        "no \"cannot be made\"",
        "no MACH-UNDERCUT",
    ] {
        assert_eq!(verdict(line), Verdict::NeedsReview, "{line}");
    }
    assert_eq!(verdict("no MACH-FACE-UNREAD"), Verdict::Failed);
    // The same block with a good top passes, in the first format.
    let r = rate(&block(0.0), &Settings::default(), &bodies, &[]).expect("rated");
    assert_eq!(r.reply["reply_format"], 1);
    assert_eq!(judge("setups<=2", &r.analysis).verdict, Verdict::Passed);
}
