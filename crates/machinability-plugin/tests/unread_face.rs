//! A design with one face that cannot be read is rated, and is never "Ready to make"; the page
//! Make it refuses it by name (CamCraftLabs#1630).
//! Provenance: our own tests on our own test geometry.

#[allow(dead_code)] // the other test files use the rest
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use machinability::Settings;
use machinability::brep::UNREAD;
use machinability_plugin::list::Saved;
use machinability_plugin::report::{Cell, screen};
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
