//! What a button does now, or why it is grey, stands above the list of its tab (CamCraftLabs#1498): SolidCraft
//! v0.75.0 keeps the scroll of a table when its rows change, so a line in the table can be out of sight.
//! Provenance: our own tests on parts drawn for this repository.

use machinability::Settings;
use machinability_plugin::list::{FIXABLE, Saved};
use machinability_plugin::manifest::{WORKSPACES, manifest};
use machinability_plugin::report::{Cell, LAYOUT, Widget, screen};
use machinability_plugin::steps::{NEXT, OTHER, WHY};
use machinability_plugin::text::{CATALOGS, label, t, tf};
use machinability_plugin::ways;
use serde_json::json;

fn demo() -> Saved {
    let path = format!(
        "{}/../../data/machinability/solidcraft/machinability_demo.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let rated = machinability_plugin::rate(&step, &Settings::default(), &["Part".into()], &[]);
    Saved::new(rated.expect("rate").model, "")
}

/// The rows of the list or table `bind` as one text.
fn text(s: &Saved, bind: &str) -> String {
    let start = format!("/{bind}/");
    let cells = screen(s);
    let rows = cells.iter().filter_map(|(p, c)| match c {
        Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => Some(t.as_str()),
        _ => None,
    });
    rows.collect::<Vec<_>>().join(" ").trim().to_string()
}

fn sharp(s: &Saved) -> String {
    let rule = s.model.rules.iter().find(|r| r.rule_id == FIXABLE);
    rule.expect("sharp corners").id.clone()
}

#[test]
fn it_stands_between_the_status_and_the_table_of_each_tab_with_fixes() {
    let Widget::Tabs(tabs) = LAYOUT[3] else {
        panic!("no tabs");
    };
    for ((label, child), bind) in tabs.iter().zip(["/say-fix", "/say-all"]) {
        let Widget::Group(children) = LAYOUT[*child as usize] else {
            panic!("{label} is no group");
        };
        let [.., status, say, table] = children else {
            panic!("{label}: {children:?}");
        };
        assert_eq!(LAYOUT[*status as usize], Widget::List { bind: "/status" });
        assert_eq!(LAYOUT[*say as usize], Widget::List { bind }, "{label}");
        assert!(matches!(LAYOUT[*table as usize], Widget::Table { .. }));
    }
    // The answer on top has no header, which would take the room of two rows of the step.
    assert_eq!(LAYOUT[2], Widget::List { bind: "/summary" });
}

/// **Other way** changes the line there, also while **Why?** is open: it does not look dead.
#[test]
fn other_way_changes_the_line_above_the_step() {
    let mut s = demo();
    let ways = s.model.steps.as_ref().expect("steps").list[0].ways.len();
    assert!(ways > 1);
    let press = |s: &mut Saved, entry| {
        let steps = s.model.steps.as_mut().expect("steps");
        steps.press(entry).expect(entry);
    };
    press(&mut s, WHY);
    let mut seen = vec![text(&s, "say-fix")];
    assert!(seen[0].starts_with("Fix this: rounds 8 corners"));
    for _ in 1..ways {
        press(&mut s, OTHER);
        let now = text(&s, "say-fix");
        assert!(now.starts_with("Fix this: ") && !seen.contains(&now));
        // Not a second time in the table, where it would be out of sight.
        assert!(!text(&s, "step").contains(&now), "{now}");
        seen.push(now);
    }
    // A step that no button can fix says so there.
    press(&mut s, NEXT);
    let said = text(&s, "say-fix");
    assert!(!said.is_empty() && !said.starts_with("Fix this: "));
}

/// After the press of **Fix all corners** the reason of the grey button is in sight, not only on top of a
/// list that is still scrolled; the whole reason stands in the list too (CamCraftLabs#1498, review of
/// #1499: before, the list said nothing until a corner row was clicked).
#[test]
fn each_grey_button_has_its_reason_above_the_list() {
    let mut s = demo();
    let line = "Fix all corners: ";
    assert!(text(&s, "say-all").starts_with(&format!("{line}rounds 8 corners")));
    let on = s.model.on.as_mut().expect("on");
    for r in &mut on.rows {
        r.ways.clear();
        r.why = Some("No button rounds a corner here: the wall is narrow.".into());
    }
    let why = format!("{line}No button rounds a corner here: the wall is narrow.");
    assert_eq!(text(&s, "say-all"), why);
    assert!(
        text(&s, "findings").contains(&why),
        "the whole reason stands in the list: {}",
        text(&s, "findings")
    );
    // With a chosen row both reasons stand there.
    s.chosen = Some(sharp(&s));
    let said = text(&s, "say-all");
    assert!(said.starts_with("Fix chosen: ") && said.ends_with(&why));
}

/// A long reason leaves room for the list at 1280 x 720: its start stands above, the whole of it in the
/// list, in every language.
#[test]
fn a_long_reason_is_short_above_the_list_and_whole_in_it() {
    let long = "its wall is 6.00 mm wide and the 2 fillets of R3.9 at its ends need 7.80 mm; R3 or less fits";
    let whole = tf("step.blocked", &[("why", &long)]);
    let start = "No button rounds a corner here.";
    let mut s = demo();
    let on = s.model.on.as_mut().expect("on");
    for r in &mut on.rows {
        r.ways.clear();
        r.why = Some(whole.clone());
    }
    let step = &mut s.model.steps.as_mut().expect("steps").list[0];
    step.ways.clear();
    step.blocked = Some(whole.clone());
    assert_eq!(text(&s, "say-all"), format!("Fix all corners: {start}"));
    assert_eq!(text(&s, "say-fix"), start);
    assert!(text(&s, "step").contains(&whole));
    s.chosen = Some(sharp(&s));
    let both = format!("Fix chosen: {start} Fix all corners: {start}");
    assert_eq!(text(&s, "say-all"), both);
    assert!(text(&s, "findings").contains(&whole));
    // The start is a sentence of its own in each language.
    for (tag, _) in CATALOGS.others {
        let (head, _) = CATALOGS
            .text(tag, "step.blocked")
            .split_once("{why}")
            .expect(tag);
        assert!(head.trim_end().ends_with([':', '：']), "{tag}: {head}");
    }
}

/// A row of another way says that **Fix chosen** is still to be pressed, and so does the status after the
/// click; the line above the list has the way that it takes now.
#[test]
fn a_click_on_another_way_says_what_is_still_to_do() {
    let mut s = demo();
    s.chosen = Some(sharp(&s));
    let button = t("button.fix-row");
    let list = text(&s, "findings");
    assert!(
        list.contains(&format!("Or click here, then press {button}: ")),
        "{list}"
    );
    let before = text(&s, "say-all");
    s.way = 1;
    let way = ways::chosen(&s).expect("a second way").text.join(" ");
    let now = text(&s, "say-all");
    assert_ne!(now, before);
    assert!(now.starts_with(&format!("{button}: {way}")), "{now}");
    let clicks = include_str!("../src/component/clicks.rs");
    let body = clicks.split("fn way(").nth(1).expect("way");
    let body = body.split("\n}\n").next().expect("its end");
    assert!(body.contains("saved.status = t(\"status.way\")"), "{body}");
    for tag in CATALOGS.others.iter().map(|(tag, _)| *tag).chain(["en"]) {
        // The button reads the label of `plugin.json`, the English one, in every language
        // (CamCraftLabs#1533).
        let named = label("button.fix-row");
        for id in ["status.way", "fix.area.other"] {
            let said = CATALOGS.text(tag, id);
            assert!(said.contains(named), "{tag} {id}: {said}");
        }
    }
}

/// The panel is hidden until the user asks for it, and again when the user leaves the workspace: with a
/// second plugin it would take half of the column there.
#[test]
fn the_panel_belongs_to_its_own_workspace() {
    let m = manifest("1.2.3").expect("manifest");
    let ui = &m["runtime"]["ui"];
    assert_eq!(ui["panels"][0]["initially_visible"], false);
    assert_eq!(ui["workspaces"][0]["on_enter"], "changed");
    assert_eq!(ui["workspaces"][0]["on_exit"], WORKSPACES[0].on_exit);
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let leave = entries.iter().find(|e| e["name"] == WORKSPACES[0].on_exit);
    // SolidCraft takes only an entry that reads there.
    assert_eq!(leave.expect("entry")["effect"], json!("read"));
    let component = include_str!("../src/component.rs");
    assert!(component.contains("\"intent\" => lists::intent(&p)"));
    let lists = include_str!("../src/component/lists.rs");
    let arm = "if params.get(\"workspace\").is_some() {\n        first::leave()";
    assert!(lists.contains(arm));
    let source = include_str!("../src/component/changed.rs");
    let body = source.split("fn leave(").nth(1).expect("leave");
    let body = body.split("\n}\n").next().expect("its end");
    assert!(body.contains("show_panel(PANEL, false)"), "{body}");
    // Shown again only as the user enters: the listener may not show a closed panel.
    assert!(source.contains("ui::show_panel(PANEL, true)?;\n    }\n"));
}

/// The whole reason of a grey **Fix all corners** stands in the list too, not only above it: the
/// promise of #1499 is that a long reason is short above the list and whole in it (review of
/// #1499). Without the fix the list says nothing until a corner row is clicked.
#[test]
fn the_grey_button_reason_stands_whole_in_the_list() {
    let path = format!(
        "{}/../../data/machinability/solidcraft/slot_plate.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let step = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let settings = Settings {
        tool_min_radius: 3.0,
        ..Settings::default()
    };
    let rated = machinability_plugin::rate(&step, &settings, &["Body1".into()], &[]);
    let s = Saved::new(rated.expect("rate").model, "");
    let on = s.model.on.as_ref().expect("the ways");
    let corners = s
        .model
        .rules
        .iter()
        .find(|r| r.rule_id == FIXABLE)
        .expect("the part has a corner rule");
    assert!(
        on.round(&corners.id).is_none(),
        "no button rounds a corner with this radius"
    );
    let why = on.why(&corners.id).expect("a reason");
    let above = text(&s, "say-all");
    assert!(above.starts_with("Fix all corners: "), "{above}");
    let list = machinability_plugin::overview::items(&s);
    let joined = list
        .iter()
        .map(|i| i.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        joined.contains(&format!("Fix all corners: {why}")),
        "the list says the whole reason: {joined}"
    );
}

/// The whole reason of a grey button stands in the list after the findings, not at its head: the
/// tab All starts with what the check found, and the short reason above is not repeated at the
/// head of the list (CamCraftLabs#1546, the fourth window test).
#[test]
fn the_grey_reason_stands_after_the_findings() {
    let long = "its wall is 6.00 mm wide and the 2 fillets of R3.9 at its ends need 7.80 mm; R3 or less fits";
    let whole = tf("step.blocked", &[("why", &long)]);
    let mut s = demo();
    let on = s.model.on.as_mut().expect("on");
    for r in &mut on.rows {
        r.ways.clear();
        r.why = Some(whole.clone());
    }
    let list = machinability_plugin::overview::items(&s);
    let reason = format!("Fix all corners: {whole}");
    let at = list
        .iter()
        .position(|i| i.text == reason)
        .expect("the reason in the list");
    // Every finding of the check, the last one too, stands before the reason.
    let lines = &s.model.overview;
    assert!(lines.len() > 1, "the part has findings");
    for line in lines {
        let last = list.iter().rposition(|i| i.id == line.id);
        assert!(last.is_some_and(|p| p < at), "{line:?}: {last:?}, {at}");
    }
}
