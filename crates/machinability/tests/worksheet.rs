//! The Make it page (CamCraftLabs#1295) on the five parts made for it: the order of work, the bar,
//! the numbers against the table and its sources, what stops the page, and its three forms.
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/make-it).

mod common;

use common::data;
use machinability::worksheet::{Answers, Line, Section, Sheet, make, page, stock, table, words};
use machinability::{Settings, reader};
use serde_json::Value;
use std::process::Command;

const PARTS: [&str; 5] = ["bracket", "spacer_block", "soft_jaw", "knob", "cover"];

fn sheet_of(path: &str, s: &Settings, a: &Answers) -> Sheet {
    let b = reader::load(&data(&format!("{path}.brep.json"))).expect("load");
    make("part", &b, s, a).expect("sheet")
}

fn sheet(part: &str) -> Sheet {
    let none = Answers::default();
    sheet_of(&format!("make-it/{part}"), &Settings::default(), &none)
}

fn of(part: &str, material: &str) -> Sheet {
    let s = Settings {
        material: material.into(),
        ..Settings::default()
    };
    sheet_of(&format!("make-it/{part}"), &s, &Answers::default())
}

fn ids(s: &Sheet) -> Vec<&str> {
    s.sections.iter().map(|x| x.id.as_str()).collect()
}

fn section<'a>(s: &'a Sheet, id: &str) -> &'a Section {
    s.sections.iter().find(|x| x.id == id).expect("section")
}

fn steps(s: &Sheet) -> Vec<&Line> {
    let lines = s.sections.iter().flat_map(|x| &x.lines);
    lines.filter(|l| l.step.is_some()).collect()
}

fn has(s: &Sheet, words: &str) -> bool {
    words::text(s, false).contains(words)
}

#[test]
fn each_part_has_a_whole_page() {
    for part in PARTS {
        let s = sheet(part);
        assert!(s.ready, "{part}");
        let all = ids(&s);
        let want = [
            "material", "start", "setup", "setup", "tools", "watch", "finish", "check", "unknown",
        ];
        let rest: Vec<&str> = all.iter().copied().filter(|i| *i != "other_way").collect();
        let one_side = part == "spacer_block";
        let extra = rest.iter().filter(|i| **i == "setup").count() - 2;
        assert_eq!(extra, usize::from(one_side), "{part}: {all:?}");
        for id in want {
            assert!(rest.contains(&id), "{part}: no {id}");
        }
        // The steps count through all clampings, and each line has its why.
        let numbers: Vec<usize> = steps(&s).iter().filter_map(|l| l.step).collect();
        assert_eq!(numbers, (1..=numbers.len()).collect::<Vec<_>>(), "{part}");
        for l in s.sections.iter().flat_map(|x| &x.lines) {
            assert!(!l.text.is_empty() && !l.why.is_empty(), "{part}: {l:?}");
        }
        // No text id is left where a text should be, and no number is broken.
        let text = words::text(&s, true);
        for bad in ["worksheet.", "NaN", "inf ", "{", "}"] {
            assert!(!text.contains(bad), "{part}: {bad}\n{text}");
        }
    }
}

#[test]
fn the_block_is_cut_from_the_top_and_its_rest_comes_off_last() {
    let s = sheet("soft_jaw");
    let steps = steps(&s);
    let at = |w: &str| {
        let found = steps.iter().position(|l| l.text.contains(w));
        found.unwrap_or_else(|| panic!("no step {w}"))
    };
    let order = [
        "Cut the top flat",
        "Cut the outline",
        "Mark each hole",
        "Holes of 9 mm (2 x)",
        "Holes of 15 mm (2 x): mill them 9 mm deep",
        "Cut off the rest of the block",
    ];
    let places: Vec<usize> = order.iter().map(|w| at(w)).collect();
    assert!(places.is_sorted(), "{places:?}");
    // The hole under a counterbore is no tap drill of a thread.
    assert!(!has(&s, "thread. If"), "{}", words::text(&s, false));
}

#[test]
fn the_outline_stays_above_the_jaws_and_the_drills_above_the_parallels() {
    for part in PARTS {
        let s = sheet(part);
        let below = stock::CLEAR - 0.5;
        assert!(below > 1.0);
        // At least 8 mm of the block sit in the jaws.
        let held = s.stock.foot - stock::CLEAR;
        assert!(held >= stock::HELD - 0.01, "{part}: {held}");
        // The longest drill tip past the part: a third of the widest drill and 1 mm.
        assert!(0.3 * 12.7 + 1.0 < s.stock.foot, "{part}");
    }
    // The skim, the height of the turned part and the depth of a tip, worked out by hand.
    let s = sheet("spacer_block");
    assert_eq!(s.stock.bar_in, Some([1.25, 1.25]));
    assert!(has(&s, "at most 1 mm"));
    assert!(has(&s, "down to 20.5 mm below the top"));
    // 31.75 - 0.5 = 31.25; the tip of a 6.5 mm drill: 20 + 1.95 + 1, and from the side 25 + 2.95.
    assert!(has(&s, "how high it stands now: about 31.2 mm"));
    assert!(has(&s, "tip is 22.9 mm") || has(&s, "tip is 23.0 mm"));
    assert!(has(&s, "tip is 27.9 mm") || has(&s, "tip is 28.0 mm"));
    assert!(has(&s, "back side in the drawing, 40 x 20 mm"));
    assert!(has(&s, "at least 5 mm free under the part"));
    assert!(has(&s, "Mark the top and one end with a pen first"));
}

#[test]
fn a_thread_waits_until_its_hole_is_open() {
    let s = sheet("knob");
    let steps = steps(&s);
    let at = |w: &str| steps.iter().position(|l| l.text.contains(w)).expect("step");
    assert!(at("M6 x 1") > at("Cut off the rest of the block"));
    // Its size is not one to try a screw in, and a round part counts to its full size.
    assert!(!has(&s, "Try the screw"));
    assert!(has(&s, "40 x 40 mm over the sides"));
    // The soft jaws are said before anything is bought or cut.
    let start = &section(&s, "start").lines;
    assert!(start.iter().any(|l| l.text.contains("soft jaws")));
}

#[test]
fn the_page_says_when_the_jaws_touch_little_and_what_is_under_a_pocket() {
    assert!(has(&sheet("bracket"), "Both jaws touch only 22 mm"));
    assert!(!has(&sheet("cover"), "Both jaws touch only"));
    assert!(has(&sheet("cover"), "not under the pocket"));
    assert!(!has(&sheet("bracket"), "not under the pocket"));
}

#[test]
fn the_speeds_are_half_of_the_sources_and_no_faster_than_the_machine() {
    // RedLine p. 216: 200 ft/min and 0.002 in per tooth for low carbon steel and a 1/2 in tool.
    let s = of("spacer_block", "steel-1018");
    let mill = &section(&s, "tools").lines[0];
    let full = 12.0 * 200.0 / (std::f64::consts::PI * 0.5);
    let rpm = mill.rpm.expect("rpm");
    assert!(rpm <= full / 2.0 && rpm > full / 2.0 - 10.0, "{rpm}");
    let feed = rpm * 4.0 * 0.002 * 25.4;
    assert_eq!(mill.feed_mm_min, Some(feed.round()));
    assert!(mill.source.as_ref().is_some_and(|x| x.contains("p. 216")));
    // A quarter of the 1.0 D that the source allows in a slot.
    assert!(has(&s, "3.2 mm deep. No deeper"));
    // Without coolant the drill feeds slower, and the line about it goes.
    let dry = Settings {
        coolant: machinability::coolant::Coolant::Dry,
        ..Settings::default()
    };
    let none = Answers::default();
    let dry = sheet_of("make-it/bracket", &dry, &none);
    let drill = |s: &Sheet| section(s, "tools").lines[2].feed_mm_min.expect("feed");
    let (wet, slow) = (drill(&sheet("bracket")), drill(&dry));
    assert!((slow / wet - 0.6).abs() < 0.02, "{slow} {wet}");
    assert!(!has(&dry, "coolant that runs"));
    // Stainless steel is not cut dry: a slower feed only rubs.
    let s = of("cover", "stainless-304");
    assert!(has(&s, "only with coolant that runs") && !has(&s, "0.6"));
}

#[test]
fn a_number_without_a_source_is_not_given() {
    // No page that was opened gives a depth of cut for acetal.
    let s = of("cover", "acetal");
    let ask = "Until you have it, do not cut.";
    let start = &section(&s, "start").lines;
    assert!(start.iter().any(|l| l.text.contains(ask)), "{start:?}");
    assert!(!has(&s, "Every layer"));
    assert!(!has(&of("cover", "brass-c360"), ask));
    // A material that is not in the short list: no speed, no bar, no finish of its own.
    let s = of("cover", "titanium-6al4v");
    let tools = &section(&s, "tools").lines;
    assert!(tools.iter().all(|l| l.rpm.is_none()), "{tools:?}");
    assert!(tools[0].text.contains("look up its speed and feed"));
    assert_eq!(s.stock.bar_in, None);
    // Every number of the table says where it is from.
    for (id, row) in table::table().expect("table").materials {
        for source in [&row.mill.source, &row.drill_source, &row.reason_source] {
            assert!(source.contains("https://"), "{id}: {source}");
        }
        assert_eq!(
            row.mill.slot_depth.is_some(),
            row.mill.slot_source.is_some()
        );
        let bars = row.bars.map(|b| b.source);
        assert!(bars.is_none_or(|b| b.contains("pp.")), "{id}");
    }
}

#[test]
fn the_three_questions_pick_the_material() {
    let ask = |load, wet, slide| {
        let a = Answers { load, wet, slide };
        sheet_of("make-it/bracket", &Settings::default(), &a).material
    };
    let (yes, no) = (Some(true), Some(false));
    assert_eq!(ask(no, no, no), "aluminum-6061");
    assert_eq!(ask(yes, no, no), "steel-1018");
    assert_eq!(ask(yes, None, None), "steel-1018");
    assert_eq!(ask(yes, yes, no), "stainless-304");
    assert_eq!(ask(no, None, yes), "acetal");
    assert_eq!(ask(yes, no, yes), "brass-c360");
}

#[test]
fn what_cannot_be_made_or_held_stops_the_page() {
    let none = Answers::default();
    let small = Settings {
        vise_width: 30.0,
        ..Settings::default()
    };
    let stopped = [
        // A sharp inside corner: no end mill cuts it.
        sheet_of("parts/sharp_corner", &Settings::default(), &none),
        // The block is wider than the vise opens.
        sheet_of("make-it/bracket", &small, &none),
        // A pin of 80 mm: too deep for an end mill beside it.
        sheet_of("other-ways/turned_pin", &Settings::default(), &none),
    ];
    for s in &stopped {
        assert!(!s.ready);
        assert!(steps(s).is_empty());
        let all = ids(s);
        assert!(all.contains(&"fix_first") && all.contains(&"unknown"));
        assert!(!all.contains(&"tools"), "{all:?}");
        // Nobody buys a bar for it yet.
        assert_eq!(section(s, "material").lines.len(), 1);
        assert!(!section(s, "fix_first").lines.is_empty());
    }
    assert!(has(&stopped[1], "opens 30.0 mm"));
    assert!(has(&stopped[2], "too high for this page"));
}

#[test]
fn another_way_is_said_first() {
    let none = Answers::default();
    let s = sheet_of("other-ways/l_bracket", &Settings::default(), &none);
    assert_eq!(ids(&s)[0], "other_way");
    assert!(section(&s, "other_way").lines[0].text.contains("bend"));
    assert!(has(&s, "the way with a mill"));
    assert!(has(
        &sheet("bracket"),
        "take a plate that is larger all round"
    ));
    assert!(!ids(&sheet("cover")).contains(&"other_way"));
}

#[test]
fn the_page_promises_nothing_and_says_what_it_does_not_know() {
    for part in PARTS {
        let s = sheet(part);
        let all = ids(&s);
        let at = |id: &str| all.iter().position(|i| *i == id).expect("section");
        // The run in the air stands before the first step, not after the last.
        assert!(at("start") < at("setup"), "{part}");
        for w in [
            "first in the air",
            "if it moves, do not start",
            "the condition of your machine",
            "the real size of your bar",
            "how hard your vise holds",
            "does not promise that the part holds or that a program is safe",
        ] {
            assert!(has(&s, w), "{part}: {w}");
        }
        let text = words::text(&s, true).to_lowercase();
        for w in ["guarantee", "is safe to", "will hold", "cannot come loose"] {
            assert!(!text.contains(w), "{part}: {w}");
        }
    }
}

#[test]
fn the_html_page_is_one_file_with_closed_whys_and_drawn_jaws() {
    for part in PARTS {
        let s = sheet(part);
        let html = page::html(&s, None);
        assert!(!html.contains("<script") && !html.contains(" src="));
        assert!(!html.contains("<details open"));
        // CamCraftLabs#1106: each text can get the marks of a right-to-left page.
        assert!(findings::bidi::unmarked(&html).is_empty(), "{part}");
        let lines: usize = s.sections.iter().map(|x| x.lines.len()).sum();
        assert_eq!(html.matches("<details>").count(), lines, "{part}");
        assert!(html.contains("@media print"));
        // The block and the two jaws are drawn; a hold with soft jaws has no picture of them.
        let drawn = if part == "knob" { 1 } else { 2 };
        let more = usize::from(part == "spacer_block");
        assert_eq!(html.matches("<svg").count(), drawn + more, "{part}");
    }
}

/// The page carries a machine-translation notice when its caller gives one (CamCraftLabs#1690):
/// the plugin hands over the sentence of `plugin_panel::notice` for an unreviewed language, and
/// the page keeps it in English, in its own paragraph under the heading.
#[test]
fn the_page_carries_a_notice_when_its_caller_gives_one() {
    let s = sheet("knob");
    let plain = page::html(&s, None);
    assert!(!plain.contains("class=\"notice\""), "no notice without one");
    let notice = "Machine translation, not reviewed by a native speaker. Mistakes are possible.";
    let html = page::html(&s, Some(notice));
    assert!(html.contains("<p class=\"notice\" dir=\"ltr\">"), "{html}");
    assert!(html.contains(notice), "{html}");
    assert!(
        html.find("<h1>").expect("a heading") < html.find("class=\"notice\"").expect("a notice"),
        "{html}"
    );
    assert!(
        findings::bidi::unmarked(&html).is_empty(),
        "the notice passes the bidi marks"
    );
}

fn cli(args: &[&str]) -> (bool, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .output()
        .expect("run machinability");
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn the_command_writes_text_json_and_html() {
    let part = data("make-it/cover.brep.json");
    let (ok, text, err) = cli(&["make", &part]);
    assert!(ok, "{err}");
    assert!(text.starts_with("Make it: cover\n"), "{text}");
    assert!(!text.contains("Why?"));
    let (_, whys, _) = cli(&["make", &part, "--why"]);
    assert!(whys.contains("Why?") && whys.contains("Source: "));
    let (ok, json, _) = cli(&[
        "make", &part, "--wet", "yes", "--load", "yes", "--format", "json",
    ]);
    assert!(ok);
    let v: Value = serde_json::from_str(&json).expect("json");
    assert_eq!(v["schema"], "machinability-worksheet/1");
    assert_eq!(v["material"], "stainless-304");
    assert_eq!(v["ready"], true);
    assert!(v["sections"].as_array().is_some_and(|x| x.len() == 9));
    let (_, html, _) = cli(&["make", &part, "--format", "html"]);
    assert!(html.starts_with("<!DOCTYPE html>"));
    for (args, want) in [
        (vec!["--wet", "maybe"], "--wet: say yes or no"),
        (vec!["--wet", "yes", "--material", "acetal"], "not both"),
        (vec!["--format", "pdf"], "pdf"),
        (vec!["--nothing"], "--nothing"),
    ] {
        let mut all = vec!["make", part.as_str()];
        all.extend(args);
        let (ok, _, err) = cli(&all);
        assert!(!ok && err.contains(want), "{all:?}: {err}");
    }
}
