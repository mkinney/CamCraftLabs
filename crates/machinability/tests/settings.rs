//! Settings change the findings: tool radius, stock, travel and directions.

mod common;

use common::data;
use machinability::settings::parse_directions;
use machinability::{Settings, analyze_file};

fn rules(path: &str, s: &Settings) -> Vec<String> {
    let a = analyze_file(&data(path), s).expect("analyze");
    for f in &a.report.findings {
        f.validate().expect("complete finding");
    }
    a.report
        .findings
        .iter()
        .map(|f| f.rule_id.clone())
        .collect()
}

#[test]
fn a_larger_smallest_tool_flags_the_corner_radii() {
    // the clean part has R5 pocket corners: a 6 mm radius tool does not fit them
    let s = Settings {
        tool_min_radius: 6.0,
        ..Settings::default()
    };
    let r = rules("parts/clean.brep.json", &s);
    assert_eq!(
        r.iter().filter(|x| *x == "MACH-SMALL-RADIUS").count(),
        1,
        "{r:?}"
    );
}

#[test]
fn stock_and_travel_are_checked_in_any_orientation() {
    let small = Settings {
        stock: Some([40.0, 40.0, 40.0]),
        travel: Some([100.0, 100.0, 100.0]),
        ..Settings::default()
    };
    let r = rules("parts/clean.brep.json", &small);
    assert!(r.contains(&"MACH-STOCK".to_string()), "{r:?}");
    assert!(!r.contains(&"MACH-TRAVEL".to_string()), "{r:?}");
    // 20 x 40 x 60 part: fits a stock of 60 x 20 x 40 (another orientation)
    let ok = Settings {
        stock: Some([60.0, 20.0, 40.0]),
        travel: Some([50.0, 50.0, 50.0]),
        ..Settings::default()
    };
    let r = rules("parts/clean.brep.json", &ok);
    assert!(!r.contains(&"MACH-STOCK".to_string()), "{r:?}");
    assert!(r.contains(&"MACH-TRAVEL".to_string()), "{r:?}");
}

#[test]
fn only_plus_z_cannot_reach_a_side_pocket() {
    let s = Settings {
        directions: parse_directions("3axis").expect("3axis"),
        ..Settings::default()
    };
    let r = rules("parts/three_setups.brep.json", &s);
    assert!(r.contains(&"MACH-UNDERCUT".to_string()), "{r:?}");
    let a = analyze_file(&data("parts/three_setups.brep.json"), &s).expect("analyze");
    assert_eq!(a.setups, 1);
}

#[test]
fn direction_lists_parse() {
    assert_eq!(parse_directions("+z,-x").expect("list").len(), 2);
    assert_eq!(parse_directions("3+2").expect("3+2").len(), 18);
    assert!(parse_directions("+q").is_err());
    assert!(parse_directions("").map(|d| d.len()).is_ok_and(|n| n == 6));
}
