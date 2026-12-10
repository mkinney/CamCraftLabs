//! "Apply fix" in the plugin (CamCraftLabs#264), natively: the plan from the design SolidCraft
//! exports, and the check of the design after SolidCraft's `solid.fillet`. The "after" designs
//! are the stored fixed parts (data/machinability/fixed/, made by SolidCraft with the same
//! `solid.fillet` step, tools/solidcraft-parts/make_fixed.sh). The same entries run through
//! SolidCraft headless in CI (package-tests/fix-*.json).

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::fix;
use serde_json::{Value, json};

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The settings the stored fixed parts were made with (before CamCraftLabs#261 changed the
/// defaults to a 3 mm tool and the top only): a 1 mm tool, so R1.3, and the six sides, where
/// slot_plate's thin wall is found.
fn made_with() -> Settings {
    Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

fn r() -> f64 {
    fix::radius(&json!({}), &made_with()).expect("default radius")
}

#[test]
fn the_dialog_picks_one_finding_a_group_or_all() {
    assert_eq!(fix::pick(&json!({})).unwrap(), Pick::All);
    assert_eq!(
        fix::pick(&json!({"finding": 0, "like": 0})).unwrap(),
        Pick::All
    );
    assert_eq!(
        fix::pick(&json!({"finding": 3})).unwrap(),
        Pick::Numbers(vec![3])
    );
    assert_eq!(fix::pick(&json!({"like": 2})).unwrap(), Pick::Like(2));
    assert!(fix::pick(&json!({"finding": 1, "like": 2})).is_err());
    assert!(fix::pick(&json!({"finding": -1})).is_err());
    assert!(fix::pick(&json!({"finding": "one"})).is_err());
}

#[test]
fn the_radius_is_1_3_times_the_tool_radius_unless_given() {
    let s = Settings {
        tool_min_radius: 2.0,
        ..Settings::default()
    };
    assert!((fix::radius(&json!({}), &s).unwrap() - 2.6).abs() < 1e-12);
    assert!((fix::radius(&json!({"radius": 0}), &s).unwrap() - 2.6).abs() < 1e-12);
    assert_eq!(fix::radius(&json!({"radius": 1.5}), &s).unwrap(), 1.5);
    for bad in [json!(-1), json!(101), json!("2")] {
        assert!(fix::radius(&json!({ "radius": bad }), &s).is_err(), "{bad}");
    }
}

#[test]
fn a_panel_row_gives_its_finding_number() {
    assert_eq!(fix::row_number("7|0.3,0.4").unwrap(), 7);
    assert_eq!(fix::row_number("2|").unwrap(), 2);
    for bad in ["", "x|0.1", "0|0.1", "5"] {
        assert!(fix::row_number(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_plan_is_one_solid_fillet_on_the_flagged_edges() {
    let s = made_with();
    let p = fix::plan(&read("solidcraft/sharp_corner.step"), &s, &Pick::All, r()).unwrap();
    assert_eq!(p.targets.len(), 4);
    assert_eq!(p.fillet["radius"], json!(r()));
    assert_eq!(p.fillet["edges"].as_array().map(Vec::len), Some(4));
    let one = fix::plan(
        &read("solidcraft/slot_plate.step"),
        &s,
        &Pick::Numbers(vec![1]),
        r(),
    )
    .unwrap();
    assert_eq!(one.targets.len(), 1);
}

#[test]
fn a_part_without_sharp_corners_or_a_wrong_number_is_refused() {
    let s = made_with();
    let clean = fix::plan(&read("solidcraft/clean.step"), &s, &Pick::All, r());
    assert!(
        clean
            .err()
            .is_some_and(|e| e.contains("no MACH-SHARP-CORNER finding")),
    );
    // The slot plate's last finding (73) is its thin wall (package-tests/fix-other-rule-refused).
    let other = fix::plan(
        &read("solidcraft/slot_plate.step"),
        &s,
        &Pick::Numbers(vec![73]),
        r(),
    );
    assert!(
        other
            .err()
            .is_some_and(|e| e.contains("is MACH-THIN-WALL, not MACH-SHARP-CORNER")),
    );
    let far = fix::plan(
        &read("solidcraft/sharp_corner.step"),
        &s,
        &Pick::Numbers(vec![99]),
        r(),
    );
    assert!(far.err().is_some_and(|e| e.contains("finding 99")));
}

fn fixed(part: &str) -> Value {
    let s = made_with();
    let p = fix::plan(
        &read(&format!("solidcraft/{part}.step")),
        &s,
        &Pick::All,
        r(),
    )
    .unwrap();
    let o = fix::check(&p, &read(&format!("fixed/{part}.step")), &s).unwrap();
    let v = fix::reply(&o);
    let (got, want) = (
        v["volume_added"].as_f64().unwrap(),
        v["volume_expected"].as_f64().unwrap(),
    );
    // The page's reader meshes the round faces (chords on the material side), so its volume
    // is a little above the exact one: +4.2 % on both parts. The exact volume is checked in CI
    // with SolidCraft's own `inspect.measure` (package-tests/fix-*.json, `expect.model`).
    assert!(
        got >= want && got - want < 0.05 * want,
        "{part}: +{got} vs {want}"
    );
    v
}

#[test]
fn after_the_fix_no_sharp_corner_is_left_on_sharp_corner() {
    let v = fixed("sharp_corner");
    assert_eq!(v["corners"], 4);
    assert_eq!(v["gone_count"], 4);
    assert_eq!(v["kept_count"], 0);
    assert_eq!(v["new_count"], 0);
    assert!(v["score_after"].as_f64() > v["score_before"].as_f64());
    assert!(v["status"].as_str().unwrap().contains("Undo takes it back"));
}

#[test]
fn after_the_fix_no_sharp_corner_is_left_on_the_slot_plate() {
    let v = fixed("slot_plate");
    assert_eq!(v["corners"], 72);
    assert_eq!(v["gone_count"], 72);
    let left: Vec<&str> = v["kept"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|k| k["rule_id"].as_str())
        .collect();
    assert!(!left.contains(&"MACH-SHARP-CORNER"), "{left:?}");
    assert_eq!(v["new_count"], 0);
}

#[test]
fn a_change_that_leaves_the_corners_is_refused_so_solidcraft_rolls_it_back() {
    let s = made_with();
    let p = fix::plan(&read("solidcraft/sharp_corner.step"), &s, &Pick::All, r()).unwrap();
    // SolidCraft "changed" nothing: the design after is the design before.
    let e = fix::check(&p, &read("solidcraft/sharp_corner.step"), &s).unwrap_err();
    assert!(e.contains("still finds sharp corners"), "{e}");
    assert!(e.contains("nothing was changed"), "{e}");
}

#[test]
fn after_a_fix_the_panel_keeps_its_result_and_says_when_to_rate_again() {
    let (a, b) = (json!({"revision": "a:1"}), json!({"revision": "a:2"}));
    assert_eq!(
        fix::freshness(&a, &a),
        (json!({"rated": true, "stale": false}), None)
    );
    let (reply, text) = fix::freshness(&a, &b);
    assert_eq!(reply["stale"], true);
    assert!(text.unwrap().contains("press Rate again"));
    let marker =
        json!({"after_fix": a, "status": "4 corner(s) rounded with R1.3: 4 finding(s) gone."});
    let (reply, text) = fix::freshness(&marker, &b);
    assert_eq!(reply["after_fix"], true);
    assert!(reply["stale"].is_null());
    let text = text.unwrap();
    assert!(text.starts_with("4 corner(s) rounded"), "{text}");
    assert!(
        text.ends_with("Press Rate again after any other change."),
        "{text}"
    );
}

#[test]
fn the_wrong_volume_is_refused() {
    let s = made_with();
    // Planned with a radius far from the one SolidCraft used for the stored fixed part.
    let p = fix::plan(&read("solidcraft/sharp_corner.step"), &s, &Pick::All, 5.0).unwrap();
    let e = fix::check(&p, &read("fixed/sharp_corner.step"), &s).unwrap_err();
    assert!(e.contains("volume grew by"), "{e}");
}
