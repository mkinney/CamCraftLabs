//! "Apply fix" in the plugin (CamCraftLabs#264), natively: the plan from the design SolidCraft
//! exports, and the check of the design after SolidCraft's `solid.fillet`. The "after" designs
//! are the stored fixed parts (data/machinability/fixed/, made by SolidCraft with the same
//! `solid.fillet` step, tools/solidcraft-parts/make_fixed.sh). The same entries run through
//! SolidCraft headless in CI (package-tests/fix-*.json).

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::{fix, partial};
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
    let fillet = fix::fillet(&p.targets, p.radius, "Part");
    assert_eq!(fillet["body"], "Part"); // never a fixture's edge (CamCraftLabs#1250)
    assert_eq!(fillet["radius"], json!(r()));
    assert_eq!(fillet["edges"].as_array().map(Vec::len), Some(4));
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
    let status = v["status"].as_str().unwrap();
    assert!(status.starts_with("Rounded 4 corners with R"), "{status}");
    assert!(
        status.contains(" Score ") && status.contains(" → "),
        "{status}"
    );
    assert!(status.ends_with("Undo to go back."), "{status}");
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

/// CamCraftLabs#310: the slot plate's slots are 4 mm wide. R1.3 fits every corner; R2.5 fits
/// one corner alone, but not the two corners at the ends of a slot's 4 mm end wall, so a
/// group fix with R2.5, where no corner fits, names each corner and applies none.
#[test]
fn a_fix_where_no_corner_fits_names_each_corner_and_changes_nothing() {
    let s = made_with();
    let step = read("solidcraft/slot_plate.step");
    let all = fix::plan(&step, &s, &Pick::Like(1), r()).unwrap();
    assert_eq!(all.targets.len(), 72);
    assert_eq!(fix::room(&all.brep, &all.targets, all.radius), vec![]);
    let wide = fix::plan(&step, &s, &Pick::Like(1), 2.5).unwrap();
    let blocked = fix::room(&wide.brep, &wide.targets, wide.radius);
    assert_eq!(blocked.len(), 72);
    assert!(
        blocked[0]
            .why
            .contains("wall is 4.00 mm wide and the 2 fillets of R2.5 at its ends need 5.00 mm"),
        "{:?}",
        blocked[0]
    );
    let (reply, status) = fix::refusal(wide.radius, &blocked);
    assert_eq!(reply["applied"], false);
    assert_eq!(reply["corners"], 0);
    assert_eq!(reply["chosen"], 72);
    assert_eq!(reply["refused"].as_array().map(Vec::len), Some(72));
    assert_eq!(reply["refused"][0]["finding"], blocked[0].number);
    assert!(
        status.starts_with(
            "Rounded none of the 72 corner(s) with R2.5: 72 at 4 mm wide walls need R2 or less. The design is as it was. Details: finding "
        ),
        "{status}"
    );
    // 72 corners: three in full, the rest by number, short enough for the panel and for
    // SolidCraft's 1024-byte log line; the reply lists all 72.
    assert!(status.contains("69 more do not fit (findings "), "{status}");
    assert!(status.contains(" and 49 more)"), "{status}");
    assert!(
        status.len() < fix::LOG_BYTES,
        "{} bytes: {status}",
        status.len()
    );
    // One corner alone has the whole 4 mm wall; R4.5 does not fit even alone.
    let one = fix::plan(&step, &s, &Pick::Numbers(vec![1]), 2.5).unwrap();
    assert_eq!(fix::room(&one.brep, &one.targets, one.radius), vec![]);
    let big = fix::plan(&step, &s, &Pick::Numbers(vec![1]), 4.5).unwrap();
    let b = fix::room(&big.brep, &big.targets, big.radius);
    assert_eq!(b.len(), 1);
    assert!(b[0].why.contains("a fillet of R4.5 needs 4.50 mm"), "{b:?}");
}

/// CamCraftLabs#310, CamCraftLabs#461: when SolidCraft's fillet refuses every corner, the panel
/// names the corners and SolidCraft's reason; a corner its message names by a point is found.
#[test]
fn a_solidcraft_refusal_names_the_corner_and_its_reason() {
    let s = made_with();
    let p = fix::plan(&read("solidcraft/sharp_corner.step"), &s, &Pick::All, r()).unwrap();
    let t = &p.targets[2];
    let said = format!(
        "solid.fillet: the blend at [{}, {}, {}] runs off its face",
        t.at[0], t.at[1], t.at[2]
    );
    assert_eq!(fix::named(&said, &p.targets), vec![t.number]);
    // SolidCraft 0.60.2's own words, from the CI run of this fix.
    let said = format!(
        "not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at ({:.3}, {:.3}, {:.3}): one blend runs inside the band another takes off a face they share; it builds at a radius of 3 mm",
        t.at[0], t.at[1], t.at[2]
    );
    assert_eq!(fix::named(&said, &p.targets), vec![t.number]);
    let refused = |why: &str| {
        let (none, left) = partial::most(&p.targets, partial::TRIES, |_| {
            Ok::<_, ()>(Some(why.to_string()))
        })
        .unwrap();
        assert!(none.is_empty());
        fix::refusal(p.radius, &left)
    };
    let (reply, status) = refused("kernel error 7");
    assert_eq!(reply["applied"], false);
    assert_eq!(reply["refused"].as_array().map(Vec::len), Some(4));
    assert_eq!(reply["refused"][2]["finding"], t.number);
    assert!(
        status.starts_with("Rounded none of the 4 corner(s) with R1.3: finding 1 at ("),
        "{status}"
    );
    assert!(
        status.contains("SolidCraft's fillet said: kernel error 7"),
        "{status}"
    );
    // A long SolidCraft message is quoted in part in the status line, in full in the reply.
    let long = "é".repeat(1000);
    let (reply, status) = refused(&long);
    assert!(
        reply["refused"][0]["why"]
            .as_str()
            .is_some_and(|w| w.ends_with(&long))
    );
    assert!(status.len() < fix::LOG_BYTES, "{} bytes", status.len());
    assert!(status.contains("é..."), "{status}");
}

#[test]
fn a_log_line_is_cut_at_a_character_boundary() {
    assert_eq!(fix::clip("short", 10), "short");
    assert_eq!(fix::clip("abcdefghijk", 8), "abcde...");
    let cut = fix::clip(&"é".repeat(600), fix::LOG_BYTES);
    assert!(
        cut.len() <= fix::LOG_BYTES && cut.ends_with("é..."),
        "{}",
        cut.len()
    );
}

#[test]
fn a_fix_says_it_applied_and_how_many_sharp_corners_are_left() {
    let v = fixed("sharp_corner");
    assert_eq!(v["applied"], true);
    assert_eq!(fix::sharp_left(&json!({"rules": {"MACH-THIN-WALL": 1}})), 0);
    assert_eq!(
        fix::sharp_left(&json!({"rules": {"MACH-SHARP-CORNER": 71}})),
        71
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
