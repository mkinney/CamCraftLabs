//! A click on a place row when the panel's saved list does not read (CamCraftLabs#309, reviews
//! of PRs #410 and #413): the status says that **Fix chosen** still rounds the place only if it
//! is a sharp corner, because without the list the row id does not say the rule, and the fix
//! itself (`fix::plan`, as `apply.rs` runs it) refuses a place of any other rule. The slot
//! plate's finding 1 is a sharp corner and finding 73 its thin wall (tests/fix.rs).

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::report::Cell;
use machinability_plugin::saved::{self, Button};
use machinability_plugin::{fix, list, panel};

const PLACE_STILL_FIXES: &str = "Fix chosen still rounds this place if it is a sharp corner. For the whole list, press Check part: the saved list does not read.";
use serde_json::json;

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The settings the stored slot plate finds its thin wall with (tests/fix.rs `made_with`).
fn made_with() -> Settings {
    Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

/// The status rows' text, as the panel shows them.
fn shown(status: &str) -> Vec<String> {
    panel::status(status)
        .into_iter()
        .filter(|(path, _)| path.ends_with("/label"))
        .filter_map(|(_, cell)| match cell {
            Cell::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[test]
fn the_place_status_says_the_fix_is_for_a_sharp_corner_only() {
    let text = list::parse_saved(b"{not json").expect_err("corrupt");
    let status = saved::click_status("3|F3", &text);
    assert_eq!(status, PLACE_STILL_FIXES);
    assert!(status.contains("if it is a sharp corner"), "{status}");
    // The sentence fits the status rows whole: no row ends in the "..." of a clipped status.
    let rows = shown(&status);
    assert_eq!(rows.join(" ").trim_end(), status, "{rows:?}");
    // Any other row keeps the read error's sentence alone.
    for row in ["g2|F2", "r1|F1", "x"] {
        assert_eq!(saved::click_status(row, &text), text, "{row}");
    }
}

/// What the status promises is what pressing **Fix chosen** does: the button takes the one
/// place for either rule, and the fix rounds the sharp corner and refuses the thin wall with
/// the no-automatic-fix sentence, changing nothing.
#[test]
fn fix_chosen_on_an_unreadable_panel_rounds_a_corner_and_refuses_another_rule() {
    let text = list::parse_saved(b"{not json").expect_err("corrupt");
    let s = made_with();
    let r = fix::radius(&json!({}), &s).expect("default radius");
    let step = read("solidcraft/slot_plate.step");
    for (row, n) in [("1|F1", 1), ("73|F73", 73)] {
        assert_eq!(
            saved::button(row, false, Err(&text)),
            Ok(Button::Take(Pick::Numbers(vec![n]))),
            "{row}"
        );
        assert_eq!(saved::click_status(row, &text), PLACE_STILL_FIXES);
    }
    let corner = fix::plan(&step, &s, &Pick::Numbers(vec![1]), r).expect("corner");
    assert_eq!(corner.targets.len(), 1);
    let wall = fix::plan(&step, &s, &Pick::Numbers(vec![73]), r)
        .err()
        .expect("thin wall refused");
    let refusal = fix::no_fix_status(&wall).expect("no-fix status");
    assert!(
        refusal.starts_with("No automatic fix for the chosen finding"),
        "{refusal}"
    );
}
