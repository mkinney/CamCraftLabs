//! Tests of the fix plan (CamCraftLabs#264) on the stored test parts.

use super::*;
use crate::{Settings, analyze, reader};

fn part(name: &str) -> (Brep, Analysis) {
    let path = format!(
        "{}/../../data/machinability/parts/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let b = reader::load(&path).unwrap_or_else(|e| panic!("{e}"));
    // The six sides, as data/machinability/expected.json: the default is the top only
    // (CamCraftLabs#261), and slot_plate's thin wall is found only with the sides allowed.
    let s = Settings {
        directions: crate::settings::six_axes(),
        ..Settings::default()
    };
    let a = analyze(name, &b, &s).unwrap_or_else(|e| panic!("{e}"));
    (b, a)
}

fn number_of(a: &Analysis, rule: &str) -> usize {
    a.report
        .findings
        .iter()
        .position(|f| f.rule_id == rule)
        .map(|i| i + 1)
        .unwrap_or_else(|| panic!("no {rule}"))
}

#[test]
fn all_takes_every_sharp_corner_with_its_edge() {
    let (b, a) = part("sharp_corner");
    let t = targets(&b, &a, SHARP_CORNER, &Pick::All).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(t.len(), 4);
    for x in &t {
        assert!((x.length - 8.0).abs() < 1e-6, "{x:?}");
        assert!(
            (x.angle - std::f64::consts::FRAC_PI_2).abs() < 1e-6,
            "{x:?}"
        );
        assert_eq!(x.faces.len(), 2);
    }
}

#[test]
fn numbers_and_like_pick_one_or_the_group() {
    let (b, a) = part("slot_plate");
    let first = number_of(&a, SHARP_CORNER);
    let one = targets(&b, &a, SHARP_CORNER, &Pick::Numbers(vec![first, first]))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(one.len(), 1, "a number given twice is one corner");
    let like = targets(&b, &a, SHARP_CORNER, &Pick::Like(first)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        like.len(),
        72,
        "the 72 corners of the 18 slots are one group"
    );
    let all = targets(&b, &a, SHARP_CORNER, &Pick::All).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(all.len(), 72);
}

#[test]
fn a_wrong_pick_is_refused() {
    let (b, a) = part("slot_plate");
    let wall = number_of(&a, "MACH-THIN-WALL");
    let e = targets(&b, &a, SHARP_CORNER, &Pick::Numbers(vec![wall])).unwrap_err();
    assert!(e.contains("MACH-THIN-WALL"), "{e}");
    assert!(is_other_rule(&e), "{e}");
    let e = targets(&b, &a, SHARP_CORNER, &Pick::Like(wall)).unwrap_err();
    assert!(e.contains("not MACH-SHARP-CORNER"), "{e}");
    let e = targets(&b, &a, SHARP_CORNER, &Pick::Numbers(vec![0])).unwrap_err();
    assert!(e.contains("findings 1 to"), "{e}");
    let e = targets(&b, &a, SHARP_CORNER, &Pick::Numbers(vec![999])).unwrap_err();
    assert!(e.contains("findings 1 to"), "{e}");
    assert!(!is_other_rule(&e), "{e}");
    let e = targets(&b, &a, "MACH-THIN-WALL", &Pick::All).unwrap_err();
    assert!(e.contains("only MACH-SHARP-CORNER"), "{e}");
    let (cb, ca) = part("clean");
    let e = targets(&cb, &ca, SHARP_CORNER, &Pick::All).unwrap_err();
    assert!(e.contains("no MACH-SHARP-CORNER finding"), "{e}");
}

#[test]
fn the_default_radius_is_the_rules_factor_of_the_tool_radius() {
    let s = Settings {
        tool_min_radius: 3.0,
        ..Settings::default()
    };
    assert!((default_radius(&s) - 3.9).abs() < 1e-12);
    // The factor is the one the rule's own fix text gives.
    let rules = crate::rules::rules().unwrap_or_else(|e| panic!("{e}"));
    let fix = &rules.rules[SHARP_CORNER].suggestions[0].fix;
    assert!(
        fix.contains("about 1.3 times the radius of the tool"),
        "{fix}"
    );
}

#[test]
fn fillet_area_is_plane_geometry() {
    let quarter = fillet_area(1.0, std::f64::consts::FRAC_PI_2);
    assert!((quarter - (1.0 - std::f64::consts::FRAC_PI_4)).abs() < 1e-12);
    // A 120 degree corner: r^2 (cot 60 - 30 degrees in radians).
    let a = 120f64.to_radians();
    let want = 4.0 * (1.0 / 60f64.to_radians().tan() - 30f64.to_radians());
    assert!((fillet_area(2.0, a) - want).abs() < 1e-12);
}

#[test]
fn the_script_is_one_solidcraft_fillet_on_the_edge_points() {
    let (b, a) = part("sharp_corner");
    let t = targets(&b, &a, SHARP_CORNER, &Pick::All).unwrap_or_else(|e| panic!("{e}"));
    let s = solidcraft_script(&t, 1.3);
    let cmd = &s["commands"][0];
    assert_eq!(cmd["command"], "solid.fillet");
    assert_eq!(cmd["params"]["radius"], 1.3);
    assert_eq!(cmd["params"]["edges"].as_array().map(Vec::len), Some(4));
    assert_eq!(s["commands"].as_array().map(Vec::len), Some(1));
}

#[test]
fn compare_lists_the_findings_that_are_gone_and_accept_checks_them() {
    let (b, before) = part("slot_plate");
    let t = targets(&b, &before, SHARP_CORNER, &Pick::All).unwrap_or_else(|e| panic!("{e}"));
    let r = 1.3;
    // A stand-in for the changed part: the same analysis without the corners, grown by the fillets.
    let mut after = before.clone();
    let keep: Vec<bool> = after
        .report
        .findings
        .iter()
        .map(|f| f.rule_id != SHARP_CORNER)
        .collect();
    let mut k = keep.iter();
    after.report.findings.retain(|_| *k.next().unwrap_or(&true));
    let mut k = keep.iter();
    after.marks.retain(|_| *k.next().unwrap_or(&true));
    after.volume += added_volume(&t, r);
    let o = compare(&before, &after, &t, r);
    assert_eq!(o.gone.len(), 72);
    assert_eq!(o.kept.len(), 1, "the thin wall stays");
    assert!(o.new.is_empty());
    // 72 corners through the 4 mm plate.
    let want = 72.0 * 4.0 * fillet_area(r, std::f64::consts::FRAC_PI_2);
    assert!(
        (o.volume_expected - want).abs() < 1e-6,
        "{} vs {want}",
        o.volume_expected
    );
    accept(&o, &t, 0.01).unwrap_or_else(|e| panic!("{e}"));
    assert!(text(&o).contains("gone (72)"));
    // A change that left the corners, or added the wrong material, is refused.
    let same = compare(&before, &before, &t, r);
    let e = accept(&same, &t, 0.01).unwrap_err();
    assert!(e.contains("still finds sharp corners"), "{e}");
    // The plugin puts its own words in the place of these.
    assert!(e.ends_with(nothing_written()), "{e}");
    let mut wrong = after.clone();
    wrong.volume += 5.0;
    let o = compare(&before, &wrong, &t, r);
    let e = accept(&o, &t, 0.01).unwrap_err();
    assert!(e.contains("volume grew"), "{e}");
    assert!(e.ends_with(nothing_written()), "{e}");
}

#[test]
fn group_key_joins_rule_measure_and_limit() {
    let (_, a) = part("slot_plate");
    let keys: std::collections::BTreeSet<String> =
        a.report.findings.iter().map(group_key).collect();
    assert_eq!(keys.len(), 2, "{keys:?}");
}
