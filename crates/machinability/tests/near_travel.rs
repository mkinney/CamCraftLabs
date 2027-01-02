//! MACH-NEAR-TRAVEL (CamCraftLabs#278): points off as the part nears the machine travel, and
//! the Z room left for the tool above the part and its workholding.

mod common;

use common::data;
use machinability::analysis::Analysis;
use machinability::{Settings, analyze_file};

const RULE: &str = "MACH-NEAR-TRAVEL";

fn run(s: &Settings) -> Analysis {
    let a = analyze_file(&data("parts/clean.brep.json"), s).expect("analyze");
    for f in &a.report.findings {
        f.validate().expect("complete finding");
    }
    a
}

/// The clean part's size along X, Y and Z (20 x 40 x 60 in some order).
fn size() -> [f64; 3] {
    run(&Settings::default()).bbox_size.expect("size")
}

fn near(a: &Analysis) -> Vec<&findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == RULE)
        .collect()
}

fn points(a: &Analysis) -> f64 {
    a.deductions
        .iter()
        .find(|d| d.rule_id == RULE)
        .map_or(0.0, |d| d.points)
}

/// Travel at which the larger of the part's X and Y uses `share` of the axis (X and Y the same,
/// so turning the part does not help), and Z with plenty of room.
fn travel_xy(share: f64) -> Settings {
    let s = size();
    let xy = s[0].max(s[1]) / share;
    Settings {
        travel: Some([xy, xy, 10_000.0]),
        ..Settings::default()
    }
}

#[test]
fn a_part_at_half_the_travel_gets_no_finding() {
    let base = run(&Settings::default());
    let a = run(&travel_xy(0.5));
    assert!(near(&a).is_empty(), "{:?}", near(&a));
    assert_eq!(a.score, base.score);
    let e = a.envelope.as_ref().expect("envelope with a travel");
    assert_eq!(e.tight, [false, false, false]);
    assert!(base.envelope.is_none(), "no travel, no envelope");
    // The summary names the check only when it ran (a travel was given).
    let title = "part nears the machine travel".to_string();
    assert!(!base.checks.contains(&title), "{:?}", base.checks);
    assert!(a.checks.contains(&title), "{:?}", a.checks);
}

#[test]
fn a_part_at_ninety_percent_of_an_axis_loses_two_thirds_of_a_costly_weight() {
    let s = size();
    let axis = if s[0] >= s[1] { "X" } else { "Y" };
    let base = run(&Settings::default());
    let a = run(&travel_xy(0.9));
    let found = near(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    let what = &found[0].what;
    let long = s[0].max(s[1]);
    let want = format!("{axis}: {:.0} of {:.0} mm, 90%", long, long / 0.9);
    assert!(what.contains(&want), "{what} does not name {want}");
    assert_eq!(found[0].severity, findings::Severity::Costly);
    // 8 points (costly) x (0.9 - 0.7) / (1 - 0.7)
    let want_points = 8.0 * (0.9 - 0.7) / 0.3;
    assert!((points(&a) - want_points).abs() < 1e-6, "{}", points(&a));
    assert!((base.score - a.score - want_points).abs() < 1e-6);
    let e = a.envelope.as_ref().expect("envelope");
    assert!(e.tight[0] != e.tight[1] || s[0] == s[1], "{e:?}");
}

#[test]
fn a_tall_part_leaves_too_little_z_room_for_the_tool() {
    let s = size();
    // room above the part: Z travel - part - workholding = 80 mm, for a 100 mm tool
    let st = Settings {
        travel: Some([1000.0, 1000.0, s[2] + 50.0 + 80.0]),
        workholding_height: Some(50.0),
        tool_length: Some(100.0),
        ..Settings::default()
    };
    let a = run(&st);
    let found = near(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    let what = &found[0].what;
    assert!(
        what.starts_with("Part nears the machine travel: Z: "),
        "{what}"
    );
    assert!(
        what.contains(
            "80 mm left above the part for the tool, 20 mm short of the 100 mm tool and holder"
        ),
        "{what}"
    );
    assert!(
        found[0].why.text.contains("workholding 50 mm"),
        "{}",
        found[0].why.text
    );
    // more than the whole Z travel: the full costly weight
    assert!((points(&a) - 8.0).abs() < 1e-9, "{}", points(&a));
    // a shorter tool fits: Z is still tight (part + 90 of part + 130 mm), with room to spare
    let short = Settings {
        tool_length: Some(40.0),
        ..st
    };
    let a = run(&short);
    let found = near(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].what.contains("40 mm more than the 40 mm tool"),
        "{}",
        found[0].what
    );
    assert!(points(&a) < 8.0, "{}", points(&a));
}

#[test]
fn the_points_of_the_rule_are_capped_at_twice_its_weight() {
    let s = size();
    // every axis at the full travel: 3 x 8 points, capped at 16
    let st = Settings {
        travel: Some([s[0], s[1], s[2] + 1.0]),
        workholding_height: Some(0.0),
        tool_length: Some(1.0),
        ..Settings::default()
    };
    let a = run(&st);
    assert_eq!(near(&a).len(), 3, "{:?}", near(&a));
    assert!((points(&a) - 16.0).abs() < 1e-9, "{}", points(&a));
}

#[test]
fn a_part_larger_than_the_travel_is_only_mach_travel() {
    let st = Settings {
        travel: Some([10.0, 10.0, 10.0]),
        ..Settings::default()
    };
    let a = run(&st);
    let rules: Vec<&str> = a
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(rules.contains(&"MACH-TRAVEL"), "{rules:?}");
    assert!(!rules.contains(&RULE), "{rules:?}");
    // Review of PR #303: no points came off, so the drawing marks no axis in the costly colour.
    let e = a.envelope.as_ref().expect("envelope with a travel");
    assert_eq!(e.tight, [false, false, false], "{e:?}");
    assert!(e.share.iter().any(|&x| x > 1.0), "{e:?}");
}

/// Review of PR #303: when the part on its workholding is already past the Z travel, the finding
/// says so, not "0 mm left ... N mm short".
#[test]
fn a_part_on_its_workholding_past_the_z_travel_says_so() {
    let s = size();
    let st = Settings {
        travel: Some([1000.0, 1000.0, s[2] + 30.0]),
        workholding_height: Some(50.0),
        tool_length: Some(100.0),
        ..Settings::default()
    };
    let a = run(&st);
    let found = near(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    let what = &found[0].what;
    assert!(
        what.contains(
            "the part on its workholding is already 20 mm past the Z travel, with no room for the 100 mm tool and holder"
        ),
        "{what}"
    );
    assert!(!what.contains("left above the part"), "{what}");
}

/// Review of PR #303: the CLI flags reach the rule, and a bad value is refused.
#[test]
fn the_cli_takes_the_workholding_height_and_the_tool_length() {
    let s = size();
    let travel = format!("1000,1000,{}", s[2] + 130.0);
    let part = data("parts/clean.brep.json");
    let run = |extra: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .arg("analyze")
            .arg(&part)
            .args(["--travel", &travel])
            .args(extra)
            .output()
            .expect("run machinability");
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (ok, out, err) = run(&["--workholding-height", "50", "--tool-length", "100"]);
    assert!(ok, "{err}");
    assert!(
        out.contains("80 mm left above the part for the tool, 20 mm short of the 100 mm tool"),
        "{out}"
    );
    let (ok, _, err) = run(&["--tool-length", "long"]);
    assert!(!ok && err.contains("--tool-length"), "{err}");
}

#[test]
fn the_z_settings_come_from_the_mcp_arguments_and_are_checked() {
    let s = machinability::mcp::settings_from(&serde_json::json!({
        "workholding_height": 40, "tool_length": 75.5
    }))
    .expect("settings");
    assert_eq!(
        (s.workholding_height, s.tool_length),
        (Some(40.0), Some(75.5))
    );
    let d = Settings::default();
    assert_eq!(
        (d.workholding_height, d.tool_length),
        (None, None),
        "not given: the default for the machine's Z travel"
    );
    assert!(machinability::mcp::settings_from(&serde_json::json!({ "tool_length": -1 })).is_err());
    assert!(
        machinability::mcp::settings_from(&serde_json::json!({ "workholding_height": "tall" }))
            .is_err()
    );
}

/// Review of PR #303 (NIT): a travel of 0 reached `near::envelope`, which divided by it. The CLI,
/// MCP and the page now refuse a travel or stock that is not above 0.
#[test]
fn a_travel_or_stock_not_above_zero_is_refused() {
    let mcp = |v: &serde_json::Value| machinability::mcp::settings_from(v);
    for bad in [
        serde_json::json!({ "travel": [500, 500, 0] }),
        serde_json::json!({ "travel": [-1, 500, 500] }),
        serde_json::json!({ "stock": [0, 10, 10] }),
    ] {
        let err = mcp(&bad).expect_err("refused");
        assert!(err.contains("above 0"), "{bad}: {err}");
    }
    assert!(mcp(&serde_json::json!({ "travel": [500, 500, 300] })).is_ok());
    let part = data("parts/clean.brep.json");
    for flag in ["--travel", "--stock"] {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .arg("analyze")
            .arg(&part)
            .args([flag, "500,500,0"])
            .output()
            .expect("run machinability");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            !o.status.success() && err.contains(flag) && err.contains("above 0"),
            "{err}"
        );
    }
}

/// Review of PR #303: on the default vise and tool, a 2 mm plate on a listed router with a short
/// Z (152 mm) lost the full 8 points for Z. The defaults now fit the machine's Z travel.
#[test]
fn a_thin_plate_on_a_short_z_router_gets_no_z_finding_on_the_defaults() {
    let machine = "carbide3d-shapeoko-5-pro-2x2";
    let travel = machinability::machines::lookup(machine)
        .expect("listed machine")
        .travel_mm;
    assert!(travel[2] < 200.0, "a short Z: {travel:?}");
    let st = Settings {
        travel: Some(travel),
        ..Settings::default()
    };
    let a = analyze_file(&data("parts/thin_plate.brep.json"), &st).expect("analyze");
    let z: Vec<_> = near(&a)
        .into_iter()
        .filter(|f| f.what.contains("Z: "))
        .collect();
    assert!(z.is_empty(), "{z:?}");
    let e = a.envelope.as_ref().expect("envelope");
    assert!(!e.tight[2], "{e:?}");
    assert!(e.workholding + e.tool <= travel[2] / 2.0 + 1e-9, "{e:?}");
    // the same plate with the user's own 100 mm vise and 100 mm tool does not fit: Z finding
    let own = Settings {
        workholding_height: Some(100.0),
        tool_length: Some(100.0),
        ..st
    };
    let a = analyze_file(&data("parts/thin_plate.brep.json"), &own).expect("analyze");
    assert!(
        near(&a).iter().any(|f| f.what.contains("Z: ")),
        "{:?}",
        near(&a)
    );
}

#[test]
fn the_rule_cites_its_pages_and_names_the_four_fixes() {
    let r = machinability::rules::rules().expect("rules");
    let rule = &r.rules[RULE];
    let doc = rule.document();
    assert!(
        doc.contains("Fitzpatrick") && doc.contains("pp. 658, 661"),
        "{doc}"
    );
    assert!(doc.contains("Smith") && doc.contains("p. 125"), "{doc}");
    let fixes: Vec<&str> = rule.suggestions.iter().map(|g| g.fix.as_str()).collect();
    for word in [
        "larger travel",
        "two setups",
        "clamp the part to the table",
        "shorter tools",
    ] {
        assert!(fixes.iter().any(|f| f.contains(word)), "{word}: {fixes:?}");
    }
}
