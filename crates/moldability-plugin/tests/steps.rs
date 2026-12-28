//! The tab Fix (CamCraftLabs#1386) on real parts: the order of the steps, plain places, whole rows,
//! the ways of a step, and a plain line for a button that cannot work.
//! Provenance: our own tests on our own parts.

use moldability_plugin::steps::{BACK, NEXT, OTHER, Steps, WHY, make};
use moldability_plugin::text::CATALOGS;
use moldability_plugin::{Checked, check, options};
use plugin_panel::steps::INDENTED;
use plugin_panel::{WIDTH, wrap};
use serde_json::{Value, json};

mod table;
use table::table;

/// The stored test parts of data/mold/solidcraft that the plugin reads.
const PARTS: [&str; 12] = [
    "boss",
    "clean",
    "cup1203",
    "draft",
    "filleted",
    "rib",
    "strip",
    "thick",
    "undercut",
    "wall",
    "wall_uniform",
    "wheel1194",
];

fn checked(name: &str, values: Value, bodies: &[&str]) -> Checked {
    let path = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = options::settings(&values).expect("settings");
    let bodies: Vec<String> = bodies.iter().map(|b| b.to_string()).collect();
    check(&text, &s, &bodies, &[]).expect("check")
}

fn steps(name: &str) -> Steps {
    checked(name, json!({}), &["Body1"]).panel.steps
}

/// The sentences of the table.
fn table_text(s: &Steps) -> String {
    let all: Vec<String> = s.lines().into_iter().map(|(_, t)| t).collect();
    all.join("\n")
}

/// What the button does, and the table under it.
fn text(s: &Steps) -> String {
    format!("{}\n{}", s.say().join("\n"), table_text(s))
}

fn rules(s: &Steps) -> Vec<&str> {
    s.list.iter().map(|x| x.rule_id.as_str()).collect()
}

/// The box of the design pictures: a thin wall, no draft, sharp corners.
#[test]
fn the_wall_comes_before_the_draft_and_the_corners_come_last() {
    let mut s = steps("wall");
    assert_eq!(rules(&s), ["MOLD-WALL", "MOLD-DRAFT", "MOLD-CORNER"]);
    assert_eq!(s.top(), ["Can't be made yet", "1 to fix, 2 to consider"]);
    assert_eq!((s.must, s.consider), (1, 3));
    let first = text(&s);
    for line in [
        "Step 1 of 3",
        "Wall too thin or too thick, 1 place.",
        "Where: 4 outside walls, 4 inside walls, 2 flat faces.",
        "By hand: ",
        "Then press Check part.",
    ] {
        assert!(first.contains(line), "{line}: {first}");
    }
    // Only Why? says why it is the first one; a later step names the one to do before it.
    assert!(!first.contains("comes first"), "{first}");
    s.press(WHY).unwrap();
    assert!(text(&s).contains("This comes first"), "{}", text(&s));
    assert!(text(&s).contains("Source (1 of "), "{}", text(&s));
    s.press(NEXT).unwrap();
    assert!(text(&s).contains("Do step 1 first"), "{}", text(&s));
    s.press(NEXT).unwrap();
    assert!(text(&s).contains("Do step 2 first"), "{}", text(&s));
}

/// No part has a step before one that its fix can change.
#[test]
fn no_fix_changes_a_step_before_it() {
    for name in PARTS {
        let s = steps(name);
        for (k, first) in s.list.iter().enumerate() {
            for then in &s.list[k + 1..] {
                assert!(!make::changes(then, first), "{name}: {:?}", rules(&s));
            }
        }
    }
}

/// Sand and plaster casting have a corner rule too: its radii come after the wall and the draft
/// (CamCraftLabs#1415).
#[test]
fn in_a_sand_or_plaster_mold_the_corners_come_after_the_wall_and_the_draft() {
    for process in ["gravity-sand", "gravity-plaster"] {
        let values = json!({"process": process, "material": "aluminium-a356"});
        let s = checked("wall", values, &["Body1"]).panel.steps;
        let found = rules(&s);
        let at = |rule: &str| found.iter().position(|r| *r == rule);
        let corner = at("MOLD-CORNER").unwrap_or_else(|| panic!("{process}: {found:?}"));
        for before in ["CAST-WALL", "CAST-DRAFT-SAND"] {
            assert!(
                at(before).is_none_or(|k| k < corner),
                "{process}: {found:?}"
            );
        }
        assert!(corner > 0, "{process}: {found:?}");
    }
}

/// What the button does is what its plan does: the numbers come from the plan itself.
#[test]
fn a_step_says_what_the_button_does() {
    let mut s = steps("draft");
    assert_eq!(rules(&s), ["MOLD-DRAFT", "MOLD-CORNER"]);
    assert_eq!(s.button(), Ok("fix-draft"));
    // The button counts the walls of the findings, the one count of the step (#1512).
    assert!(text(&s).contains("Fix this: tilts 2 walls by 0.5-1 deg."));
    s.press(NEXT).unwrap();
    assert_eq!(s.button(), Ok("fix-corners"));
    let corners = text(&s);
    assert!(corners.contains("Fix this: rounds 8 inside edges with R1."));
    assert!(corners.contains("It also rounds 4 outside edges with R3."));
}

#[test]
fn the_buttons_move_and_say_when_they_cannot() {
    let mut s = steps("draft");
    assert_eq!(s.press(BACK), Err("This is the first step."));
    // Other way goes through the ways by hand and back to the button.
    let ways = s.list[0].ways.len();
    assert!(ways > 1);
    s.press(OTHER).unwrap();
    assert!(text(&s).contains("By hand: "), "{}", text(&s));
    assert_eq!(s.button(), Err("No button can fix this one."));
    for _ in 1..ways {
        s.press(OTHER).unwrap();
    }
    assert_eq!(s.button(), Ok("fix-draft"));
    s.press(WHY).unwrap();
    s.press(NEXT).unwrap();
    assert!(!s.why, "a new step starts with its short reason");
    assert_eq!(s.press(NEXT), Err("This is the last step."));
    s.press(BACK).unwrap();
    assert_eq!(s.at, 0);
    // One way only.
    let mut s = steps("wall");
    assert_eq!(s.press(OTHER), Err("There is no second way for this step."));
    // Nothing to act on.
    let mut s = steps("clean");
    for entry in [BACK, NEXT, WHY, OTHER] {
        assert_eq!(s.press(entry), Err("Nothing to fix"));
    }
    assert_eq!(s.button(), Err("Nothing to fix"));
}

/// The buttons take a design with one body: the step says so before the press, and the ways by
/// hand stay.
#[test]
fn a_design_of_two_bodies_says_why_no_button_can_do_it() {
    let s = checked("draft", json!({}), &["A", "B"]).panel.steps;
    assert!(s.button().is_err());
    let said = text(&s);
    assert!(said.contains("one body; this one has 2"), "{said}");
    assert!(said.contains("By hand: "), "{said}");
    assert!(!said.contains("Fix this:"), "{said}");
}

#[test]
fn a_fix_keeps_the_step_and_counts_places() {
    let before = steps("wall");
    let mut after = steps("draft");
    // The wall is gone: the step that took its place is shown.
    assert_eq!(after.follow(&before), "Fixed. Places to fix: 1 → 0");
    assert_eq!(after.at, 0);
    let mut old = steps("draft");
    old.press(NEXT).unwrap();
    let mut new = old.clone();
    new.consider = 1;
    new.at = 0;
    assert_eq!(new.follow(&old), "Fixed. Places to consider: 3 → 1");
    assert_eq!(new.at, 1, "it stays at the step with places left");
    // What the fix did stands in the tab until the user moves on.
    new.told = Some("Rounded 2. Undo to go back.".into());
    assert!(text(&new).contains("Undo to go back."));
    new.press(BACK).unwrap();
    assert!(!text(&new).contains("Undo to go back."));
}

/// SolidCraft cuts a row at the panel's edge: every sentence goes on in the next row, and none is
/// shortened with "...". No row names a face by its number.
#[test]
fn every_row_of_every_step_is_whole() {
    let settings = [
        json!({}),
        json!({"process": "rotational", "material": "hdpe"}),
        json!({"process": "rubber", "material": "rubber"}),
    ];
    for values in settings {
        for name in PARTS {
            let mut c = checked(name, values.clone(), &["Body1"]);
            loop {
                for _ in 0..2 {
                    let at = format!("{name} {values}: {}", text(&c.panel.steps));
                    let cells = c.cells();
                    let rows = table(&cells, "step");
                    assert!(!rows.is_empty(), "{at}");
                    for (_, row) in rows.values() {
                        assert!(row.chars().count() <= WIDTH, "{row}: {at}");
                        assert!(!row.ends_with("..."), "{row}: {at}");
                        let face = |w: &str| {
                            w.strip_prefix('F').is_some_and(|n| {
                                !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
                            })
                        };
                        let words = row.split(|c: char| !c.is_alphanumeric());
                        assert!(!words.clone().any(face), "a face number: {row}");
                        assert!(!row.contains("OPEN-"), "{row}: {at}");
                    }
                    let shown: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
                    let all = table_text(&c.panel.steps);
                    // A word wider than a row goes on in the next one.
                    let words: Vec<&str> = all.split_whitespace().collect();
                    assert_eq!(shown.concat().replace(' ', ""), words.concat(), "{at}");
                    // The answer and the counts, always two rows (CamCraftLabs#1498).
                    assert_eq!(table(&cells, "summary").len(), 2);
                    let _ = c.panel.steps.press(WHY);
                }
                if c.panel.steps.press(NEXT).is_err() {
                    break;
                }
            }
        }
    }
}

/// The short texts of a step, in every language: a reason fits four rows, an answer one.
#[test]
fn the_short_texts_are_short_in_every_language() {
    let tags = CATALOGS.others.iter().map(|(tag, _)| *tag).chain(["en"]);
    for tag in tags {
        for (id, _) in CATALOGS.english {
            let text = CATALOGS.text(tag, id);
            if id.starts_with("step.answer.") || *id == "step.count.open" {
                assert!(text.chars().count() <= WIDTH, "{tag}: {id}: {text}");
            }
            if id.starts_with("step.why.") {
                assert!(wrap(text, INDENTED - 5).len() <= 4, "{tag}: {id}: {text}");
            }
        }
    }
}

/// The status under the counts names the tab the blue faces belong to, so that it is no claim of
/// the tabs without a step (CamCraftLabs#1512).
#[test]
fn the_resting_line_names_the_tab_fix() {
    let step = |row: &str| moldability_plugin::steps::Step {
        rule_id: "MOLD-TEST".into(),
        title: "A test step".into(),
        to_fix: true,
        count: 1,
        row: row.into(),
        place: String::new(),
        measured: None,
        short: String::new(),
        why: String::new(),
        source: String::new(),
        blocked: None,
        ways: vec![],
    };
    // A step whose row names faces a click can select: the blue line names its tab.
    let mut steps = Steps::default();
    steps.list.push(step("1|Box.4"));
    let line = steps.resting();
    assert!(
        line.contains(moldability_plugin::text::t("panel.tab.fix")),
        "{line}"
    );
    // A step that marks no faces says only that the shape was checked.
    let mut bare = Steps::default();
    bare.list.push(step("1|"));
    assert_eq!(
        bare.resting(),
        moldability_plugin::text::t("step.rest.shape")
    );
}
