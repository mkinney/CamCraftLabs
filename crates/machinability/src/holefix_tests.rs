//! Tests of the hole and radius fixes (CamCraftLabs#312) on the stored SolidCraft test parts.

use super::*;
use crate::{analyze, reader};
use serde_json::json;

fn part(name: &str) -> (Brep, Analysis, Settings) {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let b = reader::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let s = Settings {
        directions: crate::settings::six_axes(),
        ..Settings::default()
    };
    let a = analyze(name, &b, &s).unwrap_or_else(|e| panic!("{e}"));
    (b, a, s)
}

fn number_of(a: &Analysis, rule: &str) -> usize {
    a.report
        .findings
        .iter()
        .position(|f| f.rule_id == rule)
        .map(|i| i + 1)
        .unwrap_or_else(|| panic!("no {rule}"))
}

fn near(a: V, b: V) -> bool {
    len(sub(a, b)) < 1e-3
}

#[test]
fn actions_have_ids_titles_and_rules() {
    for a in Action::ALL {
        assert_eq!(Action::parse(a.id()), Some(a));
        assert!(!a.title().is_empty() && !a.rules().is_empty());
    }
    assert_eq!(
        actions_for(FLAT_BOTTOM),
        vec![Action::DrillPoint, Action::Through]
    );
    assert_eq!(actions_for(DEEP), vec![Action::Through, Action::Shorten]);
    assert_eq!(actions_for(SIZE), vec![Action::Smaller, Action::Larger]);
    assert_eq!(actions_for(SMALL_RADIUS), vec![Action::GrowRadius]);
    assert!(actions_for("MACH-THIN-WALL").is_empty());
    assert_eq!(Action::parse("nope"), None);
}

#[test]
fn common_sizes_are_the_nearest_of_the_rule_series() {
    let (lo, hi) = crate::holes::common_sizes(5.13);
    assert_eq!(lo, Some(5.0));
    assert!(
        (hi.unwrap_or(0.0) - 13.0 * 25.4 / 64.0).abs() < 1e-9,
        "{hi:?}"
    );
    let (lo, hi) = crate::holes::common_sizes(6.3);
    assert_eq!(lo, Some(6.0));
    assert!((hi.unwrap_or(0.0) - 6.35).abs() < 1e-9, "{hi:?}");
    assert_eq!(crate::holes::common_sizes(2.55), (Some(2.5), Some(2.6)));
    for d in [lo.unwrap_or(0.0), hi.unwrap_or(0.0)] {
        assert!(crate::holes::is_common_size(d), "{d}");
    }
}

#[test]
fn the_deep_hole_is_found_with_its_floor_and_the_material_below() {
    let (b, a, _) = part("deep_hole");
    let n = number_of(&a, FLAT_BOTTOM);
    let h = hole(&b, &a, &Mesh::from_brep(&b), n).unwrap_or_else(|e| panic!("{e}"));
    assert!((h.d - 4.0).abs() < 1e-6, "{h:?}");
    assert_eq!(h.end, End::Flat);
    assert!(near(h.axis, [0.0, 0.0, -1.0]), "{h:?}");
    assert!(
        (h.top[2] - 30.0).abs() < 1e-3 && (h.bottom[2] - 6.0).abs() < 1e-3,
        "{h:?}"
    );
    assert!((h.depth - 24.0).abs() < 1e-3);
    assert!((h.below.unwrap_or(0.0) - 6.0).abs() < 1e-3, "{h:?}");
    assert!(!h.wall.is_empty());
    for p in &h.wall {
        assert!(
            ((p[0] * p[0] + p[1] * p[1]).sqrt() - 2.0).abs() < 1e-6,
            "{p:?}"
        );
    }
}

#[test]
fn drill_point_cuts_a_118_degree_cone_at_the_floor() {
    let (b, a, s) = part("deep_hole");
    let n = number_of(&a, FLAT_BOTTOM);
    let e = plan(&b, &a, &Mesh::from_brep(&b), n, Action::DrillPoint, &s)
        .unwrap_or_else(|e| panic!("{e}"));
    let tip = 2.0 / 59f64.to_radians().tan();
    let p = &e.commands[0];
    assert_eq!(p["command"], "solid.cone");
    assert_eq!(p["params"]["operation"], "cut");
    assert!((p["params"]["height"].as_f64().unwrap_or(0.0) - tip).abs() < 1e-9);
    assert!((p["params"]["base"][2].as_f64().unwrap_or(0.0) - 6.0).abs() < 1e-3);
    assert!((e.volume_change + PI * 4.0 * tip / 3.0).abs() < 1e-9);
    assert_eq!(e.gone_rule, FLAT_BOTTOM);
}

#[test]
fn through_is_refused_far_from_the_other_side_and_shorten_fills_the_bottom() {
    let (b, a, s) = part("deep_hole");
    let mesh = Mesh::from_brep(&b);
    let n = number_of(&a, DEEP);
    let why = plan(&b, &a, &mesh, n, Action::Through, &s)
        .err()
        .unwrap_or_default();
    assert!(why.contains("6.00 mm from the other side"), "{why}");
    let e = plan(&b, &a, &mesh, n, Action::Shorten, &s).unwrap_or_else(|e| panic!("{e}"));
    let new_depth = s.max_hole_ratio * 4.0 - FILL;
    assert!((e.volume_change - PI * 4.0 * (24.0 - new_depth)).abs() < 1e-6);
    let p = &e.commands[0]["params"];
    assert_eq!(e.commands[0]["command"], "solid.cylinder");
    assert_eq!(p["operation"], "join");
    assert!(
        (p["base"][2].as_f64().unwrap_or(0.0) - (6.0 - FILL)).abs() < 1e-3,
        "{p}"
    );
    assert!(near(
        [
            p["axis"][0].as_f64().unwrap_or(9.0),
            p["axis"][1].as_f64().unwrap_or(9.0),
            p["axis"][2].as_f64().unwrap_or(9.0)
        ],
        [0.0, 0.0, 1.0]
    ));
    // Another rule's row is refused, with the rule named.
    let other = number_of(&a, FLAT_BOTTOM);
    let why = plan(&b, &a, &mesh, other, Action::Shorten, &s)
        .err()
        .unwrap_or_default();
    assert!(why.contains("this fix is for MACH-HOLE-DEEP only"), "{why}");
}

#[test]
fn a_through_hole_of_an_odd_size_gets_the_nearest_common_drills() {
    let (b, a, s) = part("odd_hole");
    let mesh = Mesh::from_brep(&b);
    let n = number_of(&a, SIZE);
    let h = hole(&b, &a, &mesh, n).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(h.end, End::Open);
    let small = plan(&b, &a, &mesh, n, Action::Smaller, &s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(small.commands[0]["command"], "solid.offset_face");
    assert!(
        (small.commands[0]["params"]["distance"]
            .as_f64()
            .unwrap_or(0.0)
            - 0.15)
            .abs()
            < 1e-6
    );
    assert!(small.volume_change > 0.0, "a smaller hole adds material");
    assert!(small.text.contains("made D6.00"), "{}", small.text);
    let big = plan(&b, &a, &mesh, n, Action::Larger, &s).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        (big.commands[0]["params"]["distance"]
            .as_f64()
            .unwrap_or(0.0)
            + 0.025)
            .abs()
            < 1e-6
    );
    assert!(
        big.volume_change < 0.0 && big.text.contains("made D6.35"),
        "{}",
        big.text
    );
    let why = plan(&b, &a, &mesh, n, Action::DrillPoint, &s)
        .err()
        .unwrap_or_default();
    assert!(why.contains("is MACH-HOLE-SIZE"), "{why}");
}

#[test]
fn a_small_radius_grows_to_the_tool_radius() {
    let (b, a, s) = part("deep_slot");
    let n = number_of(&a, SMALL_RADIUS);
    let r = round(&b, &a, n, &s).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        r.radius < s.tool_min_radius && r.new_radius == s.tool_min_radius,
        "{r:?}"
    );
    assert!(r.added > 0.0 && r.added_most >= r.added - 1e-9, "{r:?}");
    assert_eq!(r.points.len(), r.faces.len());
    let e = round_edit(&r, &json!(7), "Fillet1");
    assert_eq!(e.commands[0]["command"], "timeline.edit");
    assert_eq!(e.commands[0]["params"]["feature"], 7);
    assert_eq!(
        e.commands[0]["params"]["set"]["radius"].as_f64(),
        Some(s.tool_min_radius)
    );
    let mesh = Mesh::from_brep(&b);
    assert!(plan(&b, &a, &mesh, n, Action::GrowRadius, &s).is_err());
}

#[test]
fn accept_wants_the_finding_gone_and_the_volume_of_the_fix() {
    let (b, a, s) = part("deep_hole");
    let n = number_of(&a, FLAT_BOTTOM);
    let e = plan(&b, &a, &Mesh::from_brep(&b), n, Action::DrillPoint, &s)
        .unwrap_or_else(|e| panic!("{e}"));
    let why = accept(&e, &a, &a, e.volume_change, 0.01)
        .err()
        .unwrap_or_default();
    assert!(why.contains("still finds MACH-HOLE-FLAT-BOTTOM"), "{why}");
    let (_, clean, _) = part("clean");
    let o = accept(&e, &a, &clean, e.volume_change + 0.005, 0.01).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(o.rule, FLAT_BOTTOM);
    let why = accept(&e, &a, &clean, e.volume_change + 1.0, 0.01)
        .err()
        .unwrap_or_default();
    assert!(why.contains("not the"), "{why}");
}

#[test]
fn offers_say_what_each_fix_does_or_why_not() {
    let (b, a, s) = part("deep_hole");
    let o = offers(&b, &a, &s);
    let get = |rule: &str, act: Action| {
        o.iter()
            .find(|x| x.rule == rule && x.action == act)
            .unwrap_or_else(|| panic!("no offer {rule} {act:?}: {o:?}"))
    };
    assert!(get(FLAT_BOTTOM, Action::DrillPoint).ok);
    assert!(!get(FLAT_BOTTOM, Action::Through).ok);
    assert!(get(DEEP, Action::Shorten).ok);
    assert!(get(DEEP, Action::Shorten).text.contains("shortened"));
}
