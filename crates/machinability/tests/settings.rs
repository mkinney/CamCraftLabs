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
    assert_eq!(a.setups, Some(1));
}

fn count(r: &[String], id: &str) -> usize {
    r.iter().filter(|x| *x == id).count()
}

#[test]
fn the_smallest_tool_decides_what_a_small_feature_is() {
    // 0.6 mm engraving: a 0.2 mm radius tool (0.4 mm diameter) fits, the default 3 mm radius does not
    let fine = Settings {
        tool_min_radius: 0.2,
        ..Settings::default()
    };
    let r = rules("parts/small_features.brep.json", &fine);
    assert_eq!(count(&r, "MACH-SMALL-FEATURE"), 0, "{r:?}");
    // a 3 mm wide slot is narrower than a 4 mm diameter tool
    let big = Settings {
        tool_min_radius: 2.0,
        ..Settings::default()
    };
    let r = rules("parts/deep_slot.brep.json", &big);
    assert_eq!(count(&r, "MACH-SMALL-FEATURE"), 1, "{r:?}");
    // a 1 mm radius tool (the default before CamCraftLabs#261) leaves it alone; the default
    // 3 mm radius (a 6 mm tool) does not fit
    let old = Settings {
        tool_min_radius: 1.0,
        ..Settings::default()
    };
    let r = rules("parts/deep_slot.brep.json", &old);
    assert_eq!(count(&r, "MACH-SMALL-FEATURE"), 0, "{r:?}");
    let r = rules("parts/deep_slot.brep.json", &Settings::default());
    assert_eq!(count(&r, "MACH-SMALL-FEATURE"), 1, "{r:?}");
}

#[test]
fn a_narrow_feature_is_not_also_reported_as_an_undercut() {
    // the tool cannot get beside the walls of a 0.6 mm line; the one finding says so
    let r = rules("parts/small_features.brep.json", &Settings::default());
    assert_eq!(count(&r, "MACH-SMALL-FEATURE"), 3, "{r:?}");
    assert_eq!(count(&r, "MACH-UNDERCUT"), 0, "{r:?}");
}

#[test]
fn the_wall_limits_decide_what_a_thin_tube_is() {
    // 0.5 mm wall, 20 mm free height
    let r = rules("parts/thin_tube.brep.json", &Settings::default());
    assert_eq!(count(&r, "MACH-THIN-CYL-WALL"), 1, "{r:?}");
    // a 0.4 mm minimum wall alone does not clear it: the height to wall ratio is 40
    let tall = Settings {
        min_wall: 0.4,
        ..Settings::default()
    };
    let r = rules("parts/thin_tube.brep.json", &tall);
    assert_eq!(count(&r, "MACH-THIN-CYL-WALL"), 1, "{r:?}");
    // both limits relaxed
    let ok = Settings {
        min_wall: 0.4,
        max_wall_ratio: 50.0,
        ..Settings::default()
    };
    let r = rules("parts/thin_tube.brep.json", &ok);
    assert_eq!(count(&r, "MACH-THIN-CYL-WALL"), 0, "{r:?}");
}

#[test]
fn a_thick_tube_wall_and_a_bore_in_a_block_are_not_flagged() {
    // the clean part has a D8 through hole in a block, and a pocket: no round wall around the hole
    let r = rules("parts/clean.brep.json", &Settings::default());
    assert_eq!(count(&r, "MACH-THIN-CYL-WALL"), 0, "{r:?}");
    // a deep drilled hole in a block has no round outside around it
    let r = rules("parts/deep_hole.brep.json", &Settings::default());
    assert_eq!(count(&r, "MACH-THIN-CYL-WALL"), 0, "{r:?}");
}

#[test]
fn a_hole_deeper_than_three_diameters_is_flagged_by_default() {
    // Bralla 2nd ed. pp. 4.47, 4.50 and Machinery's Handbook p. 1064: 3 diameters (CamCraftLabs#190)
    assert_eq!(Settings::default().max_hole_ratio, 3.0);
    // D4 hole, 24 mm deep: 6 diameters
    let a =
        analyze_file(&data("parts/deep_hole.brep.json"), &Settings::default()).expect("analyze");
    let deep = a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MACH-HOLE-DEEP")
        .expect("MACH-HOLE-DEEP");
    assert_eq!(deep.why.limit.as_deref(), Some("3 x"));
    assert!(
        deep.why.text.contains("about 3 diameters"),
        "{}",
        deep.why.text
    );
    let doc = deep.why.source.document.as_deref().unwrap_or("");
    assert!(
        doc.contains("Bralla") && doc.contains("pp. 4.47, 4.50, 4.56"),
        "{doc}"
    );
    // the limit is a setting: at 6.5 diameters the same hole passes
    let loose = Settings {
        max_hole_ratio: 6.5,
        ..Settings::default()
    };
    let r = rules("parts/deep_hole.brep.json", &loose);
    assert_eq!(count(&r, "MACH-HOLE-DEEP"), 0, "{r:?}");
}

#[test]
fn direction_lists_parse() {
    assert_eq!(parse_directions("+z,-x").expect("list").len(), 2);
    assert_eq!(parse_directions("3+2").expect("3+2").len(), 18);
    assert!(parse_directions("+q").is_err());
    // Top only by default (CamCraftLabs#261); the six sides are `6`.
    assert!(parse_directions("").map(|d| d.len()).is_ok_and(|n| n == 1));
    assert!(parse_directions("6").map(|d| d.len()).is_ok_and(|n| n == 6));
}
