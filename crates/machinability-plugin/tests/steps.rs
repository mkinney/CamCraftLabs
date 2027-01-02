//! The answer on top and the tab Fix (CamCraftLabs#1386) on real parts: the counts of the demo
//! part, one step at a time, plain places, whole rows, and a plain line for a button that cannot
//! work.

use machinability::Settings;
use machinability_plugin::list::{Model, Saved};
use machinability_plugin::panel::WIDTH;
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::steps::{self, BACK, NEXT, OTHER, Steps, WHY, follow, lines, make};
use plugin_panel::steps::INDENTED;
use std::collections::BTreeMap;

fn part(name: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn rated(name: &str, s: &Settings) -> Model {
    let bodies = ["Part".to_string()];
    machinability_plugin::rate(&part(name), s, &bodies, &[])
        .unwrap()
        .model
}

fn demo() -> Model {
    rated("machinability_demo", &Settings::default())
}

fn saved(model: Model) -> Saved {
    Saved::new(model, "")
}

/// The rows of `table`, by row number.
fn rows(s: &Saved, table: &str) -> Vec<String> {
    let mut out = BTreeMap::new();
    for (path, cell) in screen(s) {
        let row = path
            .strip_prefix(&format!("/{table}/"))
            .and_then(|r| r.strip_suffix("/text").or(r.strip_suffix("/label")));
        if let (Some(k), Cell::Text(t)) = (row, cell) {
            out.insert(k.parse::<usize>().unwrap(), t);
        }
    }
    out.into_values().collect()
}

fn text(steps: &Steps) -> String {
    let all: Vec<String> = lines(steps, 0).into_iter().map(|(_, t)| t).collect();
    all.join("\n")
}

/// Prints the tab Fix of the demo part, step by step: `cargo test -p machinability-plugin --test
/// steps -- --ignored --nocapture print`.
#[test]
#[ignore = "prints the panel for a person to read"]
fn print() {
    let mut s = saved(demo());
    loop {
        for why in [false, true] {
            println!("{}", "-".repeat(WIDTH));
            for table in ["summary", "step"] {
                rows(&s, table).iter().for_each(|r| println!("{r}"));
            }
            let steps = s.model.steps.as_mut().unwrap();
            println!("[{:?}]", steps.now().map(|x| x.ways.len()));
            let _ = steps.press(WHY);
            if why && steps.press(NEXT).is_err() {
                return;
            }
        }
    }
}

#[test]
fn the_demo_part_has_two_to_fix_and_six_to_consider() {
    let s = saved(demo());
    let top = rows(&s, "summary");
    assert_eq!(top[0], "Can't be made yet");
    assert_eq!(top[1], "2 to fix, 6 to consider");
    let steps = s.model.steps.as_ref().unwrap();
    assert_eq!((steps.must, steps.list.len()), (16, 8));
    assert_eq!(steps.list[0].rule_id, "MACH-SHARP-CORNER");
    assert!(steps.list[0].to_fix && steps.list[1].to_fix && !steps.list[2].to_fix);
    // The first step says what, why, where and what the button does.
    let first = text(steps);
    for part in [
        "Step 1 of 8",
        "Sharp inside corner, 12 places.",
        "Why: ",
        "Where: ",
    ] {
        assert!(first.contains(part), "{part}: {first}");
    }
    let button = steps::say(&s.model);
    assert!(
        button.starts_with("Fix this: rounds 8 corners with R3.9."),
        "{button}"
    );
    assert!(button.contains("4 corners stay"), "{button}");
}

/// The fix of one step must not make a step before it worse: the wall is set before the slot
/// beside it is widened.
#[test]
fn a_step_comes_after_the_one_that_it_could_undo() {
    let parts = [demo(), rated("deep_slot", &Settings::default())];
    for (first, then) in make::PAIRS {
        let mut seen = 0;
        for part in &parts {
            let list = &part.steps.as_ref().unwrap().list;
            let at = |rule: &str| list.iter().position(|s| s.rule_id == rule);
            if let (Some(a), Some(b)) = (at(first), at(then)) {
                assert!(a < b, "{first} at {a}, {then} at {b}");
                seen += 1;
            }
        }
        assert!(seen > 0, "no part has {first} and {then}");
    }
}

/// The tab Fix offers no radius that does not fit in its slot: R3 at both ends needs 6 mm. It
/// says why, and offers the radius where there is room.
#[test]
fn a_radius_is_offered_only_where_the_slot_has_room() {
    let radius = |model: Model| {
        let list = model.steps.unwrap().list;
        let step = list.into_iter().find(|s| s.rule_id == "MACH-SMALL-RADIUS");
        step.unwrap()
    };
    let s = Settings::default();
    for (part, wall) in [("deep_slot", "3.00"), ("../fixed/slot_plate", "4.00")] {
        let step = radius(rated(part, &s));
        assert_eq!(step.ways, [], "{part}");
        let why = step.blocked.unwrap();
        let start = format!("No button rounds a corner here: its wall is {wall} mm wide");
        assert!(why.starts_with(&start), "{why}");
        assert!(why.contains("the 2 fillets of R3 "), "{why}");
    }
    let step = radius(rated("../fixed/sharp_corner", &s));
    assert_eq!((step.ways.len(), step.blocked), (1, None));
    // A tool that fits the slot: R1.3 to R2 in the 4 mm slot is just enough.
    let small = Settings {
        tool_min_radius: 2.0,
        ..Settings::default()
    };
    assert_eq!(radius(rated("../fixed/slot_plate", &small)).ways.len(), 1);
}

/// No row is cut: each fits the width of the panel, none ends in "...", and no step names a face.
#[test]
fn every_row_of_every_step_is_whole() {
    let mut s = saved(demo());
    let count = s.model.steps.as_ref().unwrap().list.len();
    for at in 0..count {
        for why in [false, true] {
            let steps = s.model.steps.as_mut().unwrap();
            (steps.at, steps.why) = (at, why);
            let place = steps.now().unwrap().place.clone();
            assert!(!place.contains("face"), "{place}");
            let all = rows(&s, "step");
            for (i, row) in all.iter().enumerate() {
                let most = if i == 0 { WIDTH } else { INDENTED };
                assert!(row.chars().count() <= most, "{row}");
            }
            for (_, sentence) in lines(s.model.steps.as_ref().unwrap(), 0) {
                let words: Vec<&str> = sentence.split_whitespace().collect();
                assert!(
                    all.join(" ").contains(&words.join(" ")),
                    "{sentence}\n{all:?}"
                );
            }
        }
    }
}

#[test]
fn the_buttons_move_and_say_when_they_cannot() {
    let mut steps = demo().steps.unwrap();
    assert_eq!(steps.press(BACK), Err("This is the first step."));
    assert_eq!(steps.press(NEXT), Ok(()));
    assert_eq!(steps.at, 1);
    assert_eq!(steps.press(BACK), Ok(()));
    let short = text(&steps);
    assert_eq!(steps.press(WHY), Ok(()));
    let long = text(&steps);
    assert!(
        long.len() > short.len() && long.contains("Source (1 of 4): "),
        "{long}"
    );
    assert_eq!(steps.press(WHY), Ok(()));
    assert_eq!(text(&steps), short);
    steps.at = steps.list.len() - 1;
    assert_eq!(steps.press(NEXT), Err("This is the last step."));
    // Other way: the relief in place of the round, and back again.
    steps.at = 0;
    let ways = steps.list[0].ways.clone();
    assert!(ways.len() > 1, "{ways:?}");
    assert_eq!(ways[0].entry, "fix-row");
    for way in ways[1..].iter().chain(&ways[..1]) {
        assert_eq!(steps.press(OTHER), Ok(()));
        assert_eq!(steps.way(), Some(way));
    }
    let one = steps.list.iter().position(|s| s.ways.len() < 2).unwrap();
    steps.at = one;
    assert_eq!(
        steps.press(OTHER),
        Err("There is no second way for this step.")
    );
}

/// After a fix the panel stays at the step while some of its places are left, and counts places.
#[test]
fn a_fix_keeps_the_step_and_counts_places() {
    let before = demo();
    let mut after = demo();
    after.steps.as_mut().unwrap().must = 9;
    let line = follow(&before, &mut after, None).unwrap();
    // The places stand in the steps they belong to (CamCraftLabs#1512).
    let in_steps = after
        .steps
        .as_ref()
        .unwrap()
        .list
        .iter()
        .filter(|s| s.to_fix)
        .count();
    assert_eq!(
        line,
        format!("Fixed. 9 places to fix in {in_steps} steps (was 16).")
    );
    assert!(plugin_panel::wrap(&line, WIDTH).len() <= 3);
    let steps = after.steps.unwrap();
    assert_eq!((steps.at, steps.fixed), (0, true));
    assert!(text(&steps).contains("Undo takes the fix back."));
    // The step is gone: the one after it takes its place.
    let mut gone = demo();
    let list = &mut gone.steps.as_mut().unwrap().list;
    let next = list[1].rule_id.clone();
    list.remove(0);
    follow(&before, &mut gone, None);
    let now = gone.steps.unwrap();
    assert_eq!(now.now().unwrap().rule_id, next);
    // A panel of an older version has no steps to count from.
    let mut old = demo();
    old.steps = None;
    assert_eq!(follow(&old, &mut demo(), None), None);
}

/// When the number of places to fix goes up, the line says that the fix changed the part and the
/// check counts the changed part, whose places the part before it did not have (CamCraftLabs#1546).
#[test]
fn a_fix_that_raises_the_count_says_why() {
    let before = demo();
    let mut after = demo();
    after.steps.as_mut().unwrap().must = 21;
    let line = follow(&before, &mut after, None).unwrap();
    assert_eq!(
        line,
        "Fixed. 21 places to fix in 2 steps (was 16). The fix changed the part, and the check \
         counts places the part before it did not have."
    );
    // The same for the places to consider, when the places to fix did not change.
    let (mut old, mut new) = (demo(), demo());
    let n = old.steps.as_ref().unwrap().consider;
    old.steps.as_mut().unwrap().must = 0;
    new.steps.as_mut().unwrap().must = 0;
    new.steps.as_mut().unwrap().consider = n + 2;
    let line = follow(&old, &mut new, None).unwrap();
    let count = |now, was| format!("Fixed. {now} places to consider in 6 steps (was {was}).");
    let start = format!("{} The fix changed", count(n + 2, n));
    assert!(line.starts_with(&start), "{line}");
    // A count that falls needs no reason.
    let line = follow(&new, &mut old, None).unwrap();
    assert_eq!(line, count(n, n + 2));
    // One full stop in each language, whichever mark it has.
    for (tag, _) in machinability_plugin::text::CATALOGS.others {
        let line = machinability::text::with_language(tag, || follow(&before, &mut after, None));
        let line = line.unwrap();
        assert!(
            !line.contains("..") && !line.contains("。。"),
            "{tag}: {line}"
        );
        assert!(
            !line.contains(".。") && !line.contains("。."),
            "{tag}: {line}"
        );
    }
}

/// A fix that left corners or made a new finding: the tab Fix keeps its words until the user goes
/// on, also when nothing is left to fix. They end with Undo, so that line does not come twice.
#[test]
fn the_tab_fix_says_what_a_fix_left() {
    let told = "Rounded 8 of 12 corners with R3.9; 4 at 6 mm wide walls need R3 or less, \
                kept as they were. Score 31 → 45. 1 new finding(s). Undo to go back.";
    let mut after = demo();
    follow(&demo(), &mut after, Some(told)).unwrap();
    let words = rows(&saved(after.clone()), "step").join(" ");
    assert!(words.contains(told), "{words}");
    assert!(!words.contains("Undo takes the fix back."), "{words}");
    let steps = after.steps.as_mut().unwrap();
    assert_eq!(steps.press(NEXT), Ok(()));
    assert!(!text(steps).contains("Rounded 8"));
    let mut clean = rated("clean", &Settings::default());
    follow(&demo(), &mut clean, Some(told)).unwrap();
    assert!(text(&clean.steps.unwrap()).contains(told));
}

#[test]
fn a_clean_part_is_ready_to_make() {
    let s = saved(rated("clean", &Settings::default()));
    let top = rows(&s, "summary");
    assert_eq!(top[0], "Ready to make");
    assert_eq!(top[1], "Nothing to fix");
    let step = rows(&s, "step").join(" ");
    assert!(step.contains("no problem found."), "{step}");
    assert!(step.contains("Next: open the tab Make it."), "{step}");
    let mut steps = s.model.steps.unwrap();
    assert_eq!(steps.press(NEXT), Err("Nothing to fix"));
}

/// A panel file that an older version kept reads, and asks for a new check.
#[test]
fn a_panel_without_steps_asks_for_a_check() {
    let mut json = serde_json::to_value(saved(demo())).unwrap();
    json["model"].as_object_mut().unwrap().remove("steps");
    let old: Saved = serde_json::from_value(json).unwrap();
    assert_eq!(rows(&old, "summary")[0], "Not checked yet");
    let step = rows(&old, "step").join(" ");
    assert_eq!(step, "Press Check part to see the steps.");
}

/// Every rule that can be a step has a short reason that fits two rows with its "Why: ".
#[test]
fn every_short_reason_fits_two_rows() {
    use machinability_plugin::steps::whys::short;
    let rules = machinability::rules::rules().unwrap();
    let mut own = 0;
    for (id, rule) in &rules.rules {
        let reason = short(id, &rule.why);
        assert!(reason.ends_with('.'), "{id}: {reason}");
        if !rule.why.starts_with(&reason) {
            own += 1;
            let rows = plugin_panel::wrap(&format!("Why: {reason}"), INDENTED);
            assert!(rows.len() <= 2, "{id}: {rows:?}");
        }
    }
    assert_eq!(own, 36);
}

/// The view can frame the faces of a deep narrow slot and still leave them hidden in the block. The
/// step itself says how to see them, right under the place, with **Why?** shut as well as open
/// (CamCraftLabs#1515: the fourth window test found the line five scroll steps down inside
/// **Why?**); the status stays short, because its rows would push the step out of sight.
#[test]
fn the_step_says_how_to_see_hidden_faces() {
    use machinability_plugin::text::{label, t, tf};
    let hint = t("status.selected.hint");
    assert!(t("status.selected").ends_with(hint));
    let blue = tf("step.rest.blue", &[("tab", &label("panel.tab.fix"))]);
    let mut steps = demo().steps.expect("steps");
    let at = steps.at;
    steps.list[at].row = "MACH-TEST|0|1".into();
    assert_eq!(steps.resting(), blue);
    // The line stands under the place without opening **Why?**.
    let shut = text(&steps);
    let mut after = shut.lines().skip_while(|l| !l.starts_with("Where: "));
    assert_eq!(after.nth(1), Some(hint), "{shut}");
    steps.press(WHY).expect("opens");
    assert_eq!(steps.resting(), blue);
    let open = text(&steps);
    let mut after = open.lines().skip_while(|l| !l.starts_with("Where: "));
    assert_eq!(after.nth(1), Some(hint), "{open}");
    // A step without faces has nothing to see.
    steps.list[at].row = "MACH-TEST|".into();
    let shut = text(&steps);
    assert!(!shut.contains(hint), "{shut}");
    steps.press(WHY).expect("shuts");
    assert!(!text(&steps).contains(hint));
}

/// After Show jaws cleared the selection, a step whose place was blue on the part says to look at
/// the tab All instead, and another place stays (CamCraftLabs#1546).
#[test]
fn unblue_steps_say_to_look_at_the_all_tab() {
    use machinability_plugin::steps::places;
    use machinability_plugin::text::t;
    let blue = t("step.place.blue");
    let all = t("step.place.all");
    let mut steps = demo().steps.expect("steps");
    assert!(!steps.list.is_empty());
    for (k, step) in steps.list.iter_mut().enumerate() {
        step.place = if k == 0 {
            blue.into()
        } else {
            "2 pockets".into()
        };
    }
    places::unblue(&mut steps.list, blue, all);
    assert_eq!(steps.list[0].place, all);
    for step in steps.list.iter().skip(1) {
        assert_eq!(step.place, "2 pockets");
    }
}
