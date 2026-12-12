use super::*;
use serde_json::json;

fn frames() -> Frames {
    Frames::new(&[json!({ "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } })])
}

fn op(name: &str, kind: &str) -> OpHeights {
    OpHeights {
        name: name.into(),
        kind: kind.into(),
        clearance: Some(25.0),
        has_retract: false,
        radius: None,
    }
}

#[test]
fn a_missing_section_is_reported() {
    let prog = crate::nc::read("(OPERATION: Other - X)\nG00 X1. Y1. Z25.\n");
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("Pocket1", "pocket")],
        None,
        None,
    );
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].rule_id, "PRJ-NC-01");
    assert!(
        f[0].why
            .source
            .document
            .as_deref()
            .is_some_and(|d| d.contains("p.nc"))
    );
}

#[test]
fn an_air_heavy_program_is_reported() {
    // One small cut, then a long rapid away: the air dwarfs the cut.
    let prog = crate::nc::read(
        "(OPERATION: P - P)\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.iter().any(|f| f.rule_id == "PRJ-NC-02"), "{f:?}");
}

#[test]
fn a_retract_that_stops_short_is_reported() {
    let prog = crate::nc::read(
        "(OPERATION: P - P)\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X1. Y1. Z12.\nG00 X9. Y9. Z12.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.iter().any(|f| f.rule_id == "PRJ-NC-03"), "{f:?}");
}

#[test]
fn turning_and_inch_programs_are_left_alone() {
    let prog = crate::nc::read(
        "(OPERATION: T - T)\nG20\nG00 X0. Y0. Z25.\nG01 Z0.1 F1.\nG00 X99. Y99. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("T", "turning")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
    let rotary = crate::nc::read(
        "(OPERATION: T - T)\nG00 X0. Y0. Z25. A0.\nG01 Z5. F600.\nG00 X500. Y500. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &rotary,
        &frames(),
        &[op("T", "pocket")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_non_milling_kind_is_left_alone_in_a_metric_program() {
    // No `G20` and no rotary word: only the 3-axis kind guard can turn
    // the checks off here, so the turning operation in a metric program
    // is the seeded fault the guard exists for. Without it, the air-heavy
    // program below reports PRJ-NC-02 and the hop to Z12 reports PRJ-NC-03.
    let prog = crate::nc::read(
        "(OPERATION: T - T)\nG21\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z12.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("T", "turning")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn an_operation_with_its_own_retract_height_is_not_judged() {
    // Two retract hops below the clearance height, but the operation
    // states its own `retract_z`: the hops are by design, so PRJ-NC-03
    // stays off for it. The same program without the stated retract is
    // reported (the filter `!o.has_retract` is what separates the two).
    let prog = crate::nc::read(
        "(OPERATION: P - P)\nG00 X0. Y0. Z5.\nG01 X10. Y10. Z5. F600.\nG00 X1. Y1. Z12.\nG01 X2. Y2. Z5. F600.\nG00 X9. Y9. Z25.\n",
    );
    let mut with_retract = op("P", "pocket");
    with_retract.has_retract = true;
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[with_retract],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.iter().any(|f| f.rule_id == "PRJ-NC-03"), "{f:?}");
}

/// The same stock the `frames()` helper carries.
fn stock() -> serde_json::Value {
    json!({ "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 10.0, "dy": 10.0, "dz": 10.0 } } })
}

#[test]
fn a_two_setup_project_is_left_alone() {
    // The air-heavy program the single-frame tests report, in a project
    // with two `wcs` entities: which offset the program ran at is not
    // known, so its Z against the stock top is not known either, and
    // PRJ-NC-02/-03 stay off rather than judge a wrong frame.
    let f_frames = Frames::new(&[
        stock(),
        json!({ "kind": "wcs", "translation": [0.0, 0.0, 12.0] }),
        json!({ "kind": "wcs", "translation": [0.0, 0.0, 20.0] }),
    ]);
    // The stock is read (a 4-value quaternion), so the `stock.is_none()`
    // guard does not stop the checks: `multi_wcs` is the only reason left.
    assert!(f_frames.stock.is_some());
    assert!(f_frames.multi_wcs);
    let prog = crate::nc::read(
        "(OPERATION: P - P)\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z12.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &f_frames,
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
    // The same program in the single-frame project is reported: the
    // `multi_wcs` guard is what separates the two.
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.iter().any(|f| f.rule_id == "PRJ-NC-02"), "{f:?}");
}

#[test]
fn a_canned_cycle_program_is_left_alone() {
    // A drilling program with a canned cycle: the cycle blocks keep the
    // earlier modal motion, so the reader's positions are wrong and the
    // checks stay off (`drill` is in MILL3, so the kind guard alone
    // would not cover it).
    let prog = crate::nc::read(
        "(OPERATION: P - P)\nG98 G81 X0. Y0. Z5. R25. F600.\nX10.\nX20.\nG00 X5000. Y5000. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &prog,
        &frames(),
        &[op("P", "drill")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
}

#[test]
fn a_program_with_g18_or_a_decimal_g_word_is_left_alone() {
    let plane = crate::nc::read(
        "(OPERATION: P - P)\nG18\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z12.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &plane,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
    let dec = crate::nc::read(
        "(OPERATION: P - P)\nG90 G91.1\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &dec,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.is_empty(), "{f:?}");
    // The same program without the decimal word is reported: the
    // `exact` guard is what separates the two.
    let clean = crate::nc::read(
        "(OPERATION: P - P)\nG90\nG00 X0. Y0. Z25.\nG01 Z5. F600.\nG00 X5000. Y5000. Z25.\n",
    );
    let f = check(
        "p.camproj",
        "p.nc",
        &clean,
        &frames(),
        &[op("P", "pocket")],
        None,
        None,
    );
    assert!(f.iter().any(|f| f.rule_id == "PRJ-NC-02"), "{f:?}");
}

#[test]
fn an_r_arc_is_timed_like_the_same_arc_with_i_and_j() {
    // A 2 mm plunge, a 157 mm half circle at F600, then a rapid away: the
    // cut is about 16 s, the air about 1 s. The R form must be timed as the
    // arc it is, not as a zero-length move (which gave a false PRJ-NC-02).
    let head = "(OPERATION: P - P)\nG90\nG00 X0. Y0. Z9.\nG01 Z7. F600.\n";
    let tail = "G00 X0. Y0. Z25.\n";
    for arc in ["G03 X100. Y0. I50. J0.\n", "G03 X100. Y0. R50.\n"] {
        let prog = crate::nc::read(&format!("{head}{arc}{tail}"));
        assert!(prog.exact);
        let f = check(
            "p.camproj",
            "p.nc",
            &prog,
            &frames(),
            &[op("P", "pocket")],
            None,
            None,
        );
        assert!(f.is_empty(), "{arc}: {f:?}");
    }
}

#[test]
fn a_g91_program_is_read_like_the_same_moves_in_g90() {
    // A 2 mm plunge, a 100 mm cut at F600, then a rapid up: no finding in
    // G90. The same moves in G91 must give none either (the reader once
    // added the last position twice for an axis a G91 block does not name,
    // which lifted the cut far above the stock: a false PRJ-NC-02).
    let abs = "(OPERATION: P - P)\nG90\nG00 X0. Y0. Z9.\nG01 Z7. F600.\nG01 X100.\nG00 Z25.\n";
    let inc =
        "(OPERATION: P - P)\nG90\nG00 X0. Y0. Z9.\nG91\nG01 Z-2. F600.\nG01 X100.\nG00 Z18.\n";
    for text in [abs, inc] {
        let prog = crate::nc::read(text);
        assert!(prog.exact);
        let f = check(
            "p.camproj",
            "p.nc",
            &prog,
            &frames(),
            &[op("P", "pocket")],
            None,
            None,
        );
        assert!(f.is_empty(), "{text}: {f:?}");
    }
}
