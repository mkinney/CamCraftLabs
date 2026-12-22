//! Side actions (CamCraftLabs#569): the `undercut` test part is an open box with a window through
//! its +Y wall, square to the pull. A side action along the window's axis makes it the costed
//! MOLD-SIDE-ACTION, sized as an angle-pin slide; a side action that does not free it leaves
//! MOLD-UNDERCUT.

mod common;

use common::{counts, data};
use findings::Severity;
use machinability::brep::Brep;
use mold::settings::parse_side_actions;
use mold::{Settings, check};
use serde_json::json;

fn part(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("parts/{name}.brep.json"))).expect("part")
}

fn with(sides: &str) -> Settings {
    Settings {
        side_actions: parse_side_actions(sides).expect("side actions"),
        ..Settings::default()
    }
}

fn n(c: &mold::Check, rule: &str) -> u64 {
    counts(c).get(rule).copied().unwrap_or(0)
}

#[test]
fn a_slide_along_the_window_axis_turns_the_undercut_into_a_costed_finding() {
    let b = part("undercut");
    let plain = check("undercut", &b, &Settings::default()).expect("check");
    assert_eq!(
        (n(&plain, "MOLD-UNDERCUT"), n(&plain, "MOLD-SIDE-ACTION")),
        (1, 0)
    );
    let held = plain
        .marks
        .iter()
        .find(|m| m.rule_id == "MOLD-UNDERCUT")
        .expect("undercut mark")
        .faces
        .clone();

    let c = check("undercut", &b, &with("+y")).expect("check");
    assert_eq!(
        (n(&c, "MOLD-UNDERCUT"), n(&c, "MOLD-SIDE-ACTION")),
        (0, 1),
        "{:?}",
        counts(&c)
    );
    let i = c
        .report
        .findings
        .iter()
        .position(|f| f.rule_id == "MOLD-SIDE-ACTION")
        .expect("side action");
    let f = &c.report.findings[i];
    assert_eq!(f.severity, Severity::Costly);
    assert!(f.what.contains("leaves along +Y"), "{}", f.what);
    // The same faces as the undercut, now formed by the slide.
    assert_eq!(c.marks[i].faces, held);
    // The window is 2 mm deep (the wall); travel = depth + 2 mm clearance; pin at 20 deg.
    assert_eq!(f.why.measured.as_deref(), Some("2.00 mm deep along +Y"));
    assert_eq!(
        f.why.limit.as_deref(),
        Some("slide travel at least 4.00 mm (depth + 2 mm clearance)")
    );
    // Working length along a pin at 20 deg: 4 / sin 20 deg = 11.7 mm (slide travel = L sin a).
    assert!(
        f.why
            .text
            .contains("11.7 mm of working length along the pin")
            && f.why.text.contains("heel block at 22 deg"),
        "{}",
        f.why.text
    );
    assert!(f.why.text.contains("% undercut"), "{}", f.why.text);
    let src = f.why.source.document.clone().unwrap_or_default();
    assert!(src.contains("Menges") && src.contains("Jones"), "{src}");
    // The rest of the check does not change.
    for rule in ["MOLD-DRAFT", "MOLD-CORNER"] {
        assert_eq!(n(&c, rule), n(&plain, rule), "{rule}");
    }
}

#[test]
fn a_slide_along_a_wrong_axis_leaves_the_undercut() {
    let b = part("undercut");
    // -Y runs into the box and meets the far wall; X meets the window's own sides.
    for wrong in ["-y", "+x", "-x", "1,1,0"] {
        let c = check("undercut", &b, &with(wrong)).expect("check");
        assert_eq!(
            (n(&c, "MOLD-UNDERCUT"), n(&c, "MOLD-SIDE-ACTION")),
            (1, 0),
            "{wrong}"
        );
    }
    // Of several side actions, the one that frees the window is taken.
    let c = check("undercut", &b, &with("-x;+y")).expect("check");
    assert_eq!(n(&c, "MOLD-SIDE-ACTION"), 1);
}

#[test]
fn a_strippable_undercut_stays_a_strip_with_a_side_action() {
    // Stripping is cheaper than a slide: the bead of `strip` stays MOLD-STRIP.
    let c = check("strip", &part("strip"), &with("+x")).expect("check");
    assert_eq!(
        (n(&c, "MOLD-STRIP"), n(&c, "MOLD-SIDE-ACTION")),
        (1, 0),
        "{:?}",
        counts(&c)
    );
}

#[test]
fn a_side_action_along_the_pull_or_of_no_length_is_refused() {
    let b = part("undercut");
    for along in ["+z", "-z", "0,0.001,1"] {
        let e = check("undercut", &b, &with(along)).expect_err(along);
        assert!(e.contains("runs along the pull"), "{along}: {e}");
    }
    let zero = Settings {
        side_actions: vec![[0.0; 3]],
        ..Settings::default()
    };
    assert!(check("undercut", &b, &zero).is_err());
}

#[test]
fn side_actions_are_read_as_directions() {
    assert_eq!(
        parse_side_actions("").expect("none"),
        Vec::<[f64; 3]>::new()
    );
    assert_eq!(
        parse_side_actions(" +y ; -X ").expect("two"),
        vec![[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]]
    );
    let d = parse_side_actions("0,3,4").expect("vector");
    assert!((d[0][1] - 0.6).abs() < 1e-12);
    for bad in ["w", "+y;sideways", "0,0,0"] {
        let e = parse_side_actions(bad).expect_err(bad);
        assert!(e.starts_with("side action"), "{e}");
    }
    let s = mold::mcp::settings_from(&json!({ "side_actions": "+y;-x" })).expect("text");
    assert_eq!(s.side_actions.len(), 2);
    let s = mold::mcp::settings_from(&json!({ "side_actions": ["+y", "0,1,1"] })).expect("list");
    assert_eq!(s.side_actions.len(), 2);
    for bad in [json!({ "side_actions": 3 }), json!({ "side_actions": [1] })] {
        assert!(mold::mcp::settings_from(&bad).is_err(), "{bad}");
    }
}

#[test]
fn a_casting_core_along_the_window_is_a_side_action_too() {
    let s = Settings {
        process: "gravity-permanent".into(),
        material: "bronze".into(),
        ..with("+y")
    };
    let c = check("undercut", &part("undercut"), &s).expect("check");
    assert_eq!(
        (n(&c, "MOLD-UNDERCUT"), n(&c, "MOLD-SIDE-ACTION")),
        (0, 1),
        "{:?}",
        counts(&c)
    );
}

#[test]
fn mold_make_draws_no_slide_and_says_so() {
    let mut s = common_make();
    s.check.side_actions = vec![[0.0, 1.0, 0.0]];
    let e = mold::make::make("undercut", &part("undercut"), &s).expect_err("refused");
    assert!(e.contains("draws no slide"), "{e}");
}

fn common_make() -> mold::make::MakeSettings {
    mold::make::MakeSettings {
        cavities: 1,
        check: Settings::default(),
        machine: "tormach".into(),
        add_draft: false,
        shrink_pct: None,
        part_body: "Box".into(),
        crucible: None,
        crucible_cm3: None,
        process: "injection".into(),
        mold_material: None,
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    }
}
